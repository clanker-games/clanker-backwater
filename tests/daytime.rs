//! The time of day (M6): the clock moves a hunt through the parts; each part
//! says who is out and how they act; night is dark under the lamp, the beam
//! and the boat's lantern, with eyes shining back; prep picks the part and the
//! launch, and the hunt starts there.

mod common;

use backwater::animals::{Species, State};
use backwater::daytime::{self, Part};
use backwater::hunt::{self, Bank, LAUNCHES, Phase};
use backwater::prep;
use backwater::weapons::Weapon;
use backwater::{Event, Tuning, World, steps, yd};
use common::*;
use engine::prelude::*;
use serde::Serialize;

const ENTER: Input = Input {
    start: true,
    ..Input::NONE
};

/// A hunt that starts in `part`.
fn hunt_in(part: Part) -> World {
    world_with("hunt", |tuning| tuning.daytime.start = part)
}

/// What `world` draws.
fn drawn(world: &World) -> DrawList {
    let mut list = DrawList::new();
    world.draw(&mut list);
    list
}

/// The kind of ground under a point.
fn ground(world: &World, at: Vec2) -> String {
    let cell = world.map.cell_at(at).expect("on the map");
    world.map.kind(cell).unwrap_or("").to_string()
}

#[test]
fn the_clock_moves_a_hunt_through_the_parts_and_says_each() {
    let mut world = world_with("hunt", |tuning| {
        tuning.daytime.start = Part::Dusk;
        tuning.daytime.part_time = 2.0;
        tuning.daytime.fade = 0.5;
    });
    assert_eq!(daytime::part(&world), Part::Dusk);
    let events = hold(&mut world, Input::NONE, steps(2.0));
    assert!(events.contains(&Event::TimeChanged { part: Part::Night }));
    assert_eq!(daytime::part(&world), Part::Night);
    let events = hold(&mut world, Input::NONE, steps(2.0));
    assert!(events.contains(&Event::TimeChanged { part: Part::Dawn }));
    let changes = events
        .iter()
        .filter(|event| matches!(event, Event::TimeChanged { .. }))
        .count();
    assert_eq!(changes, 1, "a part said once");
}

#[test]
fn the_light_turns_to_the_next_part_over_the_fade() {
    let mut world = world_with("hunt", |tuning| {
        tuning.daytime.start = Part::Dusk;
        tuning.daytime.part_time = 4.0;
        tuning.daytime.fade = 2.0;
    });
    let dusk = world.tuning.daytime.dusk.ambient;
    let night = world.tuning.daytime.night.ambient;
    assert_eq!(daytime::light(&world).ambient, dusk);
    hold(&mut world, Input::NONE, steps(3.0));
    let half = daytime::light(&world);
    assert!(
        half.ambient.r < dusk.r && half.ambient.r > night.r,
        "half way {:?}",
        half.ambient
    );
    assert!(half.lamp > 0.0 && half.lamp < world.tuning.daytime.night.lamp);
    hold(&mut world, Input::NONE, steps(1.0));
    assert_eq!(daytime::light(&world).ambient, night);
}

#[test]
fn night_is_the_lamp_the_beam_and_the_lantern_and_midday_has_no_lights() {
    let world = hunt_in(Part::Night);
    let list = drawn(&world);
    for tag in ["lamp", "beam", "lantern", "daytime"] {
        assert!(list.tagged(tag).count() > 0, "no `{tag}` at night");
    }
    let world = hunt_in(Part::Day);
    let list = drawn(&world);
    for tag in ["lamp", "beam", "lantern", "eyes"] {
        assert_eq!(list.tagged(tag).count(), 0, "`{tag}` at midday");
    }
}

#[test]
fn at_night_eyes_shine_back_from_an_animal_facing_the_hunter_and_not_from_one_turned_away() {
    let mut world = hunt_in(Part::Night);
    world.animals.clear();
    let at = world.hunter.pos() + vec2(yd(30.0), 0.0);
    let facing = add_held(&mut world, Species::Deer, at, false);
    animal_mut(&mut world, facing).heading = std::f32::consts::PI;
    let away = add_held(&mut world, Species::Hog, at + vec2(0.0, yd(8.0)), false);
    animal_mut(&mut world, away).heading = 0.0;
    let list = drawn(&world);
    let eyes: Vec<u32> = list
        .tagged("eyes")
        .filter_map(|command| command.tag.map(|tag| tag.id))
        .collect();
    assert!(eyes.contains(&facing), "no eyes from the deer facing");
    assert!(!eyes.contains(&away), "eyes from the hog turned away");
    // Too far for the lamp: none.
    animal_mut(&mut world, facing).pos = world.hunter.pos() + vec2(yd(60.0), 0.0);
    let list = drawn(&world);
    assert!(
        list.tagged("eyes")
            .all(|command| command.tag.is_some_and(|tag| tag.id != facing))
    );
}

