//! M7, the deep swamp: the regions and who is enraged in them, the
//! cottonmouth and the turtle, the revolver and the spear, and the trap, the
//! bait and the call.

mod common;

use backwater::animals::{Species, State};
use backwater::daytime::Part;
use backwater::hunt::{Bank, Phase};
use backwater::noise::NoiseKind;
use backwater::prep;
use backwater::regions::Region;
use backwater::spear::Spear;
use backwater::weapons::{self, Weapon};
use backwater::{Event, Tuning, World, steps, yd};
use common::*;
use engine::prelude::*;

const ENTER: Input = Input {
    start: true,
    ..Input::NONE
};

const B: Input = Input {
    b: true,
    ..Input::NONE
};

fn click(at: Vec2) -> Input {
    Input {
        mouse_left: true,
        pointer: Some((at.x as i32, at.y as i32)),
        ..Input::NONE
    }
}

fn digit(n: usize) -> Input {
    let mut input = Input::NONE;
    match n {
        4 => input.digit_4 = true,
        5 => input.digit_5 = true,
        6 => input.digit_6 = true,
        _ => panic!("no digit {n} here"),
    }
    input
}

/// A tuning for the tests: the wind steady from the east, nothing walking in.
fn tuning() -> Tuning {
    let mut tuning = Tuning::default();
    tuning.clearing.refill = false;
    tuning.wind.random = false;
    tuning.wind.from = 90.0;
    tuning.wind.strength = 1.0;
    tuning
}

/// A hunt in a region at a part, from a launch, with this much reputation.
fn hunt_in(region: Region, part: Part, launch: usize, rep: u32) -> World {
    let tuning = tuning();
    let mut bank = Bank::new(&tuning.hunt);
    bank.rep = rep;
    bank.region = region;
    bank.daytime = part;
    bank.launch = launch;
    World::begin(3, tuning, bank, "hunt")
}

// ---- The regions ----

#[test]
fn a_new_game_has_only_the_shallows_and_a_locked_region_cannot_be_picked() {
    let mut world = World::new(1, Tuning::default());
    assert_eq!(world.phase, Phase::Prep);
    assert_eq!(world.region, Region::Shallows);
    for region in [Region::Bayou, Region::Blackwater] {
        let events = step(
            &mut world,
            click(prep::region_button(region.index()).center()),
        );
        assert!(events.is_empty(), "{events:?}");
        step(&mut world, Input::NONE);
        assert_eq!(world.prep.region, Region::Shallows);
    }
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("region").count() >= 3 * 3);
}

#[test]
fn reputation_opens_the_bayou_at_prep_and_the_hunt_goes_there_and_is_saved() {
    let tuning = tuning();
    let mut bank = Bank::new(&tuning.hunt);
    bank.rep = 500;
    let mut world = World::begin(5, tuning, bank, "prep");
    let events = step(&mut world, click(prep::region_button(1).center()));
    assert_eq!(
        events,
        [Event::PickedRegion {
            region: Region::Bayou
        }]
    );
    assert_eq!(world.region, Region::Bayou);
    assert_eq!(prep::launches(&world), [0, 1, 2]);
    // Blackwater still wants 2,000.
    step(&mut world, Input::NONE);
    step(&mut world, click(prep::region_button(2).center()));
    assert_eq!(world.prep.region, Region::Bayou);
    // The second launch, and away.
    step(&mut world, Input::NONE);
    step(&mut world, click(prep::launch_button(1).center()));
    for _ in 0..steps(1.0) {
        step(&mut world, Input::NONE);
    }
    let events = step(&mut world, ENTER);
    assert!(events.iter().any(|e| matches!(e, Event::Launched { .. })));
    assert_eq!(world.phase, Phase::Hunt);
    assert_eq!(world.region, Region::Bayou);
    assert_eq!((world.bank.region, world.bank.launch), (Region::Bayou, 1));
    let at = backwater::hunt::launch_point(&world.map, Region::Bayou, 1).unwrap();
    assert!(world.hunter.pos().distance(at) < 2.0);
    assert!(world.animals.iter().any(|a| a.species == Species::Turtle));
}

#[test]
fn a_region_the_reputation_has_not_opened_falls_back_to_the_shallows() {
    let world = hunt_in(Region::Blackwater, Part::Dawn, 1, 100);
    assert_eq!(world.region, Region::Shallows);
}

