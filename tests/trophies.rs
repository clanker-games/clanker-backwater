//! M8, trophies: notables rolled day by day, the named three and their
//! twists, the trail camera, and the bar's wall.

mod common;

use backwater::animals::{self, Species, State};
use backwater::daytime::{self, Part};
use backwater::hunt::{Bank, Phase, Take};
use backwater::regions::Region;
use backwater::terrain::Ground;
use backwater::trophies::{self, Look, Mount, Notable, Outcome, Trophy};
use backwater::weapons::Weapon;
use backwater::{Event, Tuning, World, steps, yd};
use common::*;
use engine::prelude::*;

const ENTER: Input = Input {
    start: true,
    ..Input::NONE
};
const A: Input = Input {
    a: true,
    ..Input::NONE
};
const B: Input = Input {
    b: true,
    ..Input::NONE
};
const RIGHT: Input = Input {
    right: true,
    ..Input::NONE
};
const LEFT: Input = Input {
    left: true,
    ..Input::NONE
};

/// A tuning for the tests: the wind steady from the east, nothing walking
/// in, no hit freeze or shot view, and no notable rolled at the end of a day unless a
/// test says so.
fn tuning() -> Tuning {
    let mut tuning = Tuning::default();
    tuning.clearing.refill = false;
    tuning.wind.random = false;
    tuning.wind.from = 90.0;
    tuning.wind.strength = 1.0;
    tuning.trophies.chance = 0.0;
    // No hit freeze and no shot view, as in `common`: the tests count steps
    // after a blow.
    tuning.impact.freeze = 0.0;
    tuning.impact.freeze_kill = 0.0;
    tuning.shot_view.on = false;
    tuning
}

/// A bank with every region open, at a region and part, and these notables.
fn bank(region: Region, part: Part, notables: Vec<Notable>) -> Bank {
    let tuning = tuning();
    let mut bank = Bank::new(&tuning.hunt);
    bank.rep = 100_000;
    bank.region = region;
    bank.daytime = part;
    bank.notables = notables;
    bank
}

fn notable(region: Region, trophy: Trophy, landmark: usize) -> Notable {
    Notable {
        region,
        trophy,
        landmark,
        days: 3,
        moved: 0,
    }
}

fn hunt(bank: Bank) -> World {
    World::begin(3, tuning(), bank, "hunt")
}

fn hunt_with(bank: Bank, change: impl FnOnce(&mut Tuning)) -> World {
    let mut tuning = tuning();
    change(&mut tuning);
    World::begin(3, tuning, bank, "hunt")
}

fn prep(bank: Bank) -> World {
    let mut world = World::begin(3, tuning(), bank, "prep");
    // Long enough on the screen for a key to count.
    let wait = steps(world.tuning.hunt.screen_wait) + 1;
    hold(&mut world, Input::NONE, wait);
    world
}

/// The index of the animal that is this trophy.
fn trophy_index(world: &World, trophy: Trophy) -> Option<usize> {
    world.animals.iter().position(|a| a.trophy == Some(trophy))
}

// ---- The days and the notables ----

#[test]
fn a_new_game_has_no_notable_and_each_day_rolls_one_in_a_region_at_its_chance() {
    let mut tuning = tuning();
    let bank0 = Bank::new(&tuning.hunt);
    assert_eq!(bank0.day, 0);
    assert!(bank0.notables.is_empty(), "the first day has none");

    tuning.trophies.chance = 1.0;
    tuning.trophies.days = [2, 2];
    let mut bank = bank0.clone();
    trophies::new_day(&mut bank, &tuning.trophies);
    assert_eq!(bank.day, 1);
    assert_eq!(bank.notables.len(), 3, "one in each region");
    for (notable, region) in bank.notables.iter().zip(Region::ALL) {
        assert_eq!(notable.region, region);
        assert!(matches!(notable.trophy, Trophy::Buck | Trophy::Boar));
        assert_eq!(notable.days, 2);
        assert!(notable.landmark < trophies::landmarks(region).len());
    }
    let first = bank.notables.clone();
    // A day on, each is a day older and none is added beside it.
    trophies::new_day(&mut bank, &tuning.trophies);
    assert_eq!(bank.notables.len(), 3);
    assert!(bank.notables.iter().all(|n| n.days == 1));
    assert_eq!(
        bank.notables.iter().map(|n| n.trophy).collect::<Vec<_>>(),
        first.iter().map(|n| n.trophy).collect::<Vec<_>>()
    );
    // Its days run out and a new one is rolled.
    trophies::new_day(&mut bank, &tuning.trophies);
    assert!(bank.notables.iter().all(|n| n.days == 2));

    // At no chance there is never one.
    tuning.trophies.chance = 0.0;
    let mut bank = bank0;
    for _ in 0..30 {
        trophies::new_day(&mut bank, &tuning.trophies);
        assert!(bank.notables.is_empty());
    }
}

