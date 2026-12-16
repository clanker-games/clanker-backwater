//! How a blow feels (`impact.rs`): the freeze, the flash, the shove away from
//! the hunter, the stagger and the limp, the blood and the dust, the shake and
//! the red edge when the hunter is hurt, the muzzle's flash, and the thud.

mod common;

use backwater::animals::{self, Species, State};
use backwater::impact;
use backwater::terrain::Ground;
use backwater::weapons::Weapon;
use backwater::{Event, World, steps, yd};
use common::*;
use engine::prelude::*;

/// An empty clearing with the hit freeze as the tuning has it.
fn felt() -> World {
    world_with("empty", |tuning| {
        let whole = backwater::Tuning::default();
        tuning.impact.freeze = whole.impact.freeze;
        tuning.impact.freeze_kill = whole.impact.freeze_kill;
    })
}

/// A held deer `yards` east of the hunter; its index.
fn deer_east(world: &mut World, yards: f32) -> usize {
    let at = world.hunter.pos() + vec2(yd(yards), 0.0);
    add_held(world, Species::Deer, at, true);
    world.animals.len() - 1
}

fn strike(world: &mut World, index: usize, damage: f32, weapon: Weapon) -> Vec<Event> {
    let mut events = Vec::new();
    animals::harm(world, index, damage, weapon, &mut events);
    events
}

fn life(world: &World, index: usize) -> f32 {
    world.row_of(&world.animals[index]).hp
}

#[test]
fn a_hit_holds_the_hunt_still_a_moment_and_a_kill_holds_it_longer() {
    let mut world = felt();
    let index = deer_east(&mut world, 8.0);
    let whole = life(&world, index);
    strike(&mut world, index, whole * 0.2, Weapon::Shotgun);
    let hit = world.feel.freeze;
    assert_eq!(hit, steps(world.tuning.impact.freeze));
    assert!(hit > 0);
    let tick = world.tick;
    hold(&mut world, Input::NONE, hit);
    assert_eq!(world.tick, tick, "no step passes in the freeze");
    step(&mut world, Input::NONE);
    assert_eq!(world.tick, tick + 1, "the hunt goes on after it");

    let index = deer_east(&mut world, 10.0);
    let whole = life(&world, index);
    strike(&mut world, index, whole * 2.0, Weapon::Shotgun);
    assert_eq!(world.feel.freeze, steps(world.tuning.impact.freeze_kill));
    assert!(world.feel.freeze > hit, "a kill holds longer than a hit");
}

#[test]
fn a_shot_pressed_in_the_freeze_fires_when_it_ends() {
    let mut world = felt();
    let index = deer_east(&mut world, 30.0);
    let whole = life(&world, index);
    strike(&mut world, index, whole * 0.2, Weapon::Shotgun);
    let east = world.hunter.pos() + vec2(80.0, 0.0);
    let press = Input {
        mouse_left: true,
        ..face(&world, east)
    };
    let mut shots = 0;
    for _ in 0..world.feel.freeze + 2 {
        shots += step(&mut world, press)
            .iter()
            .filter(|event| matches!(event, Event::Shot { .. }))
            .count();
    }
    assert_eq!(shots, 1, "the press waited out the freeze, and fired once");
}

#[test]
fn a_struck_animal_flashes_white_and_then_stops() {
    let mut world = world("empty");
    let index = deer_east(&mut world, 8.0);
    let whole = life(&world, index);
    strike(&mut world, index, whole * 0.2, Weapon::Shotgun);
    assert_eq!(world.animals[index].flash, steps(world.tuning.impact.flash));
    let n = steps(world.tuning.impact.flash);
    hold(&mut world, Input::NONE, n);
    assert_eq!(world.animals[index].flash, 0);
}