#[test]
fn every_launch_of_every_region_is_on_its_map_and_its_hunt_starts_there() {
    for region in Region::ALL {
        for (index, launch) in region.launches().iter().enumerate() {
            let world = hunt_in(region, Part::Dawn, index, 5000);
            assert_eq!(world.region, region);
            assert_eq!(
                world.launch_index,
                index,
                "{} {}",
                region.name(),
                launch.name
            );
            assert!(
                world.hunter.pos().distance(world.launch) < 2.0,
                "{} {}",
                region.name(),
                launch.name
            );
            let ground = backwater::terrain::Ground::at(&world.map, world.hunter.pos());
            assert!(
                !ground.wet(),
                "{} {} starts in the water",
                region.name(),
                launch.name
            );
        }
    }
}

#[test]
fn each_region_holds_its_own_count_of_each_in_each_part() {
    for region in [Region::Bayou, Region::Blackwater] {
        for part in Part::ALL {
            let world = hunt_in(region, part, 0, 5000);
            let out = backwater::daytime::out(&world);
            assert_eq!(
                out,
                world
                    .tuning
                    .regions
                    .of(region)
                    .out
                    .as_ref()
                    .unwrap()
                    .of(part)
            );
            for species in backwater::animals::Species::ALL {
                let count = world
                    .animals
                    .iter()
                    .filter(|a| a.species == species)
                    .count() as u32;
                assert!(
                    count <= out.of(species) && (out.of(species) == 0 || count > 0),
                    "{} at {}: {count} {species:?} of {}",
                    region.name(),
                    part.name(),
                    out.of(species)
                );
            }
        }
    }
}

#[test]
fn in_blackwater_everything_is_enraged_with_the_designs_numbers() {
    let world = hunt_in(Region::Blackwater, Part::Dawn, 0, 2000);
    assert!(!world.animals.is_empty());
    assert!(world.animals.iter().all(|a| a.enraged));
    let hog = first(&world, Species::Hog);
    let plain = world.row(Species::Hog);
    let angry = world.row_of(hog);
    assert!((angry.react - plain.react * 1.5).abs() < 1e-4);
    assert!((angry.aggression - (plain.aggression + 0.2)).abs() < 1e-4);
    assert!((angry.recover - plain.recover * 0.7).abs() < 1e-4);
    assert!((angry.hp - plain.hp * 1.3).abs() < 1e-4);
    assert_eq!(angry.rep, (plain.rep as f32 * 1.5).round() as u32);
    assert!(
        (hog.hp - plain.hp * 1.3).abs() < 1e-3,
        "it starts with its hp"
    );
    for animal in &world.animals {
        let row = world.row_of(animal);
        assert!(row.telegraph >= 0.25f32.min(world.row(animal.species).telegraph));
    }
    // Drawn scarred.
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("scar").count() > 0);
}

#[test]
fn in_the_bayou_only_hogs_deep_in_are_enraged() {
    let mut deep = 0;
    let mut near = 0;
    for seed in 0..6 {
        let tuning = tuning();
        let mut bank = Bank::new(&tuning.hunt);
        bank.rep = 600;
        bank.region = Region::Bayou;
        let world = World::begin(seed, tuning, bank, "hunt");
        let reach = yd(world.tuning.regions.bayou.deep);
        for animal in &world.animals {
            let far = animal.pos.distance(world.launch) >= reach;
            let want = animal.species == Species::Hog && far;
            assert_eq!(animal.enraged, want, "{:?}", animal.species);
            if animal.species == Species::Hog {
                if far {
                    deep += 1;
                } else {
                    near += 1;
                }
            }
        }
    }
    assert!(deep > 0, "no hog was deep in");
    let _ = near;
}

#[test]
fn an_enraged_kill_earns_half_again() {
    let mut calm = world_with("empty", |t| t.hunt.loadout = [Weapon::Rifle, Weapon::Knife]);
    let mut angry = world_with("empty", |t| t.hunt.loadout = [Weapon::Rifle, Weapon::Knife]);
    let mut reps = Vec::new();
    for (world, enraged) in [(&mut calm, false), (&mut angry, true)] {
        let at = world.hunter.pos() + vec2(yd(20.0), 0.0);
        let id = add_held(world, Species::Rabbit, at, true);
        let rabbit = animal_mut(world, id);
        rabbit.enraged = enraged;
        rabbit.hp = 0.5;
        let input = Input {
            mouse_left: true,
            ..face(world, at)
        };
        let events = step(world, input);
        let rep = events
            .iter()
            .find_map(|e| match e {
                Event::Killed { rep, .. } => Some(*rep),
                _ => None,
            })
            .expect("a kill");
        reps.push(rep);
    }
    // Half again on the rabbit's reputation, which is then multiplied and
    // rounded as any kill's.
    let r = reps[1] as f32 / reps[0] as f32;
    assert!((1.4..=1.75).contains(&r), "{reps:?}");
}