#[test]
fn at_the_chance_in_tuning_notables_come_now_and_then() {
    let tuning = Tuning::default();
    let mut bank = Bank::new(&tuning.hunt);
    let mut days_with = 0;
    for _ in 0..200 {
        trophies::new_day(&mut bank, &tuning.trophies);
        bank.rep += 37;
        days_with += bank
            .notables
            .iter()
            .filter(|n| n.region == Region::Shallows)
            .count();
    }
    assert!(
        (40..=190).contains(&days_with),
        "the shallows had a notable {days_with} days of 200"
    );
}

#[test]
fn a_notable_is_aware_inside_the_screen_in_every_part_warier_and_worth_more() {
    let tuning = Tuning::default();
    let t = &tuning.trophies;
    let half_screen = World::CANVAS_SIZE.1 as f32 / 2.0 / yd(1.0);
    for part in Part::ALL {
        for (species, trophy) in [(Species::Deer, Trophy::Buck), (Species::Hog, Trophy::Boar)] {
            let base = daytime::row(&tuning, part, species);
            let mut row = base.clone();
            trophies::apply(t, trophy, &mut row);
            assert!(
                row.aware <= half_screen,
                "{trophy:?} at {part:?} is aware at {} yards",
                row.aware
            );
            assert!(row.aware > base.aware);
            assert!(row.react > base.react);
            assert!(row.wary && !base.wary);
            assert_eq!(row.rep, (base.rep as f32 * 2.5).round() as u32);
            assert!((row.hp - base.hp * 1.2).abs() < 1e-3);
            assert_eq!(trophies::cash(t, trophy, 40), 120);
        }
    }
}

#[test]
fn a_hunt_puts_its_regions_notable_by_its_landmark_and_none_elsewhere() {
    let world = hunt(bank(
        Region::Shallows,
        Part::Dawn,
        vec![notable(Region::Shallows, Trophy::Buck, 0)],
    ));
    let index = trophy_index(&world, Trophy::Buck).expect("the buck is out");
    let buck = &world.animals[index];
    assert_eq!(buck.species, Species::Deer);
    assert!(!buck.enraged);
    let mark = trophies::landmark_point(&world.map, Region::Shallows, 0);
    assert!(
        buck.pos.distance(mark) <= yd(world.tuning.trophies.spread) + 12.0 * 16.0,
        "the buck is {} yards from its landmark",
        buck.pos.distance(mark) / yd(1.0)
    );
    assert_eq!(buck.hp, world.row_of(buck).hp);
    // It took the place of a deer: the count of deer is the part's.
    let deer = world
        .animals
        .iter()
        .filter(|a| a.species == Species::Deer)
        .count();
    assert_eq!(deer, 3);
    assert_eq!(
        world.animals.iter().filter(|a| a.trophy.is_some()).count(),
        1
    );

    // A notable of the bayou is not out in the shallows.
    let world = hunt(bank(
        Region::Shallows,
        Part::Dawn,
        vec![notable(Region::Bayou, Trophy::Boar, 0)],
    ));
    assert!(world.animals.iter().all(|a| a.trophy.is_none()));
}

#[test]
fn the_named_are_out_every_hunt_in_their_haunt_enraged_until_one_is_banked() {
    let world = hunt(bank(Region::Bayou, Part::Night, Vec::new()));
    let index = trophy_index(&world, Trophy::Tusker).expect("Ol' Tusker is out");
    let tusker = &world.animals[index];
    assert_eq!(tusker.species, Species::Hog);
    assert!(tusker.enraged);
    assert_eq!(tusker.hp, world.row_of(tusker).hp);
    assert!(trophy_index(&world, Trophy::Deacon).is_none());

    let world = hunt(bank(Region::Blackwater, Part::Dawn, Vec::new()));
    for trophy in [Trophy::Deacon, Trophy::Widow] {
        let index = trophy_index(&world, trophy).expect("out in the blackwater");
        assert!(world.animals[index].enraged);
    }

    // Once banked, Ol' Tusker is on the wall and never out again.
    let mut b = bank(Region::Bayou, Part::Night, Vec::new());
    b.fallen.push(Trophy::Tusker);
    let world = hunt(b);
    assert!(trophy_index(&world, Trophy::Tusker).is_none());
}