#[test]
fn a_blow_shoves_the_animal_away_from_the_hunter_and_spills_blood() {
    // A killing blow, so the body moves by the shove alone and not its legs.
    let mut world = world("empty");
    let index = deer_east(&mut world, 8.0);
    let whole = life(&world, index);
    let before = world.animals[index].pos;
    let bursts = world.bursts.len();
    strike(&mut world, index, whole * 2.0, Weapon::Shotgun);
    assert!(!world.animals[index].alive());
    assert!(
        world.bursts.len() >= bursts + 2,
        "blood, and dust for a hard shove"
    );
    let n = steps(world.tuning.impact.push_time) + 1;
    hold(&mut world, Input::NONE, n);
    let moved = world.animals[index].pos - before;
    let push = world.tuning.impact.push.shotgun;
    assert!(moved.x > yd(push) * 0.8, "shoved east, away: {moved:?}");
    assert!(
        moved.x < yd(push) * 1.2,
        "about the shotgun's yards: {moved:?}"
    );
    assert!(moved.y.abs() < yd(0.5), "straight away: {moved:?}");
}

#[test]
fn a_weak_blow_shoves_less_than_a_hard_one() {
    let mut world = world("empty");
    let weak = deer_east(&mut world, 8.0);
    let whole = life(&world, weak);
    strike(&mut world, weak, whole * 0.05, Weapon::Shotgun);
    let hard = deer_east(&mut world, 8.0);
    strike(&mut world, hard, whole * 0.6, Weapon::Shotgun);
    let knock = |index: usize| world.animals[index].knock.length();
    assert!(knock(weak) < knock(hard));
    assert!(knock(weak) > 0.0, "even a weak blow moves it some");
}

#[test]
fn a_charging_hog_barely_gives_ground_and_does_not_stagger() {
    let mut world = world("empty");
    let at = world.hunter.pos() + vec2(yd(8.0), 0.0);
    let still = backwater::scenarios::add(&mut world, Species::Hog, at);
    let charging = backwater::scenarios::add(&mut world, Species::Hog, at);
    world.animals[charging].state = State::Charge;
    let whole = life(&world, still);
    strike(&mut world, still, whole * 0.2, Weapon::Shotgun);
    strike(&mut world, charging, whole * 0.2, Weapon::Shotgun);
    let ratio = world.animals[charging].knock.length() / world.animals[still].knock.length();
    let expected = world.tuning.impact.push_charging;
    assert!(
        (ratio - expected).abs() < 0.01,
        "{ratio} against {expected}"
    );
    assert_eq!(
        world.animals[charging].stagger, 0,
        "the charge is not broken"
    );
    assert!(world.animals[still].stagger > 0);
}

#[test]
fn a_shove_never_puts_a_land_animal_in_the_deep_water_or_the_woods() {
    let mut world = world("empty");
    let area = world.map_rect();
    // Grass with deep water or woods a yard or two east of it.
    let mut found = None;
    let mut y = area.y + yd(2.0);
    'search: while y < area.y + area.h - yd(2.0) {
        let mut x = area.x + yd(2.0);
        while x < area.x + area.w - yd(4.0) {
            let here = vec2(x, y);
            let east = here + vec2(yd(1.5), 0.0);
            if Ground::at(&world.map, here) == Ground::Grass
                && matches!(Ground::at(&world.map, east), Ground::Water | Ground::Woods)
            {
                found = Some(here);
                break 'search;
            }
            x += yd(0.5);
        }
        y += yd(1.0);
    }
    let here = found.expect("grass beside water or woods on the map");
    world.hunter.place(here - vec2(yd(6.0), 0.0));
    let index = backwater::scenarios::add(&mut world, Species::Deer, here);
    hold_head(&mut world.animals[index], true);
    let whole = life(&world, index);
    // A killing blow, so the body moves by the shove alone.
    strike(&mut world, index, whole * 2.0, Weapon::Shotgun);
    for _ in 0..steps(world.tuning.impact.push_time) + 1 {
        step(&mut world, Input::NONE);
        let ground = Ground::at(&world.map, world.animals[index].pos);
        assert!(
            !matches!(ground, Ground::Water | Ground::Woods),
            "shoved onto {ground:?}"
        );
    }
}