/// The bank as M6 saved it, with no region.
#[derive(serde::Serialize)]
struct M6Bank {
    rep: u32,
    cash: u32,
    kills: Vec<(Species, u32)>,
    hunts: u32,
    deaths: u32,
    loadout: [Weapon; 2],
    daytime: Part,
    launch: usize,
}

#[test]
fn a_save_from_before_the_regions_loads_in_the_shallows() {
    let old = M6Bank {
        rep: 40,
        cash: 0,
        kills: vec![],
        hunts: 1,
        deaths: 0,
        loadout: [Weapon::Rifle, Weapon::Knife],
        daytime: Part::Day,
        launch: 1,
    };
    let world = World::load(1, Tuning::default(), &Save::of(&old)).expect("it loads");
    assert_eq!(world.region, Region::Shallows);
    assert_eq!(world.bank.region, Region::Shallows);
    assert_eq!((world.bank.rep, world.prep.launch), (40, 1));
}

// ---- The cottonmouth and the turtle ----

/// The `gator` scenario with its gator swapped for another ambusher lying in
/// the water `yards` east of the hunter at the end of the boardwalk.
fn ambusher_at(species: Species, yards: f32, change: impl FnOnce(&mut Tuning)) -> (World, u32) {
    let mut world = world_with("gator", change);
    world.animals.retain(|a| a.species != Species::Gator);
    let at = world.hunter.pos() + vec2(yd(yards), 0.0);
    let index = backwater::scenarios::add(&mut world, species, at);
    let animal = &mut world.animals[index];
    animal.heading = std::f32::consts::PI;
    let id = animal.id;
    (world, id)
}

#[test]
fn the_cottonmouth_gapes_then_strikes_and_its_venom_hurts_again_later() {
    let (mut world, id) = ambusher_at(Species::Cottonmouth, 3.0, |_| {});
    let telegraph = steps(world.row(Species::Cottonmouth).telegraph);
    let health = world.tuning.hunter.health;
    let mut gaped = 0;
    let mut events = Vec::new();
    for _ in 0..steps(3.0) {
        let now = step(&mut world, Input::NONE);
        if world.animal(id).unwrap().state == State::SquareUp {
            gaped += 1;
        }
        let bit = now.iter().any(|e| matches!(e, Event::Envenomed { .. }));
        events.extend(now);
        if bit {
            break;
        }
    }
    assert!(gaped >= telegraph, "{gaped} steps of warning");
    assert!(events.contains(&Event::Envenomed {
        animal: id,
        doses: world.tuning.species.cottonmouth.venom
    }));
    assert_eq!(world.hunter.health, health - 1, "the bite");
    assert_eq!(world.hunter.held_by, None, "a snake does not hold on");
    // Rolled away, the venom still works.
    let roll = Input {
        a: true,
        left: true,
        ..Input::NONE
    };
    step(&mut world, roll);
    let later = steps(world.tuning.species.cottonmouth.venom_every + 0.5);
    let events = hold(
        &mut world,
        Input {
            left: true,
            ..Input::NONE
        },
        later,
    );
    assert!(events.contains(&Event::VenomHurt));
    assert_eq!(world.hunter.health, health - 2);
    assert_eq!(world.hunter.venom, 0);
    // Written in the journal: the bite's slow harm is granddaddy's, the
    // strike's ring is seen.
    let journal = &world.bank.journal;
    assert!(
        journal
            .entry(Species::Cottonmouth, backwater::journal::Note::Gapes)
            .is_some()
    );
}

