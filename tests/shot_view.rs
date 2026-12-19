//! The rifle's scoped shot, placed (`shot_view.rs`): a scoped shot at a big
//! animal in sight opens its side view, the hunt slowed behind it; a click
//! places the shot, and the place decides the blow. No click in time and it
//! lands in the gut. Off in the tuning, or unscoped, or at small game, the
//! shot lands at once as before.

mod common;

use backwater::animals::Species;
use backwater::shot_view::{self, Open, Zone};
use backwater::weapons::Weapon;
use backwater::{Event, Tuning, World, steps, yd};
use common::*;
use engine::prelude::*;

/// A scenario with the rifle in hand and the shot view on.
fn rifle_world(start: &str) -> World {
    world_with(start, |tuning: &mut Tuning| {
        tuning.hunt.loadout = [Weapon::Rifle, Weapon::Knife];
        tuning.shot_view.on = true;
    })
}

/// An animal of `species`, held grazing `yards` east of the hunter, side on
/// to it; its id.
fn put(world: &mut World, species: Species, yards: f32) -> u32 {
    let at = world.hunter.pos() + vec2(yd(yards), 0.0);
    let id = add_held(world, species, at, true);
    animal_mut(world, id).heading = std::f32::consts::FRAC_PI_2;
    id
}

fn animal(world: &World, id: u32) -> &backwater::animals::Animal {
    world
        .animals
        .iter()
        .find(|a| a.id == id)
        .expect("the animal")
}

/// The scope up on `at`, then the trigger pulled there; the pull's events.
fn scoped_shot(world: &mut World, at: Vec2) -> Vec<Event> {
    let up = Input {
        mouse_right: true,
        ..face(world, at)
    };
    hold(world, up, 3);
    let pull = Input {
        mouse_left: true,
        ..up
    };
    step(world, pull)
}

fn open(world: &World) -> &Open {
    world
        .shot_view
        .open
        .as_ref()
        .expect("the shot view is open")
}

/// Where `zone` will be in the canvas on the next frame.
fn next_point(world: &World, zone: Zone) -> (i32, i32) {
    let mut next = open(world).clone();
    next.frame += 1;
    let at = shot_view::middle_of(&next, zone);
    (at.x.floor() as i32, at.y.floor() as i32)
}

/// The button let go a frame, then a click at `zone`; every event of both.
fn click(world: &mut World, zone: Zone) -> Vec<Event> {
    let mut events = step(world, Input::NONE);
    let at = next_point(world, zone);
    let input = Input {
        mouse_left: true,
        pointer: Some(at),
        ..Input::NONE
    };
    events.extend(step(world, input));
    events
}

fn placed(events: &[Event]) -> Option<Zone> {
    events.iter().find_map(|event| match event {
        Event::Placed { zone, .. } => Some(*zone),
        _ => None,
    })
}

fn killed(events: &[Event]) -> bool {
    events
        .iter()
        .any(|event| matches!(event, Event::Killed { .. }))
}

fn hits(events: &[Event]) -> usize {
    events
        .iter()
        .filter(|event| matches!(event, Event::Hit { .. }))
        .count()
}

#[test]
fn a_scoped_shot_at_a_deer_opens_the_view_and_slows_the_hunt() {
    let mut world = rifle_world("empty");
    let id = put(&mut world, Species::Deer, 40.0);
    let at = animal(&world, id).pos;
    let events = scoped_shot(&mut world, at);
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::Shot {
                weapon: Weapon::Rifle,
                ..
            }
        )),
        "the shot is fired and heard at the pull"
    );
    assert_eq!(hits(&events), 0, "the blow waits for the place");
    assert!(shot_view::is_open(&world));
    assert_eq!(open(&world).animal, id);
    assert!(world.arms.bolt > 0, "the bolt is worked as ever");

    let tick = world.tick;
    let frames = 20;
    hold(&mut world, Input::NONE, frames);
    let passed = world.tick - tick;
    let slow = world.tuning.shot_view.slow;
    let expected = (frames as f32 * slow).round() as u32;
    assert!(
        passed.abs_diff(expected) <= 1,
        "{passed} steps in {frames} frames, at {slow}"
    );
}