#[test]
fn a_kill_at_night_earns_the_parts_rep() {
    let rep_of = |part: Part| {
        let mut world = hunt_in(part);
        let index = world
            .animals
            .iter()
            .position(|animal| animal.species == Species::Hog)
            .expect("a hog");
        let mut events = Vec::new();
        backwater::animals::harm(&mut world, index, 1000.0, Weapon::Knife, &mut events);
        events
            .iter()
            .find_map(|event| match event {
                Event::Killed { rep, .. } => Some(*rep),
                _ => None,
            })
            .expect("a kill")
    };
    let dawn = rep_of(Part::Dawn) as f32;
    let night = rep_of(Part::Night) as f32;
    let times = Tuning::default().daytime.night.rep;
    assert!((night - dawn * times).abs() <= 1.0, "{dawn} then {night}");
}

#[test]
fn each_part_holds_its_own_count_of_each() {
    for part in Part::ALL {
        let world = hunt_in(part);
        let out = world.tuning.daytime.of(part).out;
        for species in Species::ALL {
            let count = world
                .animals
                .iter()
                .filter(|animal| animal.species == species)
                .count() as u32;
            assert_eq!(count, out.of(species), "{species:?} at {part:?}");
        }
    }
}

#[test]
fn at_midday_the_deer_lie_up_in_the_brush_or_the_trees_and_stay_there() {
    let mut world = hunt_in(Part::Day);
    let deer: Vec<u32> = world
        .animals
        .iter()
        .filter(|animal| animal.species == Species::Deer)
        .map(|animal| animal.id)
        .collect();
    assert!(!deer.is_empty());
    let starts: Vec<Vec2> = deer
        .iter()
        .map(|id| world.animals.iter().find(|a| a.id == *id).unwrap().pos)
        .collect();
    for at in &starts {
        let lies = ground(&world, *at);
        assert!(
            lies == "brush" || lies == "woods",
            "a deer bedded out of the brush and the trees: {lies}"
        );
    }
    // A minute with the hunter at the launch: they have not wandered off.
    hold(&mut world, Input::NONE, steps(60.0));
    for (id, start) in deer.iter().zip(&starts) {
        let animal = world.animals.iter().find(|a| a.id == *id).unwrap();
        assert_eq!(animal.state, State::Graze, "something moved the deer");
        assert!(
            animal.pos.distance(*start) < yd(1.0),
            "a bedded deer wandered"
        );
    }
}

#[test]
fn at_midday_a_deer_runs_where_at_dawn_it_would_only_stare() {
    let first_reaction = |part: Part| {
        let mut world = world_with("deer", |tuning| tuning.daytime.start = part);
        hold_head(first_mut(&mut world, Species::Deer), false);
        for _ in 0..steps(6.0) {
            let deer = first(&world, Species::Deer).pos;
            let input = walk_to(&world, deer);
            let events = step(&mut world, input);
            let far = yards(&world, first(&world, Species::Deer));
            for event in events {
                match event {
                    Event::Alerted { .. } => return ("alert", far),
                    Event::Fled { .. } => return ("fled", far),
                    _ => {}
                }
            }
        }
        panic!("the deer did nothing at {part:?}");
    };
    let aware = Tuning::default().species.deer.aware;
    let (dawn, _) = first_reaction(Part::Dawn);
    assert_eq!(dawn, "alert");
    let (day, far) = first_reaction(Part::Day);
    assert_eq!(day, "fled");
    assert!(far > aware - 1.0, "fled at {far} yards, not at its ring");
}