#[test]
fn the_cottonmouth_is_cold_at_dawn_and_at_night_and_quick_at_midday() {
    let tuning = Tuning::default();
    let row = |part: Part| backwater::daytime::row(&tuning, part, Species::Cottonmouth);
    let base = &tuning.species.cottonmouth;
    for part in [Part::Dawn, Part::Night] {
        assert!((row(part).telegraph - (base.telegraph + 0.2)).abs() < 1e-4);
        assert!((row(part).charge - base.charge * 0.7).abs() < 1e-4);
    }
    assert!((row(Part::Day).telegraph - base.telegraph).abs() < 1e-4);
    assert!((row(Part::Day).charge - base.charge).abs() < 1e-4);
}

#[test]
fn the_turtle_snaps_and_holds_on_without_a_roll_and_bites_again() {
    let (mut world, id) = ambusher_at(Species::Turtle, 3.0, |_| {});
    let health = world.tuning.hunter.health;
    let mut held = 0;
    let mut heading = None;
    let mut events = Vec::new();
    for _ in 0..steps(5.0) {
        events.extend(step(&mut world, Input::NONE));
        if world.hunter.held_by == Some(id) {
            held += 1;
            let now = world.animal(id).unwrap().heading;
            assert_eq!(*heading.get_or_insert(now), now, "it does not spin");
        }
        if held > 0 && world.hunter.held_by.is_none() {
            break;
        }
    }
    assert!(events.contains(&Event::Seized { animal: id }));
    assert!(held >= steps(world.tuning.species.turtle.hold) - 1);
    assert_eq!(
        world.hunter.health,
        health - 2,
        "the snap and the second bite"
    );
}

#[test]
fn a_roll_breaks_the_turtles_hold_and_the_journal_writes_it_on_its_page() {
    let (mut world, id) = ambusher_at(Species::Turtle, 3.0, |_| {});
    for _ in 0..steps(3.0) {
        step(&mut world, Input::NONE);
        if world.hunter.held_by == Some(id) {
            break;
        }
    }
    assert_eq!(world.hunter.held_by, Some(id));
    step(
        &mut world,
        Input {
            a: true,
            ..Input::NONE
        },
    );
    let events = step(&mut world, Input::NONE);
    assert!(events.contains(&Event::BrokeFree), "{events:?}");
    assert!(
        world
            .bank
            .journal
            .entry(Species::Turtle, backwater::journal::Note::BreaksFree)
            .is_some()
    );
    assert!(
        world
            .bank
            .journal
            .entry(Species::Gator, backwater::journal::Note::BreaksFree)
            .is_none()
    );
}

#[test]
fn the_new_tags_are_for_sale_at_their_prices() {
    let tuning = Tuning::default();
    assert_eq!(tuning.species.turtle.tag, 50);
    assert_eq!(tuning.species.cottonmouth.tag, 60);
    assert_eq!(tuning.species.turtle.tag_rep, 0);
}

// ---- The revolver and the spear ----

#[test]
fn the_bar_hands_over_the_revolver_at_800_and_the_spear_at_1500() {
    let t = &Tuning::default().weapons;
    assert_eq!(
        weapons::owned(0, t),
        [Weapon::Rifle, Weapon::Shotgun, Weapon::Knife]
    );
    assert_eq!(
        weapons::owned(800, t),
        [
            Weapon::Rifle,
            Weapon::Shotgun,
            Weapon::Revolver,
            Weapon::Knife
        ]
    );
    assert_eq!(weapons::owned(1500, t), Weapon::ALL);
    assert_eq!(t.multiplier(Weapon::Revolver), 3.0);
    assert_eq!(t.multiplier(Weapon::Spear), 4.0);
    // At prep, five cards and the spear picked by its digit.
    let tuning = tuning();
    let mut bank = Bank::new(&tuning.hunt);
    bank.rep = 1500;
    let mut world = World::begin(5, tuning, bank, "prep");
    assert_eq!(prep::owned(&world).len(), 5);
    let events = step(
        &mut world,
        Input {
            digit_4: true,
            ..Input::NONE
        },
    );
    assert!(events.contains(&Event::Picked {
        weapon: Weapon::Spear
    }));
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("card").count() >= 5);
}

fn with(loadout: [Weapon; 2]) -> World {
    world_with("empty", |t| t.hunt.loadout = loadout)
}

