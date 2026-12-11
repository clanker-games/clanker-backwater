//! M4's swamp rabbit: small and quick to notice, it bolts, and its bolting is
//! a small noise that can put up a deer grazing near it. A shotgun takes it.

mod common;

use backwater::animals::{Species, State};
use backwater::weapons::Weapon;
use backwater::{Event, World, steps, yd};
use common::*;
use engine::prelude::*;

/// The rabbit scenario with the rabbit's head up and the deer's down, both
/// held, and the hunter `yards` west of the rabbit.
fn rabbit_world(yards: f32, change: impl FnOnce(&mut backwater::Tuning)) -> World {
    let mut world = world_with("rabbit", change);
    hold_head(first_mut(&mut world, Species::Rabbit), false);
    hold_head(first_mut(&mut world, Species::Deer), true);
    let rabbit = first(&world, Species::Rabbit).pos;
    put_hunter(&mut world, rabbit - vec2(yd(yards), 0.0));
    world
}

#[test]
fn the_rabbit_is_alert_at_twenty_five_yards_and_bolts_at_fifteen() {
    let mut world = rabbit_world(27.0, |_| {});
    hold(&mut world, Input::NONE, steps(1.0));
    assert_eq!(first(&world, Species::Rabbit).state, State::Graze);

    let rabbit = first(&world, Species::Rabbit).pos;
    put_hunter(&mut world, rabbit - vec2(yd(22.0), 0.0));
    hold(&mut world, Input::NONE, steps(0.5));
    assert_eq!(first(&world, Species::Rabbit).state, State::Alert);

    put_hunter(&mut world, rabbit - vec2(yd(13.0), 0.0));
    let events = hold(&mut world, Input::NONE, steps(0.5));
    let id = first(&world, Species::Rabbit).id;
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Fled { animal } if *animal == id)),
        "{events:?}"
    );
}

/// Whether the deer is up and running a few seconds after the hunter puts
/// the rabbit up.
fn deer_put_up(stampede: f32) -> bool {
    let mut world = rabbit_world(13.0, |tuning| tuning.species.rabbit.stampede = stampede);
    let deer = first(&world, Species::Deer).id;
    let hunter = world.hunter.pos();
    assert!(first(&world, Species::Deer).pos.distance(hunter) > yd(20.0));
    let events = hold(&mut world, Input::NONE, steps(3.0));
    events
        .iter()
        .any(|e| matches!(e, Event::Fled { animal } if *animal == deer))
}

#[test]
fn a_bolting_rabbit_puts_up_the_deer_grazing_by_it() {
    assert!(deer_put_up(10.0), "the rabbit's bolt puts the deer up");
    assert!(!deer_put_up(0.0), "a silent bolt does not");
}

#[test]
fn a_shotgun_takes_a_rabbit() {
    let mut world = rabbit_world(6.0, |_| {});
    assert_eq!(world.arms.held, Weapon::Shotgun);
    let rabbit = first(&world, Species::Rabbit).pos;
    let input = Input {
        mouse_left: true,
        ..face(&world, rabbit)
    };
    let mut events = step(&mut world, input);
    let still = face(&world, rabbit);
    events.extend(step(&mut world, still));
    let killed = events.iter().find_map(|event| match event {
        Event::Killed {
            species: Species::Rabbit,
            rep,
            weapon,
            ..
        } => Some((*rep, *weapon)),
        _ => None,
    });
    // 5 × 2.5 × 1.25 for no harm taken, rounded.
    assert_eq!(killed, Some((16, Weapon::Shotgun)));
    assert_eq!(world.tuning.species.rabbit.cash, 10);
}

#[test]
fn the_clearing_has_its_rabbits() {
    let world = world("clearing");
    let rabbits = world
        .animals
        .iter()
        .filter(|animal| animal.species == Species::Rabbit)
        .count();
    assert_eq!(rabbits, world.tuning.clearing.rabbits as usize);
    assert_eq!(rabbits, 3);
}
