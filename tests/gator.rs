//! The gator: it lies under the water and hears splashes, holds still at a
//! shot, gapes for its telegraph before every lunge, holds a bitten hunter in
//! its death roll that a roll breaks, and lies open after with its flank
//! showing. And the chain the design asks of M2 (design, "Milestones"): a shot
//! puts the deer to flight, the deer splash through the shallows, and the
//! splash, not the shot, wakes the gator. No code names the chain; it comes of
//! the noises alone.

mod common;

use backwater::animals::{self, Species, State};
use backwater::noise::NoiseKind;
use backwater::terrain::Ground;
use backwater::{Event, World, steps, yd};
use common::*;
use engine::prelude::*;

fn shoot_at(world: &mut World, at: Vec2) -> Vec<Event> {
    let input = Input {
        mouse_left: true,
        ..face(world, at)
    };
    step(world, input)
}

#[test]
fn a_shot_puts_the_deer_to_flight_and_their_splash_wakes_the_gator() {
    let mut world = world("pond");
    let gator = first(&world, Species::Gator).id;
    let deer = first(&world, Species::Deer).pos;
    assert_eq!(first(&world, Species::Gator).state, State::Graze);
    let mut events = shoot_at(&mut world, deer);
    let mut held_at_shot = false;
    let mut woke = None;
    for t in 0..steps(10.0) {
        events.extend(step(&mut world, Input::NONE));
        let g = first(&world, Species::Gator);
        if t == 0 {
            held_at_shot = g.state == State::Graze && g.still > 0;
        }
        if g.state != State::Graze {
            // What it heard this step: a splash, and the hunter far off.
            let splash =
                world.noises.list.iter().any(|n| {
                    n.kind == NoiseKind::Splash && n.by_animal.is_some_and(|id| id != gator)
                });
            woke = Some((g.state, splash, t));
            break;
        }
    }
    assert!(held_at_shot, "the shot makes the gator hold still");
    let (state, splash, t) = woke.expect("the gator wakes");
    assert_eq!(state, State::Alert);
    assert!(splash, "a fleeing deer's splash woke it, at step {t}");
    assert!(t > 0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Alerted { animal } if *animal == gator))
    );
    assert!(yards(&world, first(&world, Species::Gator)) > 60.0);
    assert!(!events.iter().any(|e| matches!(e, Event::Splashed { .. })));
}

#[test]
fn with_no_deer_to_splash_the_shot_only_makes_the_gator_hold() {
    let mut world = world("pond");
    world
        .animals
        .retain(|animal| animal.species == Species::Gator);
    let east = world.hunter.pos() + vec2(yd(20.0), 0.0);
    shoot_at(&mut world, east);
    for _ in 0..steps(8.0) {
        step(&mut world, Input::NONE);
        let g = first(&world, Species::Gator);
        assert_eq!(g.state, State::Graze);
        assert!(g.head_down, "it stays under");
    }
}

#[test]
fn the_gator_lies_under_the_water_about_its_home() {
    let mut world = world("pond");
    world
        .animals
        .retain(|animal| animal.species == Species::Gator);
    let home = first(&world, Species::Gator).home;
    for _ in 0..steps(60.0) {
        step(&mut world, Input::NONE);
        let g = first(&world, Species::Gator);
        assert!(Ground::at(&world.map, g.pos).wet());
        assert!(g.pos.distance(home) <= yd(world.tuning.species.gator.wander) + 1.0);
    }
}

/// The `gator` scenario with the gator lying in the water `yards` east of the
/// hunter at the end of the boardwalk.
fn gator_at(yards: f32) -> World {
    let mut world = world("gator");
    let at = world.hunter.pos() + vec2(yd(yards), 0.0);
    let g = first_mut(&mut world, Species::Gator);
    g.pos = at;
    g.heading = std::f32::consts::PI;
    world
}

#[test]
fn the_gator_gapes_for_its_telegraph_before_it_lunges() {
    let mut world = gator_at(3.5);
    let telegraph = steps(world.tuning.species.gator.telegraph);
    let mut gaping = 0;
    let mut lunged = false;
    for _ in 0..steps(3.0) {
        step(&mut world, Input::NONE);
        match first(&world, Species::Gator).state {
            State::SquareUp => gaping += 1,
            State::Charge | State::DeathRoll => {
                lunged = true;
                break;
            }
            _ => {}
        }
    }
    assert!(lunged);
    assert!(gaping >= telegraph, "{gaping} steps of warning");
}