#[test]
fn the_revolver_fires_six_then_loads_a_round_at_a_time_on_the_move() {
    let mut world = with([Weapon::Revolver, Weapon::Knife]);
    let rounds = world.tuning.revolver.rounds;
    let gap = steps(world.tuning.revolver.fire_gap);
    let mut shots = 0;
    for _ in 0..rounds {
        let events = step(
            &mut world,
            Input {
                mouse_left: true,
                ..Input::NONE
            },
        );
        shots += events
            .iter()
            .filter(|e| matches!(e, Event::Shot { .. }))
            .count() as u32;
        hold(&mut world, Input::NONE, gap + 1);
    }
    assert_eq!(shots, rounds);
    assert_eq!(world.arms.rounds, 0);
    // An empty pull loads, and it goes on through a walk and a roll.
    step(
        &mut world,
        Input {
            mouse_left: true,
            ..Input::NONE
        },
    );
    assert!(world.arms.loading.is_some());
    step(
        &mut world,
        Input {
            a: true,
            ..Input::NONE
        },
    );
    let two = steps(world.tuning.revolver.load_time * 2.0) + 2;
    hold(
        &mut world,
        Input {
            right: true,
            ..Input::NONE
        },
        two,
    );
    assert!(world.arms.rounds >= 2, "{} rounds", world.arms.rounds);
}

#[test]
fn a_revolver_bullet_reaches_30_yards_and_no_farther() {
    for (yards, hit) in [(25.0, true), (36.0, false)] {
        let mut world = with([Weapon::Revolver, Weapon::Knife]);
        let at = world.hunter.pos() + vec2(yd(yards), 0.0);
        let id = add_held(&mut world, Species::Hog, at, true);
        let events = {
            let input = Input {
                mouse_left: true,
                ..face(&world, at)
            };
            step(&mut world, input)
        };
        let struck = events
            .iter()
            .any(|e| matches!(e, Event::Hit { animal, .. } if *animal == id));
        assert_eq!(struck, hit, "at {yards} yards");
    }
}

#[test]
fn the_spear_sticks_in_what_it_hits_and_comes_back_on_b() {
    let mut world = with([Weapon::Spear, Weapon::Knife]);
    let at = world.hunter.pos() + vec2(yd(10.0), 0.0);
    let id = add_held(&mut world, Species::Hog, at, true);
    animal_mut(&mut world, id).hp = 50.0;
    let events = {
        let input = Input {
            mouse_left: true,
            ..face(&world, at)
        };
        step(&mut world, input)
    };
    assert!(events.contains(&Event::Threw));
    let mut all = Vec::new();
    for _ in 0..steps(1.0) {
        let input = face(&world, at);
        all.extend(step(&mut world, input));
        if world.arms.spear != Spear::InHand && !matches!(world.arms.spear, Spear::Flying { .. }) {
            break;
        }
    }
    assert_eq!(world.arms.spear, Spear::In(id));
    assert!(all.contains(&Event::Speared { animal: id }));
    // A second pull with no spear in hand does nothing.
    let events = {
        let input = Input {
            mouse_left: true,
            ..face(&world, at)
        };
        step(&mut world, input)
    };
    assert!(!events.contains(&Event::Threw));
    // Up to the hog, and `b` pulls it out.
    animal_mut(&mut world, id).state = State::Graze;
    let hog = world.animal(id).unwrap().pos;
    put_hunter(&mut world, hog - vec2(yd(2.5), 0.0));
    let events = step(&mut world, B);
    assert!(events.contains(&Event::PulledSpear { animal: Some(id) }));
    assert_eq!(world.arms.spear, Spear::InHand);
}

#[test]
fn a_missed_spear_lies_where_it_fell_until_it_is_picked_up() {
    let mut world = with([Weapon::Spear, Weapon::Knife]);
    let way = world.hunter.pos() + vec2(0.0, -yd(10.0));
    {
        let input = Input {
            mouse_left: true,
            ..face(&world, way)
        };
        step(&mut world, input)
    };
    let mut fell = None;
    for _ in 0..steps(2.0) {
        for event in step(&mut world, Input::NONE) {
            if let Event::SpearFell { x, y } = event {
                fell = Some(vec2(x, y));
            }
        }
    }
    let fell = fell.expect("it fell");
    assert_eq!(world.arms.spear, Spear::Ground(fell));
    assert!(fell.distance(world.hunter.pos()) <= yd(world.tuning.spear.range) + 8.0);
    put_hunter(&mut world, fell);
    let events = step(&mut world, B);
    assert!(events.contains(&Event::PulledSpear { animal: None }));
    assert_eq!(world.arms.spear, Spear::InHand);
}