#[test]
fn a_wary_notable_runs_at_its_first_alert_and_never_squares_up() {
    let mut world = hunt(bank(
        Region::Shallows,
        Part::Dawn,
        vec![notable(Region::Shallows, Trophy::Boar, 0)],
    ));
    let index = trophy_index(&world, Trophy::Boar).expect("the boar is out");
    let id = world.animals[index].id;
    let at = world.animals[index].pos;
    put_hunter(&mut world, at + vec2(-yd(14.0), 0.0));
    let mut fled = false;
    for _ in 0..steps(8.0) {
        let Some(boar) = world.animals.iter().find(|a| a.id == id) else {
            break;
        };
        let input = walk_to(&world, boar.pos);
        step(&mut world, input);
        let Some(boar) = world.animals.iter().find(|a| a.id == id) else {
            break;
        };
        assert!(
            !matches!(
                boar.state,
                State::Alert | State::Investigate | State::SquareUp | State::Charge
            ),
            "the boar stood at {:?}",
            boar.state
        );
        fled |= boar.state == State::Flee;
    }
    assert!(fled, "it ran");
}

#[test]
fn a_notable_spooked_off_the_map_is_gone_for_good_unless_moves_lets_it_move() {
    let spook = |moves: u32, times: u32| -> Vec<Notable> {
        let mut world = hunt_with(
            bank(
                Region::Shallows,
                Part::Dawn,
                vec![notable(Region::Shallows, Trophy::Buck, 2)],
            ),
            |t| t.trophies.moves = moves,
        );
        for _ in 0..times {
            world.outcomes.push(Outcome::Spooked(Trophy::Buck));
            let mut events = Vec::new();
            trophies::end_day(&mut world, &[], &mut events);
        }
        world.bank.notables
    };
    assert!(spook(0, 1).is_empty(), "the design: it leaves for good");
    let moved = spook(1, 1);
    assert_eq!(moved.len(), 1);
    assert_ne!(moved[0].landmark, 2, "it moved to another landmark");
    assert_eq!(moved[0].moved, 1);
    assert!(spook(1, 2).is_empty(), "spooked again it is gone");
}

#[test]
fn a_notable_killed_and_banked_goes_up_on_the_wall_and_off_the_map() {
    let mut world = hunt(bank(
        Region::Shallows,
        Part::Dawn,
        vec![notable(Region::Shallows, Trophy::Buck, 4)],
    ));
    world.bank.cash = 0;
    let index = trophy_index(&world, Trophy::Buck).expect("the buck is out");
    let mut events = Vec::new();
    animals::harm(&mut world, index, 1000.0, Weapon::Rifle, &mut events);
    assert!(world.outcomes.contains(&Outcome::Felled(Trophy::Buck)));
    let body = world.animals[index].pos;
    put_hunter(&mut world, body + vec2(yd(1.0), 0.0));
    let events = step(&mut world, B);
    assert!(
        events.iter().any(|e| matches!(e, Event::Took { .. })),
        "{events:?}"
    );
    let take: Take = world.haul[0].clone();
    assert_eq!(take.trophy, Some(Trophy::Buck));
    assert_eq!(
        take.cash,
        trophies::cash(
            &world.tuning.trophies,
            Trophy::Buck,
            world.tuning.species.deer.cash
        )
    );

    let launch = world.launch;
    put_hunter(&mut world, launch);
    step(&mut world, Input::NONE);
    let events = step(&mut world, B);
    assert!(
        events.contains(&Event::Mounted {
            trophy: Trophy::Buck
        }),
        "{events:?} {:?}",
        world.phase
    );
    assert_eq!(world.phase, Phase::Home);
    assert_eq!(world.bank.wall.len(), 1);
    let mount = &world.bank.wall[0];
    assert_eq!(
        (mount.trophy, mount.region, mount.weapon, mount.rep),
        (Trophy::Buck, Region::Shallows, Weapon::Rifle, take.rep)
    );
    assert!(
        world.bank.notables.is_empty(),
        "the buck is gone from the map"
    );
    assert_eq!(world.bank.day, 1, "a new day");
    assert!(
        world.bank.fallen.is_empty(),
        "a notable is not one of the three"
    );
}

