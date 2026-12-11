//! The hunter: the gaits' speeds and noise, the roll and its safe part, the
//! stamina they share, and harm and death.

mod common;

use backwater::hunter::Gait;
use backwater::noise::NoiseKind;
use backwater::terrain::Ground;
use backwater::{Event, steps, yd};
use common::*;
use engine::prelude::*;

#[test]
fn a_second_of_walking_covers_the_walk_speed_and_sneaking_half_of_it() {
    let mut world = world("empty");
    let tuning = world.tuning.hunter.clone();
    let start = world.hunter.pos();
    hold(
        &mut world,
        Input {
            right: true,
            ..Input::NONE
        },
        60,
    );
    let walked = (world.hunter.pos().x - start.x) / yd(1.0);
    assert!((walked - tuning.walk).abs() < 0.5, "walked {walked} yards");

    let start = world.hunter.pos();
    hold(
        &mut world,
        Input {
            left: true,
            shift: true,
            ..Input::NONE
        },
        60,
    );
    let sneaked = (start.x - world.hunter.pos().x) / yd(1.0);
    assert!(
        (sneaked - tuning.sneak).abs() < 0.5,
        "sneaked {sneaked} yards"
    );
    assert_eq!(world.hunter.gait, Gait::Sneak);
}

#[test]
fn each_gait_makes_its_noise_once_a_stride() {
    for (shift, sprint, loudness) in [(false, false, 5.0), (true, false, 2.0), (false, true, 20.0)]
    {
        let mut world = world("empty");
        let input = Input {
            right: true,
            shift,
            a: sprint,
            ..Input::NONE
        };
        let mut heard = Vec::new();
        for _ in 0..90 {
            step(&mut world, input);
            // The ground under a step changes its loudness: the trail east of
            // the start is quieter (tests/terrain.rs).
            heard.extend(
                world
                    .noises
                    .list
                    .iter()
                    .filter(|n| n.kind == NoiseKind::Step)
                    .map(|n| {
                        let ground = Ground::at(&world.map, n.pos);
                        n.loudness / world.tuning.terrain.of(ground).noise
                    }),
            );
        }
        assert!(heard.len() >= 2, "{loudness}: {heard:?}");
        assert!(
            heard.iter().all(|&l| (l - loudness).abs() < 0.001),
            "{loudness}: {heard:?}"
        );
    }
}

#[test]
fn holding_a_sprints_and_spends_stamina_and_standing_gets_it_back() {
    let mut world = world("empty");
    hold(
        &mut world,
        Input {
            up: true,
            a: true,
            ..Input::NONE
        },
        60,
    );
    assert_eq!(world.hunter.gait, Gait::Sprint);
    let left = world.hunter.stamina;
    assert!(left < world.tuning.hunter.stamina - 15.0, "{left}");
    hold(&mut world, Input::NONE, 120);
    assert!(world.hunter.stamina > left + 15.0);
}

#[test]
fn a_tap_of_a_rolls_as_it_is_let_go_three_times_on_a_full_pool() {
    let mut world = world("empty");
    let mut rolls = 0;
    for _ in 0..4 {
        let mut events = hold(
            &mut world,
            Input {
                right: true,
                a: true,
                ..Input::NONE
            },
            3,
        );
        events.extend(step(
            &mut world,
            Input {
                right: true,
                ..Input::NONE
            },
        ));
        events.extend(hold(
            &mut world,
            Input {
                right: true,
                ..Input::NONE
            },
            steps(1.4),
        ));
        rolls += events.iter().filter(|e| matches!(e, Event::Rolled)).count();
        // Back where it started, so the woods never stop it.
        world
            .hunter
            .place(world.map.cell_rect(Cell::new(20, 19)).center());
    }
    assert_eq!(rolls, 3, "a full pool pays for three rolls, not four");
}

#[test]
fn the_first_part_of_a_roll_is_safe_and_the_rest_is_not() {
    let mut world = world("empty");
    let tuning = world.tuning.hunter.clone();
    hold(
        &mut world,
        Input {
            right: true,
            a: true,
            ..Input::NONE
        },
        2,
    );
    step(&mut world, Input::NONE);
    assert!(world.hunter.rolling());
    let mut events = Vec::new();
    assert!(!world.hunter.take_hit(vec2(1.0, 0.0), &tuning, &mut events));
    hold(&mut world, Input::NONE, steps(tuning.roll_safe));
    assert!(world.hunter.rolling(), "still rolling past its safe part");
    assert!(world.hunter.take_hit(vec2(1.0, 0.0), &tuning, &mut events));
    assert_eq!(
        events,
        [Event::Hurt {
            health: tuning.health - 1
        }]
    );
}

#[test]
fn a_hit_leaves_a_moment_of_safety_and_the_last_one_kills() {
    let mut world = world("empty");
    let tuning = world.tuning.hunter.clone();
    let mut events = Vec::new();
    for _ in 0..tuning.health {
        assert!(world.hunter.take_hit(vec2(0.0, 1.0), &tuning, &mut events));
        assert!(
            !world.hunter.take_hit(vec2(0.0, 1.0), &tuning, &mut events),
            "safe just after"
        );
        hold(&mut world, Input::NONE, steps(tuning.hurt_safe) + 1);
    }
    assert!(world.hunter.dead);
    assert_eq!(events.last(), Some(&Event::Died));
}

#[test]
fn after_a_death_in_a_scenario_enter_starts_it_again_with_the_bank_kept() {
    let mut world = world("empty");
    let tuning = world.tuning.hunter.clone();
    world.bank.rep = 120;
    let mut events = Vec::new();
    for _ in 0..tuning.health {
        world.hunter.safe = 0;
        world.hunter.take_hit(vec2(0.0, 1.0), &tuning, &mut events);
    }
    hold(&mut world, Input::NONE, 40);
    let events = hold(
        &mut world,
        Input {
            start: true,
            ..Input::NONE
        },
        1,
    );
    assert_eq!(events, [Event::Restarted]);
    assert!(!world.hunter.dead);
    assert_eq!(world.hunter.health, tuning.health);
    assert_eq!(world.bank.rep, 120);
    assert_eq!(world.scenario, "empty");
}

#[test]
fn the_hunter_faces_the_pointer() {
    let mut world = world("empty");
    let below = world.hunter.pos() + vec2(0.0, 40.0);
    let input = face(&world, below);
    step(&mut world, input);
    let facing = world.hunter.facing();
    assert!(facing.y > 0.99, "{facing:?}");
}