#[test]
fn at_midday_the_gator_comes_out_onto_the_bank() {
    let mut world = hunt_in(Part::Day);
    let mut on_bank = false;
    for _ in 0..steps(120.0) {
        step(&mut world, Input::NONE);
        let gator = first(&world, Species::Gator);
        let kind = ground(&world, gator.pos);
        if kind != "water" && kind != "shallows" {
            on_bank = true;
            break;
        }
    }
    assert!(on_bank, "the gator never came out of the water");

    // At dawn it keeps to the water.
    let mut world = hunt_in(Part::Dawn);
    for _ in 0..steps(120.0) {
        step(&mut world, Input::NONE);
        let gator = first(&world, Species::Gator);
        if gator.state == State::Graze {
            let kind = ground(&world, gator.pos);
            assert!(
                kind == "water" || kind == "shallows",
                "out on {kind} at dawn"
            );
        }
    }
}

#[test]
fn at_night_the_hog_is_bolder_and_the_gator_quicker_to_notice() {
    let tuning = Tuning::default();
    let world = hunt_in(Part::Night);
    let hog = world.row(Species::Hog);
    assert!(hog.aggression > tuning.species.hog.aggression);
    let gator = world.row(Species::Gator);
    assert!(gator.aware > tuning.species.gator.aware);
    let world = hunt_in(Part::Dawn);
    assert_eq!(world.row(Species::Hog), tuning.species.hog);
}