#[test]
fn a_head_shot_drops_a_deer() {
    let mut world = rifle_world("empty");
    let id = put(&mut world, Species::Deer, 40.0);
    let at = animal(&world, id).pos;
    scoped_shot(&mut world, at);
    let events = click(&mut world, Zone::Head);
    assert_eq!(placed(&events), Some(Zone::Head));
    assert!(killed(&events));
    assert!(!animal(&world, id).alive());
}

#[test]
fn a_heart_shot_drops_a_hog_that_a_body_shot_would_not() {
    let mut world = rifle_world("empty");
    let id = put(&mut world, Species::Hog, 40.0);
    let at = animal(&world, id).pos;
    scoped_shot(&mut world, at);
    let events = click(&mut world, Zone::Vitals);
    assert_eq!(placed(&events), Some(Zone::Vitals));
    assert!(killed(&events), "the heart drops a hog in one");
}

#[test]
fn a_leg_shot_lames_a_hog_for_good() {
    let mut world = rifle_world("empty");
    let id = put(&mut world, Species::Hog, 40.0);
    let at = animal(&world, id).pos;
    scoped_shot(&mut world, at);
    let events = click(&mut world, Zone::Leg);
    assert_eq!(placed(&events), Some(Zone::Leg));
    assert!(!killed(&events));
    let lame = world.tuning.shot_view.lame;
    let hog = animal(&world, id);
    assert!(hog.alive());
    assert_eq!(hog.lame, lame);
    hold(&mut world, Input::NONE, steps(3.0));
    let hog = animal(&world, id);
    assert!(hog.pace <= lame + 1e-4, "still lame: {}", hog.pace);
    assert!(hog.limping);
}

#[test]
fn a_gut_shot_hog_bleeds_out_and_counts_as_the_rifle_kill() {
    let mut world = rifle_world("empty");
    let id = put(&mut world, Species::Hog, 40.0);
    let at = animal(&world, id).pos;
    scoped_shot(&mut world, at);
    let events = click(&mut world, Zone::Gut);
    assert_eq!(placed(&events), Some(Zone::Gut));
    assert!(!killed(&events), "the gut does not drop it");
    let hp = animal(&world, id).hp;
    assert!(animal(&world, id).bled > 0.0);
    let mut later = Vec::new();
    let mut flee = Input::NONE;
    for _ in 0..steps(world.tuning.shot_view.gut_bleed_for + 2.0) {
        // Keep away from it: the hunter backs off west.
        flee.left = true;
        later.extend(step(&mut world, flee));
    }
    let hog = animal(&world, id);
    assert!(hog.hp < hp, "it bled");
    let kill = later.iter().find_map(|event| match event {
        Event::Killed { weapon, .. } => Some(*weapon),
        _ => None,
    });
    assert_eq!(kill, Some(Weapon::Rifle), "it bled out, the rifle's kill");
}

#[test]
fn a_shoulder_shot_staggers_it_long() {
    let mut world = rifle_world("empty");
    let id = put(&mut world, Species::Hog, 40.0);
    let at = animal(&world, id).pos;
    scoped_shot(&mut world, at);
    let events = click(&mut world, Zone::Shoulder);
    assert_eq!(placed(&events), Some(Zone::Shoulder));
    let hog = animal(&world, id);
    assert!(hog.alive());
    let long = steps(world.tuning.shot_view.shoulder_stagger);
    assert!(hog.stagger + 2 >= long, "{} of {long}", hog.stagger);
    assert!(
        long > steps(world.tuning.impact.stagger),
        "longer than a hit's"
    );
}

#[test]
fn a_click_off_the_body_misses() {
    let mut world = rifle_world("empty");
    let id = put(&mut world, Species::Deer, 40.0);
    let at = animal(&world, id).pos;
    let hp = animal(&world, id).hp;
    scoped_shot(&mut world, at);
    step(&mut world, Input::NONE);
    let corner = Input {
        mouse_left: true,
        pointer: Some((20, shot_view::BAND_TOP as i32 + 20)),
        ..Input::NONE
    };
    let events = step(&mut world, corner);
    assert_eq!(placed(&events), Some(Zone::Miss));
    assert_eq!(hits(&events), 0);
    assert_eq!(animal(&world, id).hp, hp);
}