#[test]
fn a_bite_holds_the_hunter_in_the_death_roll_and_ends_in_a_second_bite() {
    let mut world = gator_at(3.5);
    let health = world.tuning.hunter.health;
    let gator = first(&world, Species::Gator).id;
    let mut events = Vec::new();
    let mut held = 0;
    for _ in 0..steps(4.0) {
        events.extend(step(&mut world, Input::NONE));
        if world.hunter.held_by == Some(gator) {
            held += 1;
            // Held, the hunter cannot walk away.
            let at = world.hunter.pos();
            events.extend(step(
                &mut world,
                Input {
                    left: true,
                    ..Input::NONE
                },
            ));
            if world.hunter.held_by.is_some() {
                held += 1;
                assert_eq!(world.hunter.pos(), at);
            }
        }
        if first(&world, Species::Gator).state == State::Recover && held > 0 {
            break;
        }
    }
    assert!(events.contains(&Event::Seized { animal: gator }));
    assert!(!events.contains(&Event::BrokeFree));
    assert!(held >= steps(world.tuning.species.gator.hold) - 1);
    assert_eq!(
        world.hunter.health,
        health - 2,
        "the bite and the second bite"
    );
    assert_eq!(world.hunter.held_by, None);
}

#[test]
fn a_roll_breaks_the_death_roll_before_the_second_bite() {
    let mut world = gator_at(3.5);
    let health = world.tuning.hunter.health;
    let mut events = Vec::new();
    for _ in 0..steps(3.0) {
        events.extend(step(&mut world, Input::NONE));
        if world.hunter.held_by.is_some() {
            break;
        }
    }
    assert!(world.hunter.held_by.is_some(), "the gator bit");
    hold(
        &mut world,
        Input {
            left: true,
            a: true,
            ..Input::NONE
        },
        2,
    );
    events.extend(step(
        &mut world,
        Input {
            left: true,
            ..Input::NONE
        },
    ));
    assert!(events.contains(&Event::BrokeFree));
    assert_eq!(world.hunter.held_by, None);
    assert!(world.hunter.rolling());
    let hold_steps = steps(world.tuning.species.gator.hold);
    events.extend(hold(&mut world, Input::NONE, hold_steps));
    assert_eq!(world.hunter.health, health - 1, "only the first bite");
    assert_eq!(first(&world, Species::Gator).state, State::Recover);
}

#[test]
fn the_gator_after_its_lunge_takes_more_on_its_flank_and_less_on_its_snout() {
    let mut world = gator_at(3.5);
    let row = world.tuning.species.gator.clone();
    let hunter = world.hunter.pos();
    let g = first_mut(&mut world, Species::Gator);
    g.state = State::Recover;
    g.heading = std::f32::consts::FRAC_PI_2;
    assert_eq!(animals::armor(g, &row, hunter), row.flank);
    g.heading = std::f32::consts::PI;
    assert_eq!(animals::armor(g, &row, hunter), row.armor_front);
    g.state = State::Alert;
    g.heading = std::f32::consts::FRAC_PI_2;
    assert_eq!(animals::armor(g, &row, hunter), 1.0);
}

#[test]
fn the_gator_comes_no_farther_up_the_bank_than_its_reach() {
    let mut world = world("gator");
    let row = world.tuning.species.gator.clone();
    // The hunter on the grass 2.5 cells north of the pond's shallows (cell
    // 45,21), and the gator at their edge, just inside its react ring.
    let shallows = world.map.cell_rect(Cell::new(45, 21));
    let bank = vec2(shallows.center().x, shallows.y - yd(9.5));
    world.hunter.place(bank);
    let at = vec2(bank.x, shallows.y + 1.0);
    assert_eq!(Ground::at(&world.map, at), Ground::Shallows);
    assert_eq!(Ground::at(&world.map, bank), Ground::Grass);
    first_mut(&mut world, Species::Gator).pos = at;
    let mut stalked = false;
    let mut nearest = f32::MAX;
    for _ in 0..steps(10.0) {
        step(&mut world, Input::NONE);
        let g = first(&world, Species::Gator);
        stalked |= g.state == State::Investigate;
        nearest = nearest.min(yards(&world, g));
    }
    assert!(stalked, "it came after the hunter");
    assert!(nearest < 9.0, "it came up the bank, to {nearest} yards");
    assert!(nearest > row.attack, "it never got within its attack ring");
}

#[test]
fn random_input_by_the_pond_never_breaks_a_rule() {
    for start in ["gator", "pond"] {
        let batch = Batch::<World> {
            seed: 11,
            runs: 8,
            frames: 1800,
            moves: false,
            start: BatchStart::Seed {
                tuning: backwater::Tuning {
                    start: start.to_string(),
                    ..backwater::Tuning::default()
                },
            },
        };
        let outcome = fuzz(&batch);
        if let Some(failure) = &outcome.failure {
            panic!("{start}, run {}: {}", failure.run, failure.failure);
        }
    }
}