#[test]
fn a_named_one_banked_is_fallen_and_a_death_banks_nothing() {
    let mut world = hunt(bank(Region::Bayou, Part::Night, Vec::new()));
    let take = Take {
        species: Species::Hog,
        rep: 300,
        cash: 120,
        weapon: Weapon::Spear,
        clean: false,
        poached: false,
        trophy: Some(Trophy::Tusker),
    };
    let mut events = Vec::new();
    trophies::end_day(&mut world, std::slice::from_ref(&take), &mut events);
    assert_eq!(world.bank.fallen, [Trophy::Tusker]);
    assert_eq!(world.bank.wall.len(), 1);

    // A death on the way home: the haul is lost and nothing goes up.
    let mut world = hunt(bank(Region::Bayou, Part::Night, Vec::new()));
    world.haul = vec![take];
    let mut events = Vec::new();
    backwater::hunt::died(&mut world, &mut events);
    assert!(world.bank.wall.is_empty());
    assert!(world.bank.fallen.is_empty());
    assert_eq!(world.bank.day, 1);
}

// ---- The named three's twists ----

/// The hog scenario with its hog made Ol' Tusker, `yards` east of the hunter.
fn tusker_at(yards: f32) -> World {
    let mut world = world("hog");
    let at = world.hunter.pos() + vec2(yd(yards), 0.0);
    let index = world
        .animals
        .iter()
        .position(|a| a.species == Species::Hog)
        .unwrap();
    let hog = &mut world.animals[index];
    hog.trophy = Some(Trophy::Tusker);
    hog.enraged = true;
    hog.pos = at;
    hog.heading = std::f32::consts::PI;
    world
}

#[test]
fn ol_tusker_pulls_up_short_on_his_first_charge_then_squares_up_again() {
    let mut world = tusker_at(16.0);
    let feint = world.tuning.trophies.tusker.feint;
    let telegraph = steps(world.row_of(first(&world, Species::Hog)).telegraph);
    let mut charges = Vec::new();
    let mut squared = None;
    let mut start = Vec2::ZERO;
    let mut health = world.hunter.health;
    for _ in 0..steps(12.0) {
        // The hunter stands where it is.
        let hog = first(&world, Species::Hog).pos;
        let input = face(&world, hog);
        for event in step(&mut world, input) {
            match event {
                Event::SquaredUp { .. } => squared = Some(world.tick),
                Event::Charged { .. } => {
                    let at = squared.take().expect("squared up before the charge");
                    assert!(world.tick - at >= telegraph);
                    start = first(&world, Species::Hog).pos;
                    charges.push(world.tick);
                }
                _ => {}
            }
        }
        let tusker = first(&world, Species::Hog);
        if charges.len() == 1 && tusker.state != State::Charge && squared.is_none() {
            // The feint ended: no farther than its yards, and no harm done.
            let ran = tusker.pos.distance(start) / yd(1.0);
            assert!(ran <= feint + 0.5, "the feint ran {ran} yards");
            assert_eq!(world.hunter.health, health);
        }
        if charges.len() >= 2 {
            break;
        }
        health = world.hunter.health;
    }
    assert!(charges.len() >= 2, "the feint, then the charge");
}

/// The gator scenario with its gator made Old Deacon, `yards` east.
fn deacon_at(yards: f32) -> World {
    let mut world = world("gator");
    let at = world.hunter.pos() + vec2(yd(yards), 0.0);
    let gator = first_mut(&mut world, Species::Gator);
    gator.trophy = Some(Trophy::Deacon);
    gator.enraged = true;
    gator.pos = at;
    gator.heading = std::f32::consts::PI;
    world
}

#[test]
fn old_deacon_goes_under_and_comes_up_between_his_rings_from_the_hunter() {
    let mut world = deacon_at(9.0);
    let row = world.row_of(first(&world, Species::Gator));
    assert!(row.dive > 0.0);
    let mut dives = 0;
    let mut was_under = false;
    let mut rises = Vec::new();
    for _ in 0..steps(40.0) {
        let gator = first(&world, Species::Gator).pos;
        let input = face(&world, gator);
        step(&mut world, input);
        let deacon = first(&world, Species::Gator);
        let under = deacon.under > 0;
        if under && !was_under {
            dives += 1;
        }
        if was_under && !under {
            rises.push(yards(&world, deacon));
            assert_eq!(deacon.state, State::Alert);
            assert!(Ground::at(&world.map, deacon.pos).wet());
        }
        was_under = under;
        if world.hunter.health < world.tuning.hunter.health {
            break;
        }
    }
    assert!(dives >= 1, "he went under");
    assert!(!rises.is_empty(), "and came up");
    for far in rises {
        assert!(
            far >= row.attack + 1.5 && far <= row.react.max(row.attack + 3.0) + 0.5,
            "he came up {far} yards off"
        );
    }
}

