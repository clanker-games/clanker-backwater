//! The scoped rifle (M3): one shot kills a deer far past the shotgun's reach,
//! two take a hog side on, the bolt holds the next shot for its time, the woods
//! stop a bullet, the shot is heard across the clearing, and the scope on the
//! right button slides the view toward the pointer.

mod common;

use backwater::animals::{Species, State};
use backwater::weapons::Weapon;
use backwater::{Event, Tuning, World, steps, yd};
use common::*;
use engine::prelude::*;

/// A scenario with the rifle and the knife, the rifle in hand.
fn rifle_world(start: &str) -> World {
    world_with(start, |tuning: &mut Tuning| {
        tuning.hunt.loadout = [Weapon::Rifle, Weapon::Knife];
    })
}

/// A pull of the trigger at `at`, then the button let go.
fn fire_at(world: &mut World, at: Vec2) -> Vec<Event> {
    let input = Input {
        mouse_left: true,
        ..face(world, at)
    };
    let events = step(world, input);
    step(world, face(world, at));
    events
}

fn shots(events: &[Event]) -> usize {
    events
        .iter()
        .filter(|e| {
            matches!(
                e,
                Event::Shot {
                    weapon: Weapon::Rifle,
                    ..
                }
            )
        })
        .count()
}

#[test]
fn one_shot_kills_a_deer_far_past_the_shotgun_and_the_scope_brings_it_on_screen() {
    let mut world = rifle_world("deer");
    assert_eq!(world.arms.held, Weapon::Rifle);
    // The deer 100 yards east, grazing: off the screen, past the shotgun's 30.
    let far = world.hunter.pos() + vec2(yd(100.0), 0.0);
    {
        let deer = first_mut(&mut world, Species::Deer);
        deer.pos = far;
        hold_head(deer, true);
    }
    assert!(!on_screen(&world, far));
    // The scope up, the pointer at the right edge: the view slides east.
    let (w, h) = World::CANVAS_SIZE;
    let edge = Input {
        mouse_right: true,
        pointer: Some((w as i32 - 8, h as i32 / 2)),
        ..Input::NONE
    };
    hold(&mut world, edge, 90);
    assert!(world.arms.scoped);
    assert!(on_screen(&world, far), "the scope shows it");

    let input = Input {
        mouse_right: true,
        mouse_left: true,
        ..face(&world, far)
    };
    let events = step(&mut world, input);
    let killed = events.iter().find_map(|event| match event {
        Event::Killed {
            species,
            rep,
            weapon,
            clean,
            ..
        } => Some((*species, *rep, *weapon, *clean)),
        _ => None,
    });
    // 15 × 1.0 for the rifle × 1.25 for no harm taken.
    assert_eq!(killed, Some((Species::Deer, 19, Weapon::Rifle, true)));
}

#[test]
fn the_bolt_holds_the_next_shot_for_its_time() {
    let mut world = rifle_world("empty");
    let at = world.hunter.pos() + vec2(80.0, 0.0);
    let mut fired_at = Vec::new();
    for _ in 0..steps(4.0) {
        let events = fire_at(&mut world, at);
        if shots(&events) > 0 {
            fired_at.push(world.tick);
        }
    }
    assert!(fired_at.len() >= 2, "{fired_at:?}");
    let gap = fired_at[1] - fired_at[0];
    let bolt = steps(world.tuning.rifle.bolt);
    assert!(
        gap >= bolt && gap <= bolt + 2,
        "{gap} steps between shots, the bolt {bolt}"
    );
}

#[test]
fn a_hog_side_on_takes_two_shots() {
    let mut world = rifle_world("hog");
    let hog = first(&world, Species::Hog).pos;
    // Its flank to the hunter, who stands west of it.
    {
        let hog = first_mut(&mut world, Species::Hog);
        hold_head(hog, true);
        hog.heading = -std::f32::consts::FRAC_PI_2;
    }
    let events = fire_at(&mut world, hog);
    let hit = events.iter().find_map(|e| match e {
        Event::Hit { damage, .. } => Some(*damage),
        _ => None,
    });
    assert_eq!(hit, Some(world.tuning.rifle.damage));
    assert!(first(&world, Species::Hog).alive());
    let mut killed = false;
    for _ in 0..steps(2.0) {
        let hog = first(&world, Species::Hog).pos;
        let events = fire_at(&mut world, hog);
        if events.iter().any(|e| matches!(e, Event::Killed { .. })) {
            killed = true;
            break;
        }
    }
    assert!(killed, "the second shot kills it");
}