#[test]
fn no_click_in_time_lands_the_shot_in_the_gut() {
    let mut world = rifle_world("empty");
    let id = put(&mut world, Species::Deer, 40.0);
    let at = animal(&world, id).pos;
    scoped_shot(&mut world, at);
    let window = steps(world.tuning.shot_view.window);
    let events = hold(&mut world, Input::NONE, window + 1);
    assert_eq!(placed(&events), Some(world.tuning.shot_view.late));
    assert_eq!(world.tuning.shot_view.late, Zone::Gut);
    assert_eq!(hits(&events), 1);
}

#[test]
fn the_view_closes_after_the_place_shows_and_the_hunt_runs_again() {
    let mut world = rifle_world("empty");
    let id = put(&mut world, Species::Deer, 40.0);
    let at = animal(&world, id).pos;
    scoped_shot(&mut world, at);
    click(&mut world, Zone::Head);
    assert!(shot_view::is_open(&world), "the place shows a moment");
    let n = steps(world.tuning.shot_view.linger) + 1;
    hold(&mut world, Input::NONE, n);
    assert!(!shot_view::is_open(&world));
    let tick = world.tick;
    hold(&mut world, Input::NONE, 10);
    assert_eq!(world.tick, tick + 10, "full speed again");
    assert!(world.shot_view.label.is_some(), "the word over the body");
}

#[test]
fn the_hunter_holds_still_while_the_view_is_open() {
    let mut world = rifle_world("empty");
    let id = put(&mut world, Species::Deer, 40.0);
    let at = animal(&world, id).pos;
    scoped_shot(&mut world, at);
    let from = world.hunter.pos();
    let walk = Input {
        left: true,
        up: true,
        ..Input::NONE
    };
    hold(&mut world, walk, 20);
    assert!(shot_view::is_open(&world));
    assert_eq!(world.hunter.pos(), from, "no walking in the view");
    assert!(world.arms.scoped, "the scope stays up");
}

#[test]
fn off_in_the_tuning_a_scoped_shot_lands_at_once() {
    let mut world = world_with("empty", |tuning| {
        tuning.hunt.loadout = [Weapon::Rifle, Weapon::Knife];
    });
    assert!(!world.tuning.shot_view.on);
    let id = put(&mut world, Species::Deer, 40.0);
    let at = animal(&world, id).pos;
    let events = scoped_shot(&mut world, at);
    assert!(!shot_view::is_open(&world));
    assert!(killed(&events), "the rifle drops a deer as before");
}

#[test]
fn a_shot_from_the_hip_or_at_small_game_lands_at_once() {
    let mut world = rifle_world("empty");
    let id = put(&mut world, Species::Deer, 40.0);
    let at = animal(&world, id).pos;
    let pull = Input {
        mouse_left: true,
        ..face(&world, at)
    };
    let events = step(&mut world, pull);
    assert!(!shot_view::is_open(&world), "no scope, no view");
    assert!(killed(&events));

    let mut world = rifle_world("empty");
    let id = put(&mut world, Species::Rabbit, 30.0);
    let at = animal(&world, id).pos;
    let events = scoped_shot(&mut world, at);
    assert!(!shot_view::is_open(&world), "a rabbit is not big game");
    assert!(killed(&events));
}

#[test]
fn every_place_of_every_side_is_where_it_is_drawn_either_way_round() {
    for species in [Species::Deer, Species::Hog, Species::Gator] {
        let zones: &[Zone] = if species == Species::Gator {
            &[
                Zone::Head,
                Zone::Vitals,
                Zone::Shoulder,
                Zone::Gut,
                Zone::Leg,
                Zone::Tail,
            ]
        } else {
            &[
                Zone::Head,
                Zone::Vitals,
                Zone::Shoulder,
                Zone::Gut,
                Zone::Leg,
            ]
        };
        for flip in [false, true] {
            let open = Open {
                animal: 1,
                species,
                muzzle: Vec2::ZERO,
                left: 10,
                frame: 0,
                carry: 0.0,
                aim: None,
                flip,
                moving: false,
                sway: 0.0,
                placed: None,
                linger: 0,
            };
            for &zone in zones {
                let at = shot_view::middle_of(&open, zone);
                assert_eq!(
                    shot_view::zone_at(&open, at),
                    zone,
                    "{species:?} {zone:?} flipped {flip}"
                );
            }
            let off = shot_view::middle_of(&open, Zone::Miss);
            assert_eq!(shot_view::zone_at(&open, off), Zone::Miss);
        }
    }
}