#[test]
fn old_deacons_roll_drags_the_hunter_but_never_into_the_deep_water_or_the_woods() {
    let mut world = deacon_at(3.5);
    let deacon = first(&world, Species::Gator).id;
    let mut held = false;
    for _ in 0..steps(5.0) {
        step(&mut world, Input::NONE);
        let ground = Ground::at(&world.map, world.hunter.pos());
        assert!(
            ground != Ground::Water && ground != Ground::Woods,
            "{ground:?}"
        );
        held |= world.hunter.held_by == Some(deacon);
    }
    assert!(held, "he took hold");
}

#[test]
fn the_widow_lies_with_her_brood_and_the_count_of_cottonmouths_is_the_parts() {
    for part in Part::ALL {
        let world = hunt(bank(Region::Blackwater, part, Vec::new()));
        let snakes = world
            .animals
            .iter()
            .filter(|a| a.species == Species::Cottonmouth)
            .count() as u32;
        let out = world
            .tuning
            .regions
            .of(Region::Blackwater)
            .out
            .as_ref()
            .map_or_else(|| world.tuning.daytime.of(part).out, |out| out.of(part));
        assert_eq!(snakes, out.of(Species::Cottonmouth), "{part:?}");
        let Some(index) = trophy_index(&world, Trophy::Widow) else {
            assert_eq!(snakes, 0, "{part:?}: cottonmouths out but no Widow");
            continue;
        };
        let widow = world.animals[index].pos;
        let brood: Vec<_> = world.animals.iter().filter(|a| a.brood).collect();
        let [least, most] = world.tuning.trophies.widow.brood;
        assert!(brood.len() as u32 <= most);
        assert!(brood.len() as u32 >= least.min(snakes - 1), "{part:?}");
        for snake in brood {
            assert_eq!(snake.species, Species::Cottonmouth);
            assert!(snake.trophy.is_none());
            assert!(
                snake.pos.distance(widow) <= yd(world.tuning.trophies.widow.nest) + 12.0 * 16.0
            );
        }
    }
}

// ---- The trail camera and the wall ----

#[test]
fn a_takes_the_camera_bought_once_from_the_cash_and_enter_closes_it() {
    let mut b = bank(Region::Shallows, Part::Dawn, Vec::new());
    b.cash = 100;
    let mut world = prep(b);
    let cost = trophies::camera_cost(&world.tuning.trophies, Region::Shallows);
    assert_eq!(cost, 150);
    // Too little cash: nothing.
    let events = step(&mut world, A);
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(world.looking, None);

    world.bank.cash = 200;
    step(&mut world, Input::NONE);
    let events = step(&mut world, A);
    assert!(events.contains(&Event::CameraBought {
        region: Region::Shallows,
        cost
    }));
    assert!(events.contains(&Event::PhotosOpened {
        region: Region::Shallows
    }));
    assert!(events.iter().any(World::saves), "a camera bought saves");
    assert_eq!(world.bank.cash, 50);
    assert_eq!(world.bank.cameras, [Region::Shallows]);
    assert_eq!(world.looking, Some(Look::Camera));
    // Prep holds still while it is open: Enter closes it, and starts nothing.
    step(&mut world, Input::NONE);
    let events = step(&mut world, ENTER);
    assert_eq!(events, [Event::LookClosed]);
    assert_eq!(world.phase, Phase::Prep);
    // Owned, it opens again for nothing.
    step(&mut world, Input::NONE);
    let events = step(&mut world, A);
    assert_eq!(
        events,
        [Event::PhotosOpened {
            region: Region::Shallows
        }]
    );
    assert_eq!(world.bank.cash, 50);
    // A click on the button does the same.
    step(&mut world, ENTER);
    step(&mut world, Input::NONE);
    let at = trophies::camera_button().center();
    let click = Input {
        mouse_left: true,
        pointer: Some((at.x as i32, at.y as i32)),
        ..Input::NONE
    };
    let events = step(&mut world, click);
    assert!(events.contains(&Event::PhotosOpened {
        region: Region::Shallows
    }));
}