#[test]
fn prep_picks_the_part_with_the_arrows_or_a_click_and_the_launch_up_and_down() {
    let mut world = world("prep");
    assert_eq!(world.prep.part, Part::Dawn);
    assert_eq!(world.prep.launch, 0);
    let press = |input: Input| input;
    let events = step(
        &mut world,
        press(Input {
            right: true,
            ..Input::NONE
        }),
    );
    assert_eq!(events, [Event::PickedTime { part: Part::Day }]);
    step(&mut world, Input::NONE);
    step(
        &mut world,
        Input {
            left: true,
            ..Input::NONE
        },
    );
    step(&mut world, Input::NONE);
    step(
        &mut world,
        Input {
            left: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.prep.part, Part::Night, "left from dawn is night");
    step(&mut world, Input::NONE);
    let at = prep::time_button(2).center();
    let events = step(
        &mut world,
        Input {
            mouse_left: true,
            pointer: Some((at.x as i32, at.y as i32)),
            ..Input::NONE
        },
    );
    assert_eq!(events, [Event::PickedTime { part: Part::Dusk }]);
    step(&mut world, Input::NONE);

    let events = step(
        &mut world,
        Input {
            down: true,
            ..Input::NONE
        },
    );
    assert_eq!(events, [Event::PickedLaunch { launch: 1 }]);
    step(&mut world, Input::NONE);
    step(
        &mut world,
        Input {
            up: true,
            ..Input::NONE
        },
    );
    step(&mut world, Input::NONE);
    step(
        &mut world,
        Input {
            up: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.prep.launch, 2, "up from the first is the last");
    step(&mut world, Input::NONE);
    let at = prep::launch_button(0).center();
    step(
        &mut world,
        Input {
            mouse_left: true,
            pointer: Some((at.x as i32, at.y as i32)),
            ..Input::NONE
        },
    );
    assert_eq!(world.prep.launch, 0);
}

#[test]
fn every_launch_is_on_the_map_and_its_hunt_starts_there_facing_away_from_the_water() {
    let world = world("prep");
    assert_eq!(prep::launches(&world), [0, 1, 2]);
    for (index, launch) in LAUNCHES.iter().enumerate() {
        let mut world = world_with("prep", |tuning| tuning.daytime.start = Part::Night);
        while world.prep.launch != index {
            step(
                &mut world,
                Input {
                    down: true,
                    ..Input::NONE
                },
            );
            step(&mut world, Input::NONE);
        }
        let wait = steps(world.tuning.hunt.screen_wait) + 1;
        hold(&mut world, Input::NONE, wait);
        let events = step(&mut world, ENTER);
        assert!(
            events.iter().any(|e| matches!(e, Event::Launched { .. })),
            "{}",
            launch.name
        );
        assert_eq!(world.phase, Phase::Hunt);
        assert_eq!(daytime::part(&world), Part::Night);
        assert_eq!(world.bank.daytime, Part::Night);
        assert_eq!(world.bank.launch, index);
        let at =
            hunt::launch_point(&world.map, backwater::regions::Region::Shallows, index).unwrap();
        assert_eq!(world.launch, at, "{}", launch.name);
        assert!(world.hunter.pos().distance(at) < 2.0, "{}", launch.name);
        // Ahead of the hunter is dry ground; behind, the creek and the boat.
        let ahead = at + Vec2::from_angle(launch.angle) * yd(4.0);
        let behind = at - Vec2::from_angle(launch.angle) * yd(4.0);
        assert_ne!(ground(&world, ahead), "water", "{}", launch.name);
        assert_eq!(ground(&world, behind), "water", "{}", launch.name);
        assert_eq!(
            ground(&world, hunt::boat_at(&world)),
            "water",
            "{}",
            launch.name
        );
        let list = drawn(&world);
        assert!(list.tagged("boat").count() > 0);
        // `b` there sells and saves, the picks kept for the next prep.
        let events = step(
            &mut world,
            Input {
                b: true,
                ..Input::NONE
            },
        );
        assert!(
            events.iter().any(|e| matches!(e, Event::Returned { .. })),
            "no return at {}",
            launch.name
        );
        let kept: Bank = world.save().expect("a save").read().expect("a bank");
        assert_eq!((kept.daytime, kept.launch), (Part::Night, index));
        step(&mut world, Input::NONE);
        let wait = steps(world.tuning.hunt.screen_wait) + 1;
        hold(&mut world, Input::NONE, wait);
        step(&mut world, ENTER);
        assert_eq!(world.phase, Phase::Prep);
        assert_eq!((world.prep.part, world.prep.launch), (Part::Night, index));
    }
}

#[test]
fn the_prep_screen_draws_the_chart_the_wind_the_parts_and_the_launches() {
    let world = world("prep");
    let list = drawn(&world);
    for tag in [
        "chart",
        "chart_launch",
        "wind_arrow",
        "wind",
        "time",
        "time_blurb",
        "launch",
        "card",
        "tag",
        "launch_prompt",
    ] {
        assert!(list.tagged(tag).count() > 0, "no `{tag}` at prep");
    }
    // Prep is never under the lights, whatever part is picked.
    let world = world_with("prep", |tuning| tuning.daytime.start = Part::Night);
    assert_eq!(drawn(&world).tagged("lamp").count(), 0);
}

/// The bank as M5 saved it, with no part or launch.
#[derive(Serialize)]
struct M5Bank {
    rep: u32,
    cash: u32,
    kills: Vec<(Species, u32)>,
    hunts: u32,
    deaths: u32,
    loadout: [Weapon; 2],
}

#[test]
fn a_save_from_before_the_time_of_day_loads_at_dawn_from_the_west_creek() {
    let old = M5Bank {
        rep: 50,
        cash: 12,
        kills: vec![],
        hunts: 2,
        deaths: 0,
        loadout: [Weapon::Rifle, Weapon::Knife],
    };
    let world = World::load(4, Tuning::default(), &Save::of(&old)).expect("it loads");
    assert_eq!(world.phase, Phase::Prep);
    assert_eq!((world.prep.part, world.prep.launch), (Part::Dawn, 0));
    assert_eq!(world.bank.rep, 50);
}

/// A slot on the engine's title screen (its A147) says the hunts and the cash,
/// short enough for its row.
#[test]
fn three_save_slots_and_a_slots_line_of_hunts_and_cash() {
    assert_eq!(World::SLOTS, 3);
    let old = M5Bank {
        rep: 50,
        cash: 1234,
        kills: vec![],
        hunts: 12,
        deaths: 0,
        loadout: [Weapon::Rifle, Weapon::Knife],
    };
    let world = World::load(4, Tuning::default(), &Save::of(&old)).expect("it loads");
    let line = world.summary().expect("a line");
    assert_eq!(line, "Hunts 12, $1234");
    assert!(line.len() <= 19, "{line} is too long for a slot's row");
}

#[test]
fn hunts_in_every_part_keep_the_invariants() {
    for part in Part::ALL {
        let mut world = world_with("hunt", |tuning| {
            tuning.daytime.start = part;
            tuning.daytime.part_time = 20.0;
            tuning.clearing.refill = true;
        });
        // The hunter wanders the clearing; `step` checks every step.
        let goals = [vec2(200.0, 0.0), vec2(0.0, 160.0), vec2(-120.0, -40.0)];
        for goal in goals {
            let at = world.hunter.pos() + goal;
            for _ in 0..steps(10.0) {
                let input = walk_to(&world, at);
                step(&mut world, input);
            }
        }
        drawn(&world);
    }
}