#[test]
fn a_spear_kill_earns_times_four_and_taking_the_body_brings_the_spear_back() {
    let mut world = with([Weapon::Spear, Weapon::Knife]);
    let at = world.hunter.pos() + vec2(yd(8.0), 0.0);
    let id = add_held(&mut world, Species::Rabbit, at, true);
    let row = world.row(Species::Rabbit);
    {
        let input = Input {
            mouse_left: true,
            ..face(&world, at)
        };
        step(&mut world, input)
    };
    let mut rep = None;
    for _ in 0..steps(1.0) {
        for event in step(&mut world, Input::NONE) {
            if let Event::Killed { rep: r, weapon, .. } = event {
                assert_eq!(weapon, Weapon::Spear);
                rep = Some(r);
            }
        }
    }
    let rep = rep.expect("the rabbit died");
    let clean = world.tuning.weapons.clean_bonus;
    assert_eq!(rep, (row.rep as f32 * 4.0 * clean).round() as u32);
    assert_eq!(world.arms.spear, Spear::In(id));
    let body = world.animal(id).unwrap().pos;
    put_hunter(&mut world, body - vec2(yd(2.0), 0.0));
    let events = step(&mut world, B);
    assert!(
        events.iter().any(|e| matches!(e, Event::Took { .. })),
        "{events:?}"
    );
    assert_eq!(world.arms.spear, Spear::InHand);
}

#[test]
fn an_animal_that_leaves_with_the_spear_takes_it() {
    let mut world = with([Weapon::Spear, Weapon::Knife]);
    let at = world.hunter.pos() + vec2(yd(6.0), 0.0);
    let id = add_held(&mut world, Species::Hog, at, true);
    world.arms.spear = Spear::In(id);
    world.animals.retain(|a| a.id != id);
    let events = step(&mut world, Input::NONE);
    assert!(events.contains(&Event::SpearLost));
    assert_eq!(world.arms.spear, Spear::Lost);
}

// ---- The trap, the bait and the call ----

#[test]
fn a_trap_set_in_the_hogs_path_holds_its_charge_and_never_kills() {
    let mut world = world("hog");
    let traps = world.tuning.tools.traps;
    // Up to 16 yards, set the trap, and back off five yards from it.
    for _ in 0..steps(20.0) {
        let hog = first(&world, Species::Hog);
        if yards(&world, hog) <= 16.0 {
            break;
        }
        let input = walk_to(&world, hog.pos);
        step(&mut world, input);
    }
    let events = step(&mut world, digit(4));
    assert!(events.iter().any(|e| matches!(e, Event::SetTrap { .. })));
    assert_eq!(world.tools.traps_left, traps - 1);
    let set = world.tools.traps[0].pos;
    let hog = first(&world, Species::Hog).pos;
    let back = set + (set - hog).normalized() * yd(5.0);
    for _ in 0..steps(3.0) {
        if world.hunter.pos().distance(back) < 3.0 {
            break;
        }
        let input = walk_to(&world, back);
        step(&mut world, input);
    }
    let mut sprung = None;
    for _ in 0..steps(20.0) {
        let hog = first(&world, Species::Hog).pos;
        let input = face(&world, hog);
        for event in step(&mut world, input) {
            if let Event::TrapSprung { animal } = event {
                sprung = Some((animal, world.tick));
            }
        }
        if sprung.is_some() {
            break;
        }
    }
    let (animal, _) = sprung.expect("the trap sprang");
    let hog = world.animal(animal).unwrap().clone();
    assert_eq!(hog.species, Species::Hog);
    assert_eq!(hog.state, State::Recover);
    assert!(hog.alive());
    assert!(world.tools.traps[0].sprung);
    // Held, it goes nowhere for the trap's hold.
    let pos = hog.pos;
    let held = steps(world.tuning.tools.trap_hold) - 2;
    hold(&mut world, Input::NONE, held);
    let now = world.animal(animal).unwrap();
    assert!(now.pos.distance(pos) < 1.0);
    assert!(now.alive());
}