#[test]
fn b_opens_the_wall_and_the_arrows_turn_its_pages() {
    let mut b = bank(Region::Shallows, Part::Dawn, Vec::new());
    for day in 0..9 {
        b.wall.push(Mount {
            trophy: if day % 2 == 0 {
                Trophy::Buck
            } else {
                Trophy::Boar
            },
            region: Region::Shallows,
            weapon: Weapon::Rifle,
            clean: true,
            rep: 100,
            day,
        });
    }
    b.wall.push(Mount {
        trophy: Trophy::Widow,
        region: Region::Blackwater,
        weapon: Weapon::Shotgun,
        clean: false,
        rep: 400,
        day: 9,
    });
    assert_eq!(trophies::pages(&b), 3, "nine notables, four to a page");
    let mut world = prep(b);
    let events = step(&mut world, B);
    assert_eq!(events, [Event::WallOpened]);
    assert_eq!(world.looking, Some(Look::Wall { page: 0 }));
    step(&mut world, Input::NONE);
    step(&mut world, RIGHT);
    assert_eq!(world.looking, Some(Look::Wall { page: 1 }));
    step(&mut world, Input::NONE);
    step(&mut world, LEFT);
    step(&mut world, Input::NONE);
    step(&mut world, LEFT);
    assert_eq!(world.looking, Some(Look::Wall { page: 2 }), "it wraps");
    step(&mut world, Input::NONE);
    assert_eq!(step(&mut world, B), [Event::LookClosed]);
    assert_eq!(world.looking, None);
}

#[test]
fn the_new_bank_saves_and_loads_whole() {
    let mut b = bank(
        Region::Bayou,
        Part::Dusk,
        vec![notable(Region::Bayou, Trophy::Boar, 5)],
    );
    b.day = 7;
    b.cameras = vec![Region::Shallows, Region::Bayou];
    b.fallen = vec![Trophy::Deacon];
    b.wall.push(Mount {
        trophy: Trophy::Deacon,
        region: Region::Blackwater,
        weapon: Weapon::Spear,
        clean: true,
        rep: 900,
        day: 5,
    });
    let world = World::begin(3, tuning(), b.clone(), "prep");
    let save = world.save().expect("a save");
    let loaded = World::load(9, tuning(), &save).expect("it loads");
    assert_eq!(loaded.bank, b);
}

#[test]
fn every_landmark_is_on_its_map_with_open_ground_by_it() {
    for region in Region::ALL {
        let world = hunt(bank(region, Part::Dawn, Vec::new()));
        for (i, mark) in trophies::landmarks(region).iter().enumerate() {
            let at = trophies::landmark_point(&world.map, region, i);
            assert!(world.map_rect().contains(at), "{}", mark.name);
            // Ground a buck or a boar may stand on within the twelve cells a
            // trophy is put by: the pools are in the deep water, the
            // island's woods in the trees.
            let open = (-12..=12).any(|dx| {
                (-12..=12).any(|dy| {
                    let by = at + vec2(dx as f32 * 16.0, dy as f32 * 16.0);
                    world.map_rect().contains(by)
                        && !matches!(Ground::at(&world.map, by), Ground::Woods | Ground::Water)
                })
            });
            assert!(open, "{} in {region:?}", mark.name);
        }
    }
}

#[test]
fn random_input_on_hunts_with_trophies_never_breaks_a_rule() {
    let hunts = [
        (Region::Shallows, Part::Dawn, Trophy::Buck),
        (Region::Bayou, Part::Night, Trophy::Boar),
        (Region::Blackwater, Part::Dawn, Trophy::Boar),
        (Region::Blackwater, Part::Night, Trophy::Buck),
    ];
    for (n, (region, part, kind)) in hunts.into_iter().enumerate() {
        let mut world = hunt(bank(region, part, vec![notable(region, kind, n)]));
        let mut rng = Rng::new(40 + n as u64);
        let mut input = Input::NONE;
        for _ in 0..steps(60.0) {
            if rng.chance(0.1) {
                input = Input {
                    up: rng.chance(0.3),
                    down: rng.chance(0.3),
                    left: rng.chance(0.3),
                    right: rng.chance(0.3),
                    a: rng.chance(0.05),
                    b: rng.chance(0.05),
                    mouse_left: rng.chance(0.2),
                    mouse_right: rng.chance(0.1),
                    pointer: Some((rng.range_i32(0, 640), rng.range_i32(0, 360))),
                    ..Input::NONE
                };
            }
            step(&mut world, input);
            if world.phase != Phase::Hunt {
                break;
            }
        }
    }
}