#[test]
fn a_struck_animal_staggers_slowly_and_then_comes_back_to_its_pace() {
    let mut world = world("empty");
    let index = deer_east(&mut world, 8.0);
    let heading = world.animals[index].heading;
    let whole = life(&world, index);
    strike(&mut world, index, whole * 0.2, Weapon::Shotgun);
    assert_ne!(world.animals[index].heading, heading, "it flinches");
    step(&mut world, Input::NONE);
    let slow = world.tuning.impact.stagger_speed;
    assert!((world.animals[index].pace - slow).abs() < 1e-4);
    let n = steps(world.tuning.impact.stagger);
    hold(&mut world, Input::NONE, n);
    assert_eq!(world.animals[index].pace, 1.0, "the stagger wears off");
}

#[test]
fn an_animal_under_half_its_life_limps_slower_and_drips_blood() {
    let mut world = world("empty");
    let index = deer_east(&mut world, 30.0);
    let whole = life(&world, index);
    world.animals[index].hp = whole * 0.4;
    step(&mut world, Input::NONE);
    let animal = &world.animals[index];
    assert!(animal.limping);
    assert!((animal.pace - world.tuning.impact.limp_speed).abs() < 1e-4);
    let bursts = world.bursts.len();
    let n = steps(world.tuning.impact.drip_every) + 1;
    hold(&mut world, Input::NONE, n);
    assert!(world.bursts.len() > bursts, "a drop of blood behind it");

    world.animals[index].hp = whole;
    step(&mut world, Input::NONE);
    assert!(!world.animals[index].limping, "whole again, it walks");
}

#[test]
fn the_hunter_hurt_shakes_the_view_and_reddens_its_edge() {
    let mut world = world("empty");
    assert_eq!(world.feel.hurt, 0);
    impact::step(&mut world, 0, &[Event::Hurt { health: 2 }]);
    assert_eq!(world.feel.hurt, steps(world.tuning.impact.hurt_edge));
    assert!(world.feel.shake > 0);
    assert_eq!(world.feel.shake_px, world.tuning.impact.shake_hurt);
    let mut moved = false;
    for _ in 0..world.feel.shake {
        moved |= impact::shake(&world) != Vec2::ZERO;
        world.feel.frames += 1;
    }
    assert!(moved, "the view jitters");
    let n = steps(world.tuning.impact.hurt_edge) * 2 + 2;
    hold(&mut world, Input::NONE, n);
    assert_eq!(world.feel.hurt, 0);
    assert_eq!(world.feel.shake, 0);
    assert_eq!(impact::shake(&world), Vec2::ZERO);
}

#[test]
fn a_shot_flashes_at_the_muzzle() {
    let mut world = world("empty");
    let bursts = world.bursts.len();
    let at = world.hunter.pos();
    impact::step(
        &mut world,
        0,
        &[Event::Shot {
            x: at.x,
            y: at.y,
            weapon: Weapon::Shotgun,
        }],
    );
    assert_eq!(world.bursts.len(), bursts + 1);
}

#[test]
fn a_hit_sounds_a_thud_that_is_no_animal_voice() {
    assert_eq!(
        World::sound(&Event::Hit {
            animal: 1,
            damage: 1.0
        }),
        Some("hit")
    );
}

#[test]
fn turned_off_in_the_tuning_a_blow_neither_freezes_nor_shoves() {
    let mut world = world_with("empty", |tuning| {
        tuning.impact.freeze = 0.0;
        tuning.impact.freeze_kill = 0.0;
        tuning.impact.push = impact::PerWeapon {
            rifle: 0.0,
            shotgun: 0.0,
            revolver: 0.0,
            spear: 0.0,
            knife: 0.0,
        };
        tuning.impact.stagger = 0.0;
        tuning.impact.shake_hit = 0.0;
        tuning.impact.shake_kill = 0.0;
    });
    let index = deer_east(&mut world, 8.0);
    let before = world.animals[index].pos;
    let whole = life(&world, index);
    strike(&mut world, index, whole * 0.2, Weapon::Shotgun);
    assert_eq!(world.feel.freeze, 0);
    assert_eq!(world.feel.shake, 0);
    assert!(world.animals[index].pos.distance(before) < 0.01);
    assert_eq!(world.animals[index].pace, 1.0);
}
