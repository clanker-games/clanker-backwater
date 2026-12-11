//! The deer: alert at its `aware` ring, flight at its `react` ring, both on
//! screen; a stalk while its head is down; a shot that sends every deer in
//! earshot away for good and brings the hog.

mod common;

use backwater::animals::{Species, State};
use backwater::weapons::Weapon;
use backwater::{Event, steps, yd};
use common::*;
use engine::prelude::*;

#[test]
fn walking_at_a_deer_alerts_it_at_aware_and_puts_it_to_flight_at_react_both_on_screen() {
    let mut world = world("deer");
    hold_head(first_mut(&mut world, Species::Deer), false);
    let row = world.tuning.species.deer.clone();
    let (mut alerted, mut fled) = (None, None);
    for _ in 0..steps(6.0) {
        let deer = first(&world, Species::Deer).pos;
        let input = walk_to(&world, deer);
        let events = step(&mut world, input);
        let deer = first(&world, Species::Deer);
        let at = (yards(&world, deer), on_screen(&world, deer.pos));
        for event in events {
            match event {
                Event::Alerted { .. } if alerted.is_none() => alerted = Some(at),
                Event::Fled { .. } if fled.is_none() => fled = Some(at),
                _ => {}
            }
        }
        if fled.is_some() {
            break;
        }
    }
    let (alert_at, alert_seen) = alerted.expect("the deer went on alert");
    let (flee_at, flee_seen) = fled.expect("the deer ran");
    assert!(
        alert_at <= row.aware && alert_at > row.aware - 1.0,
        "alert at {alert_at} yards"
    );
    assert!(
        flee_at <= row.react && flee_at > row.react - 1.0,
        "flight at {flee_at} yards"
    );
    assert!(alert_seen && flee_seen, "both on screen");
}

#[test]
fn a_deer_with_its_head_down_lets_a_sneak_from_behind_reach_it_and_the_knife_kills_clean() {
    let mut world = world("deer");
    {
        let deer = first_mut(&mut world, Species::Deer);
        hold_head(deer, true);
        deer.heading = 0.0;
    }
    step(
        &mut world,
        Input {
            digit_2: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.arms.held, Weapon::Knife);
    let deer = first(&world, Species::Deer).pos;
    for _ in 0..steps(20.0) {
        if yards(&world, first(&world, Species::Deer)) <= 4.0 {
            break;
        }
        let input = Input {
            shift: true,
            ..walk_to(&world, deer)
        };
        step(&mut world, input);
    }
    assert_eq!(
        first(&world, Species::Deer).state,
        State::Graze,
        "it never knew"
    );
    assert!(yards(&world, first(&world, Species::Deer)) <= 4.5);

    let input = Input {
        mouse_left: true,
        ..face(&world, deer)
    };
    let events = step(&mut world, input);
    let killed = events.iter().find_map(|event| match event {
        Event::Killed {
            rep, weapon, clean, ..
        } => Some((*rep, *weapon, *clean)),
        _ => None,
    });
    // 15 × 5.0 for the knife × 1.25 for no harm taken.
    assert_eq!(killed, Some((94, Weapon::Knife, true)));
    // The body carries it; nothing is banked until the haul is home.
    let body = first(&world, Species::Deer);
    assert_eq!(body.kill.map(|kill| kill.rep), Some(94));
    assert_eq!(world.bank.rep, 0);
}

#[test]
fn a_deer_with_its_head_up_sees_the_same_sneak_and_runs() {
    let mut world = world("deer");
    hold_head(first_mut(&mut world, Species::Deer), false);
    let deer = first(&world, Species::Deer).pos;
    let mut ran = false;
    for _ in 0..steps(20.0) {
        let input = Input {
            shift: true,
            ..walk_to(&world, deer)
        };
        let events = step(&mut world, input);
        if events
            .iter()
            .any(|event| matches!(event, Event::Fled { .. }))
        {
            ran = true;
            break;
        }
    }
    assert!(ran);
}

#[test]
fn a_shot_scatters_every_deer_in_earshot_for_good_and_brings_the_hog_at_a_run() {
    let mut world = world("clearing");
    let up = world.hunter.pos() + vec2(0.0, -yd(20.0));
    let hog_from = first(&world, Species::Hog).pos.distance(world.hunter.pos());
    let input = Input {
        mouse_left: true,
        ..face(&world, up)
    };
    let mut events = step(&mut world, input);
    let input = face(&world, up);
    events.extend(hold(&mut world, input, steps(2.0)));

    let deer: Vec<_> = world
        .animals
        .iter()
        .filter(|a| a.species == Species::Deer)
        .collect();
    assert_eq!(deer.len(), 3);
    for deer in &deer {
        assert_eq!(deer.state, State::Flee, "deer {}", deer.id);
        assert!(deer.leaving, "deer {} leaves for good", deer.id);
    }
    let hog = first(&world, Species::Hog);
    assert!(
        events.contains(&Event::Investigated { animal: hog.id }),
        "the hog comes to look"
    );
    let hog_now = hog.pos.distance(world.hunter.pos());
    assert!(
        hog_now < hog_from - yd(10.0),
        "the hog came {} yards",
        (hog_from - hog_now) / yd(1.0)
    );

    // In a while the deer are gone from the clearing.
    let events = hold(&mut world, Input::NONE, steps(20.0));
    let left = events
        .iter()
        .filter(|event| matches!(event, Event::Left { .. }))
        .count();
    assert!(
        world.animals.iter().all(|a| a.species != Species::Deer),
        "{left} left"
    );
}

#[test]
fn an_alert_deer_calms_and_grazes_again_when_nothing_more_happens() {
    let mut world = world("deer");
    hold_head(first_mut(&mut world, Species::Deer), false);
    let deer = first(&world, Species::Deer).pos;
    // Walk in to 33 yards and stand.
    for _ in 0..steps(5.0) {
        if yards(&world, first(&world, Species::Deer)) < 33.0 {
            break;
        }
        let input = walk_to(&world, deer);
        step(&mut world, input);
    }
    assert_eq!(first(&world, Species::Deer).state, State::Alert);
    // Back off out of its ring and wait.
    let away = world.hunter.pos() - vec2(yd(10.0), 0.0);
    for _ in 0..steps(2.0) {
        let input = walk_to(&world, away);
        step(&mut world, input);
    }
    let calm = steps(world.tuning.species.deer.calm + 1.0);
    hold(&mut world, Input::NONE, calm);
    assert_eq!(first(&world, Species::Deer).state, State::Graze);
}