#[test]
fn the_woods_stop_a_bullet() {
    let world = rifle_world("empty");
    let from = world.hunter.pos();
    let north = backwater::rifle::flight(&world, from, vec2(0.0, -1.0));
    assert!(
        north < yd(world.tuning.rifle.range),
        "{north} px north, into the woods"
    );
    let end = from + vec2(0.0, -north - 1.0);
    assert_eq!(
        backwater::terrain::Ground::at(&world.map, end),
        backwater::terrain::Ground::Woods
    );
    // A deer behind the trees is not hit.
    let mut world = world;
    let behind = vec2(from.x, from.y - north - yd(6.0));
    {
        let deer = backwater::scenarios::add(&mut world, Species::Deer, behind);
        hold_head(&mut world.animals[deer], true);
    }
    let events = fire_at(&mut world, behind);
    assert!(!events.iter().any(|e| matches!(e, Event::Hit { .. })));
}

#[test]
fn a_shot_is_heard_across_the_clearing_and_sends_every_deer_away_for_good() {
    let mut world = rifle_world("clearing");
    let up = world.hunter.pos() + vec2(0.0, -80.0);
    fire_at(&mut world, up);
    hold(&mut world, Input::NONE, 30);
    for deer in world.animals.iter().filter(|a| a.species == Species::Deer) {
        assert_eq!(deer.state, State::Flee, "deer {}", deer.id);
        assert!(deer.leaving, "deer {} leaves for good", deer.id);
    }
}

#[test]
fn a_kill_the_rifle_touched_is_a_rifle_kill_however_it_ends() {
    let mut world = rifle_world("hog");
    let index = world
        .animals
        .iter()
        .position(|a| a.species == Species::Hog)
        .expect("the hog");
    let mut events = Vec::new();
    backwater::animals::harm(&mut world, index, 1.0, Weapon::Rifle, &mut events);
    backwater::animals::harm(&mut world, index, 100.0, Weapon::Knife, &mut events);
    let weapon = events.iter().find_map(|e| match e {
        Event::Killed { weapon, .. } => Some(*weapon),
        _ => None,
    });
    assert_eq!(weapon, Some(Weapon::Rifle));
}

#[test]
fn the_scope_slides_the_view_only_with_the_rifle_and_no_farther_than_its_reach() {
    let mut world = rifle_world("empty");
    let start = world.camera;
    let (w, h) = World::CANVAS_SIZE;
    let corner = Input {
        mouse_right: true,
        pointer: Some((w as i32 - 1, h as i32 - 1)),
        ..Input::NONE
    };
    hold(&mut world, corner, 120);
    let most = yd(world.tuning.rifle.scope_reach);
    assert!(world.arms.scope.length() <= most + 1.0);
    assert!(
        world.arms.scope.length() >= most - 1.0,
        "{:?}",
        world.arms.scope
    );
    assert!(
        world.camera.x > start.x + 100.0,
        "{:?} from {start:?}",
        world.camera
    );
    // Let go: the view comes back.
    hold(
        &mut world,
        Input {
            pointer: corner.pointer,
            ..Input::NONE
        },
        120,
    );
    assert!(!world.arms.scoped);
    assert_eq!(world.arms.scope, Vec2::ZERO);

    // With the knife, the right button is the thrust and the view stays.
    let mut world = rifle_world("empty");
    step(
        &mut world,
        Input {
            digit_2: true,
            ..Input::NONE
        },
    );
    let before = world.camera;
    hold(&mut world, corner, 120);
    assert!(!world.arms.scoped);
    assert!((world.camera.x - before.x).abs() < yd(world.tuning.camera.lead) + 4.0);
}