#[test]
fn bait_upwind_draws_a_grazing_deer_down_to_it_and_bait_downwind_does_not() {
    // The wind blows from the east, to the west.
    for (east, drawn) in [(true, true), (false, false)] {
        let mut world = world("empty");
        let deer_at = world.hunter.pos() + vec2(-yd(20.0), 0.0);
        let id = add_held(&mut world, Species::Deer, deer_at, true);
        // The bait put down east of the deer (upwind) or west of it.
        let bait_at = if east {
            deer_at + vec2(yd(15.0), 0.0)
        } else {
            deer_at - vec2(yd(15.0), 0.0)
        };
        put_hunter(&mut world, bait_at);
        let events = step(&mut world, digit(5));
        assert!(events.iter().any(|e| matches!(e, Event::Baited { .. })));
        // The hunter goes well away north, across the wind.
        put_hunter(&mut world, bait_at + vec2(0.0, -yd(60.0)));
        step(&mut world, Input::NONE);
        let deer = world.animal(id).unwrap();
        assert_eq!(deer.goal.is_some(), drawn, "bait to the east: {east}");
        if drawn {
            assert!(deer.goal.unwrap().distance(bait_at) < 1.0);
        }
    }
}

#[test]
fn the_call_is_thrown_at_the_pointer_no_farther_than_its_reach_and_is_nobodys() {
    let mut world = world("empty");
    let far = world.hunter.pos() + vec2(yd(80.0), 0.0);
    let input = Input {
        digit_6: true,
        ..face(&world, far)
    };
    let events = step(&mut world, input);
    let at = events
        .iter()
        .find_map(|e| match e {
            Event::Called { x, y } => Some(vec2(*x, *y)),
            _ => None,
        })
        .expect("a call");
    let reach = yd(world.tuning.tools.call_throw);
    assert!((at.distance(world.hunter.pos()) - reach).abs() < 2.0);
    let noise = world
        .noises
        .list
        .iter()
        .find(|n| n.kind == NoiseKind::Call)
        .expect("its noise");
    assert!(!noise.by_hunter);
    assert_eq!(noise.loudness, world.tuning.tools.call_noise);
    assert_eq!(world.tools.calls_left, world.tuning.tools.calls - 1);
    // A second call waits its gap.
    let events = step(&mut world, input);
    assert!(!events.iter().any(|e| matches!(e, Event::Called { .. })));
}

#[test]
fn a_call_brings_a_hog_to_look_without_putting_it_onto_the_hunter() {
    let mut world = world("empty");
    let hog_at = world.hunter.pos() + vec2(yd(60.0), 0.0);
    let id = add_held(&mut world, Species::Hog, hog_at, true);
    let call = world.hunter.pos() + vec2(yd(30.0), yd(0.0));
    let input = Input {
        digit_6: true,
        ..face(&world, call)
    };
    step(&mut world, input);
    let mut went = false;
    for _ in 0..steps(6.0) {
        step(&mut world, Input::NONE);
        let hog = world.animal(id).unwrap();
        if hog.pos.distance(hog_at) > yd(3.0) && hog.pos.x < hog_at.x {
            went = true;
            break;
        }
    }
    assert!(went, "the hog came toward the call");
    assert!(!world.animal(id).unwrap().encounter);
}

// ---- Everything together ----

#[test]
fn random_input_in_the_deep_swamp_never_breaks_a_rule() {
    for (region, seed) in [(Region::Bayou, 21), (Region::Blackwater, 22)] {
        for part in [Part::Dawn, Part::Night] {
            let mut world = hunt_in(region, part, 0, 5000);
            world.bank.loadout = [Weapon::Revolver, Weapon::Spear];
            world.arms = backwater::weapons::Arms::new(
                &world.tuning.weapons,
                world.tuning.revolver.rounds,
                world.bank.loadout,
            );
            world.arms.held = Weapon::Revolver;
            let mut rng = Rng::new(seed);
            for _ in 0..steps(90.0) {
                let input = Input {
                    left: rng.chance(0.3),
                    right: rng.chance(0.3),
                    up: rng.chance(0.3),
                    down: rng.chance(0.3),
                    a: rng.chance(0.05),
                    b: rng.chance(0.05),
                    mouse_left: rng.chance(0.1),
                    mouse_right: rng.chance(0.05),
                    digit_1: rng.chance(0.02),
                    digit_2: rng.chance(0.02),
                    digit_4: rng.chance(0.01),
                    digit_5: rng.chance(0.01),
                    digit_6: rng.chance(0.01),
                    pointer: Some((rng.index(640) as i32, rng.index(360) as i32)),
                    ..Input::NONE
                };
                step(&mut world, input);
                if world.phase != Phase::Hunt || world.hunter.dead {
                    break;
                }
            }
        }
    }
}
