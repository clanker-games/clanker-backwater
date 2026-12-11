//! M4's wind: rolled for a hunt and held, with at most two shifts, each
//! announced; shown at prep and kept by the hunt launched from it; carried
//! across the screen by the drift; read exactly by the grass toss.

mod common;

use backwater::wind::{Wind, bearing};
use backwater::{Event, Tuning, World, steps, yd};
use common::*;
use engine::prelude::*;

const TOSS: Input = Input {
    digit_3: true,
    ..Input::NONE
};

#[test]
fn a_rolled_wind_holds_with_at_most_two_shifts_and_is_now_and_then_a_calm() {
    let tuning = Tuning::default().wind;
    assert!(tuning.random, "the game rolls its wind");
    let mut calms = 0;
    let mut by_shifts = [0u32; 3];
    let mut quarters = [0u32; 4];
    for seed in 0..400u64 {
        let wind = Wind::roll(seed, &tuning);
        assert!((0.0..=1.0).contains(&wind.strength));
        assert!((0.0..360.0).contains(&wind.from));
        assert!(wind.shifts.len() <= tuning.shifts as usize);
        by_shifts[wind.shifts.len()] += 1;
        quarters[(wind.from / 90.0) as usize] += 1;
        if wind.calm(&tuning) {
            calms += 1;
        }
        let mut last = 0;
        for shift in &wind.shifts {
            assert!(shift.at >= last, "the shifts in order");
            assert!(shift.at >= steps(tuning.shift_between[0]));
            assert!(shift.at <= steps(tuning.shift_between[1]));
            last = shift.at;
        }
        // The same seed, the same wind.
        assert_eq!(wind, Wind::roll(seed, &tuning));
    }
    assert!((30..=100).contains(&calms), "{calms} calms in 400");
    assert!(by_shifts.iter().all(|n| *n > 60), "{by_shifts:?}");
    assert!(quarters.iter().all(|n| *n > 60), "{quarters:?}");
}

#[test]
fn a_shift_comes_when_rolled_is_announced_and_the_drift_surges() {
    let mut world = world_with("empty", |tuning| {
        tuning.wind.random = true;
        tuning.wind.calm = 0.0;
        tuning.wind.shift_between = [2.0, 4.0];
    });
    // A seed whose wind shifts twice.
    let seed = (0..200u64)
        .find(|seed| Wind::roll(*seed, &world.tuning.wind).shifts.len() == 2)
        .expect("a wind with two shifts");
    world = World::begin(seed, world.tuning.clone(), world.bank.clone(), "empty");
    let shifts = world.wind.shifts.clone();
    let mut announced = Vec::new();
    for _ in 0..steps(5.0) {
        let events = step(&mut world, Input::NONE);
        for event in events {
            if let Event::WindShifted { from, strength } = event {
                announced.push((world.tick, from, strength));
                assert!(world.wind.surge > 0, "the drift surges at a shift");
            }
        }
    }
    assert_eq!(announced.len(), 2, "{announced:?}");
    for (i, shift) in shifts.iter().enumerate() {
        assert_eq!(announced[i], (shift.at, shift.from, shift.strength));
    }
    assert_eq!(world.wind.from, shifts[1].from);
    assert_eq!(world.wind.shifted, 2);
    assert!(world.wind.shifts.is_empty());
}

/// How far the drift moved, across its wrap.
fn drift_moved(world: &World, from: Vec2) -> Vec2 {
    let wrap = yd(world.tuning.wind.drift_cell) * 64.0;
    let unwrap = |v: f32| (v + wrap * 0.5).rem_euclid(wrap) - wrap * 0.5;
    let d = world.wind.drift - from;
    vec2(unwrap(d.x), unwrap(d.y))
}

#[test]
fn the_drift_moves_downwind_at_the_wind_s_speed_and_faster_in_a_surge() {
    let mut world = world("empty");
    let from = world.wind.drift;
    hold(&mut world, Input::NONE, 60);
    let moved = drift_moved(&world, from);
    // From the east at full strength: west, `drift` yards a second.
    let want = yd(world.tuning.wind.drift);
    assert!((moved.x + want).abs() < 1.0, "{moved:?}");
    assert!(moved.y.abs() < 0.01, "{moved:?}");

    world.wind.surge = 120;
    let from = world.wind.drift;
    hold(&mut world, Input::NONE, 60);
    let moved = drift_moved(&world, from);
    let surged = want * world.tuning.wind.surge_speed;
    assert!((moved.x + surged).abs() < 1.0, "{moved:?}");

    // The drift is drawn, and more of it in a surge.
    let count = |world: &World| {
        let mut list = DrawList::new();
        world.draw(&mut list);
        list.tagged("drift").count()
    };
    let surging = count(&world);
    world.wind.surge = 0;
    let calm = count(&world);
    assert!(calm > 5, "{calm} motes");
    assert!(surging > calm, "{surging} in a surge, {calm} out of it");
}

