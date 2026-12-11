//! The shotgun and the knife: two shells and a slow reload, a spread that is
//! deadly close and weak past its range, swapping, and the reputation a kill
//! earns by the loudest weapon of its encounter.

mod common;

use backwater::animals::Species;
use backwater::weapons::{self, Weapon};
use backwater::{Event, World, steps, yd};
use common::*;
use engine::prelude::*;

/// The deer of the `deer` scenario, head down, `yards` east of the hunter.
fn deer_at(yards: f32) -> World {
    let mut world = world("deer");
    let at = world.hunter.pos() + vec2(yd(yards), 0.0);
    let deer = first_mut(&mut world, Species::Deer);
    hold_head(deer, true);
    deer.pos = at;
    world
}

fn fire_at(world: &mut World, at: Vec2) -> Vec<Event> {
    let input = Input {
        mouse_left: true,
        ..face(world, at)
    };
    let mut events = step(world, input);
    let still = face(world, at);
    events.extend(step(world, still));
    events
}

fn kill(events: &[Event]) -> Option<(u32, Weapon, bool)> {
    events.iter().find_map(|event| match event {
        Event::Killed {
            rep, weapon, clean, ..
        } => Some((*rep, *weapon, *clean)),
        _ => None,
    })
}

#[test]
fn the_shotgun_holds_two_shells_and_an_empty_pull_loads_them_one_at_a_time() {
    let mut world = world("empty");
    let east = world.hunter.pos() + vec2(80.0, 0.0);
    let shots = |events: &[Event]| {
        events
            .iter()
            .filter(|e| matches!(e, Event::Shot { .. }))
            .count()
    };
    let mut fired = 0;
    for _ in 0..3 {
        fired += shots(&fire_at(&mut world, east));
        hold(&mut world, Input::NONE, steps(0.3));
    }
    assert_eq!(fired, 2, "two shells, then a click");
    assert_eq!(world.arms.shells, 0);
    assert!(world.arms.loading.is_some(), "the empty pull starts a load");
    let load = steps(world.tuning.weapons.load_time);
    let events = hold(&mut world, Input::NONE, load * 2);
    let loaded: Vec<_> = events
        .iter()
        .filter(|e| matches!(e, Event::Loaded { .. }))
        .collect();
    assert_eq!(
        loaded,
        [&Event::Loaded { shells: 1 }, &Event::Loaded { shells: 2 }]
    );
}

#[test]
fn b_loads_a_shell_after_one_shot() {
    let mut world = world("empty");
    let east = world.hunter.pos() + vec2(80.0, 0.0);
    fire_at(&mut world, east);
    assert_eq!(world.arms.shells, 1);
    step(
        &mut world,
        Input {
            b: true,
            ..Input::NONE
        },
    );
    let load = steps(world.tuning.weapons.load_time);
    hold(&mut world, Input::NONE, load);
    assert_eq!(world.arms.shells, 2);
}

#[test]
fn a_close_shot_kills_a_deer_and_earns_the_shotgun_s_multiplier() {
    let mut world = deer_at(6.0);
    let deer = first(&world, Species::Deer).pos;
    let events = fire_at(&mut world, deer);
    // 15 × 2.5 × 1.25 for no harm taken, rounded.
    assert_eq!(kill(&events), Some((47, Weapon::Shotgun, true)));
}

#[test]
fn a_shot_past_its_range_only_wounds_and_the_deer_runs() {
    let mut world = deer_at(25.0);
    let deer = first(&world, Species::Deer).pos;
    let events = fire_at(&mut world, deer);
    assert!(
        events.iter().any(|e| matches!(e, Event::Hit { .. })),
        "{events:?}"
    );
    assert_eq!(kill(&events), None);
    assert!(events.iter().any(|e| matches!(e, Event::Fled { .. })));
}

#[test]
fn the_shot_falls_off_from_half_its_range_to_none_at_twice_it() {
    assert_eq!(weapons::falloff(5.0, 15.0), 1.0);
    assert_eq!(weapons::falloff(7.5, 15.0), 1.0);
    assert!((weapons::falloff(18.75, 15.0) - 0.5).abs() < 0.001);
    assert_eq!(weapons::falloff(30.0, 15.0), 0.0);
}

#[test]
fn a_kill_counts_the_loudest_weapon_of_its_encounter_not_the_last_blow() {
    // Wounded by the shotgun, finished by the knife: a shotgun kill.
    let mut world = deer_at(25.0);
    let deer = first(&world, Species::Deer).pos;
    fire_at(&mut world, deer);
    hold(&mut world, Input::NONE, steps(0.5));
    {
        let hunter = world.hunter.pos();
        let deer = first_mut(&mut world, Species::Deer);
        deer.pos = hunter + vec2(yd(3.5), 0.0);
        deer.hp = 0.1;
    }
    step(
        &mut world,
        Input {
            digit_2: true,
            ..Input::NONE
        },
    );
    let deer = first(&world, Species::Deer).pos;
    let input = Input {
        mouse_left: true,
        ..face(&world, deer)
    };
    let events = step(&mut world, input);
    let (_, weapon, _) = kill(&events).expect("the knife finished it");
    assert_eq!(weapon, Weapon::Shotgun);
}

#[test]
fn the_digits_and_the_wheel_swap_the_weapon() {
    let mut world = world("empty");
    assert_eq!(world.arms.held, Weapon::Shotgun);
    step(
        &mut world,
        Input {
            digit_2: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.arms.held, Weapon::Knife);
    step(
        &mut world,
        Input {
            wheel: 1,
            ..Input::NONE
        },
    );
    assert_eq!(world.arms.held, Weapon::Shotgun);
    step(&mut world, Input::NONE);
    step(
        &mut world,
        Input {
            wheel: -1,
            ..Input::NONE
        },
    );
    assert_eq!(world.arms.held, Weapon::Knife);
    step(
        &mut world,
        Input {
            digit_1: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.arms.held, Weapon::Shotgun);
}

#[test]
fn a_slash_turned_away_from_the_deer_misses_it() {
    let mut world = deer_at(3.5);
    step(
        &mut world,
        Input {
            digit_2: true,
            ..Input::NONE
        },
    );
    let behind = world.hunter.pos() - vec2(yd(5.0), 0.0);
    let input = Input {
        mouse_left: true,
        ..face(&world, behind)
    };
    let events = step(&mut world, input);
    assert!(events.contains(&Event::Slashed));
    assert!(!events.iter().any(|e| matches!(e, Event::Hit { .. })));
}

#[test]
fn a_thrust_comes_after_its_wind_and_reaches_farther_than_a_slash() {
    let mut world = deer_at(5.0);
    step(
        &mut world,
        Input {
            digit_2: true,
            ..Input::NONE
        },
    );
    let deer = first(&world, Species::Deer).pos;
    let input = Input {
        mouse_right: true,
        ..face(&world, deer)
    };
    let mut events = step(&mut world, input);
    assert!(!events.contains(&Event::Thrust));
    let wind = steps(world.tuning.weapons.thrust_wind);
    let still = face(&world, deer);
    events.extend(hold(&mut world, still, wind));
    assert!(events.contains(&Event::Thrust));
    // 5 yards: in a thrust's reach of its 2.5-yard body, not a slash's.
    assert_eq!(
        kill(&events).map(|(_, weapon, clean)| (weapon, clean)),
        Some((Weapon::Knife, true))
    );
}