#[test]
fn prep_shows_the_wind_and_the_hunt_launched_from_it_has_it() {
    let mut world = world_with("prep", |tuning| tuning.wind.random = true);
    let wind = world.wind.clone();
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("wind").count() > 0, "prep shows the wind");
    let words = wind.words(&world.tuning.wind);
    assert!(
        words.starts_with("FROM THE ") || words == "DEAD CALM",
        "{words}"
    );

    let wait = steps(world.tuning.hunt.screen_wait) + 1;
    hold(&mut world, Input::NONE, wait);
    let events = step(
        &mut world,
        Input {
            start: true,
            ..Input::NONE
        },
    );
    assert!(events.iter().any(|e| matches!(e, Event::Launched { .. })));
    assert_eq!(world.wind, wind, "the hunt has prep's wind");
}

#[test]
fn the_words_for_a_wind_name_where_it_comes_from_and_how_hard() {
    let tuning = Tuning::default().wind;
    let wind = |from: f32, strength: f32| Wind {
        from,
        strength,
        shifts: Vec::new(),
        shifted: 0,
        surge: 0,
        drift: Vec2::ZERO,
    };
    assert_eq!(wind(90.0, 1.0).words(&tuning), "FROM THE E, STRONG");
    assert_eq!(wind(225.0, 0.3).words(&tuning), "FROM THE SW, LIGHT");
    assert_eq!(wind(350.0, 0.6).words(&tuning), "FROM THE N, STEADY");
    assert_eq!(wind(10.0, 0.0).words(&tuning), "DEAD CALM");
    // From the east, it blows west.
    assert!((wind(90.0, 1.0).blow() - vec2(-1.0, 0.0)).length() < 1e-5);
    assert!((bearing(180.0) - vec2(0.0, 1.0)).length() < 1e-5);
}

#[test]
fn the_grass_toss_flies_downwind_with_the_wind_and_makes_no_noise() {
    let mut world = world("empty");
    let at = world.hunter.pos();
    let events = step(&mut world, TOSS);
    assert!(events.contains(&Event::Tossed));
    assert!(world.noises.list.is_empty(), "a toss is silent");
    assert!(world.noises.rings.is_empty(), "a toss is silent");
    hold(&mut world, Input::NONE, 40);
    let burst = world.bursts.last().expect("the grass");
    let grass = burst.particles(world.tick);
    assert!(grass.len() > 5);
    for blade in &grass {
        let off = blade.pos - at;
        // West, along the wind, and close to its line.
        assert!(off.x < -yd(2.0), "{off:?}");
        assert!(off.y.abs() < off.x.abs() * 0.4, "{off:?}");
    }

    // A wind from the north blows it south.
    world.wind.from = 0.0;
    step(&mut world, Input::NONE);
    let at = world.hunter.pos();
    step(&mut world, TOSS);
    hold(&mut world, Input::NONE, 40);
    let grass = world
        .bursts
        .last()
        .expect("the grass")
        .particles(world.tick);
    for blade in &grass {
        let off = blade.pos - at;
        assert!(off.y > yd(2.0), "{off:?}");
    }
}

#[test]
fn in_a_calm_the_tossed_grass_falls_round_the_hunter() {
    let mut world = world_with("empty", |tuning| tuning.wind.strength = 0.0);
    let at = world.hunter.pos();
    step(&mut world, TOSS);
    hold(&mut world, Input::NONE, 40);
    let grass = world
        .bursts
        .last()
        .expect("the grass")
        .particles(world.tick);
    assert!(grass.len() > 5);
    let mut sides = [false; 4];
    for blade in &grass {
        let off = blade.pos - at;
        assert!(off.length() < yd(2.0), "{off:?}");
        sides[usize::from(off.x > 0.0) + 2 * usize::from(off.y > 0.0)] = true;
    }
    assert!(sides.iter().filter(|side| **side).count() >= 3, "{sides:?}");
}

/// Random input with the wind shifting early and often, calms among them, so
/// shifts, the surge, the toss and mudding up are all in reach.
#[test]
fn random_input_in_a_shifting_wind_never_breaks_a_rule() {
    let mut tuning = Tuning {
        start: "clearing".to_string(),
        ..Tuning::default()
    };
    tuning.wind.shift_between = [2.0, 20.0];
    tuning.wind.calm = 0.4;
    let batch = Batch::<World> {
        seed: 23,
        runs: 10,
        frames: 1800,
        moves: false,
        start: BatchStart::Seed { tuning },
    };
    let outcome = fuzz(&batch);
    if let Some(failure) = &outcome.failure {
        panic!("run {}: {}", failure.run, failure.failure);
    }
}
