//! The hog: it squares up for its telegraph before every charge, a roll through
//! the charge's safe part takes no harm, it is open after, and a careful hunter
//! with only the knife kills it in 15 to 45 seconds.

mod common;

use backwater::animals::{Species, State};
use backwater::weapons::Weapon;
use backwater::{Event, World, steps, yd};
use common::*;
use engine::prelude::*;

/// Keys for the nearest of the eight ways to `way`.
fn keys(way: Vec2) -> Input {
    let way = way.normalized();
    Input {
        right: way.x > 0.38,
        left: way.x < -0.38,
        down: way.y > 0.38,
        up: way.y < -0.38,
        ..Input::NONE
    }
}

/// A careful hunter with only the knife: it walks up to the hog, waits out
/// the warning, rolls across the charge as it comes, and runs in to thrust
/// while the hog is open.
#[derive(Default)]
struct Bot {
    rolling_key: bool,
    thrust_held: bool,
}

impl Bot {
    fn input(&mut self, world: &World) -> Input {
        let Some(hog) = world
            .animals
            .iter()
            .find(|a| a.species == Species::Hog && a.alive())
        else {
            return Input::NONE;
        };
        let distance = yards(world, hog);
        let mut input = face(world, hog.pos);
        if self.rolling_key {
            // Let `a` go: the roll starts now, the way the keys say.
            self.rolling_key = false;
            let side = self.side(world, hog.pos, hog.charge_dir);
            return Input {
                pointer: input.pointer,
                ..keys(side)
            };
        }
        match hog.state {
            State::Charge => {
                let hunter = &world.hunter;
                let ready = !hunter.rolling()
                    && hunter.roll_gap == 0
                    && hunter.stamina >= world.tuning.hunter.roll_cost;
                if distance < 6.5 && ready {
                    self.rolling_key = true;
                    let side = self.side(world, hog.pos, hog.charge_dir);
                    return Input {
                        a: true,
                        pointer: input.pointer,
                        ..keys(side)
                    };
                }
            }
            State::Recover => {
                let row = &world.tuning.species.hog;
                let edge = distance - row.radius;
                // To its flank, not its armored front.
                let flank = hog.pos + hog.facing().perpendicular() * yd(row.radius + 1.5);
                if edge <= world.tuning.weapons.thrust_reach - 0.4 {
                    self.thrust_held = !self.thrust_held;
                    input.mouse_right = self.thrust_held;
                } else {
                    let walk = walk_to(world, flank);
                    input = Input {
                        a: distance > 5.0,
                        ..walk
                    };
                    input.pointer = face(world, hog.pos).pointer;
                }
            }
            State::SquareUp => {
                if distance < 5.0 {
                    let away = world.hunter.pos() * 2.0 - hog.pos;
                    input = Input {
                        pointer: input.pointer,
                        ..walk_to(world, away)
                    };
                }
            }
            _ => {
                if distance > 14.0 {
                    input = Input {
                        pointer: input.pointer,
                        ..walk_to(world, hog.pos)
                    };
                }
            }
        }
        input
    }

    /// The way across a charge, on the side the hunter already stands.
    fn side(&self, world: &World, hog: Vec2, dir: Vec2) -> Vec2 {
        let across = dir.perpendicular();
        if (world.hunter.pos() - hog).dot(across) >= 0.0 {
            across
        } else {
            across * -1.0
        }
    }
}

#[test]
fn a_careful_hunter_with_only_the_knife_kills_the_hog_in_15_to_45_seconds() {
    let mut times: Vec<f32> = Vec::new();
    for seed in 1..=4 {
        let mut tuning = backwater::Tuning {
            start: "hog".to_string(),
            ..backwater::Tuning::default()
        };
        tuning.clearing.refill = false;
        tuning.hunt.loadout = [Weapon::Shotgun, Weapon::Knife];
        let mut world = World::new(seed, tuning);
        step(
            &mut world,
            Input {
                digit_2: true,
                ..Input::NONE
            },
        );
        let mut bot = Bot::default();
        let mut killed = None;
        for _ in 0..steps(90.0) {
            let input = bot.input(&world);
            let events = step(&mut world, input);
            if let Some(Event::Killed { weapon, .. }) =
                events.iter().find(|e| matches!(e, Event::Killed { .. }))
            {
                assert_eq!(*weapon, Weapon::Knife);
                killed = Some(world.tick as f32 / 60.0);
                break;
            }
            assert!(!world.hunter.dead, "seed {seed}: the hog killed the hunter");
        }
        let seconds = killed
            .unwrap_or_else(|| panic!("seed {seed}: no kill in 90 s, hog at {:?}", world.animals));
        times.push(seconds);
    }
    println!("the knife-only kills took {times:?} s");
    for (seed, seconds) in times.iter().enumerate() {
        assert!(
            (15.0..=45.0).contains(seconds),
            "seed {}: the kill took {seconds:.1} s, of {times:?}",
            seed + 1
        );
    }
}

#[test]
fn a_roll_across_the_charge_takes_no_harm() {
    let mut world = world("hog");
    step(
        &mut world,
        Input {
            digit_2: true,
            ..Input::NONE
        },
    );
    let mut bot = Bot::default();
    let mut charges = 0;
    for _ in 0..steps(20.0) {
        let input = bot.input(&world);
        let events = step(&mut world, input);
        charges += events
            .iter()
            .filter(|e| matches!(e, Event::Charged { .. }))
            .count();
        if charges >= 2 && first(&world, Species::Hog).state == State::Recover {
            break;
        }
    }
    assert!(charges >= 2, "{charges} charges");
    assert_eq!(world.hunter.health, world.tuning.hunter.health);
}

#[test]
fn standing_still_in_the_charge_costs_a_health() {
    let mut world = world("hog");
    let mut hurt = None;
    for _ in 0..steps(20.0) {
        let hog = first(&world, Species::Hog).pos;
        let input = if yards(&world, first(&world, Species::Hog)) > 15.0 {
            walk_to(&world, hog)
        } else {
            face(&world, hog)
        };
        let events = step(&mut world, input);
        if let Some(event) = events.iter().find(|e| matches!(e, Event::Hurt { .. })) {
            hurt = Some(event.clone());
            break;
        }
    }
    assert_eq!(
        hurt,
        Some(Event::Hurt {
            health: world.tuning.hunter.health - 1
        })
    );
}

#[test]
fn the_hog_shows_its_warning_for_its_telegraph_before_every_charge() {
    let mut world = world("hog");
    let mut bot = Bot::default();
    step(
        &mut world,
        Input {
            digit_2: true,
            ..Input::NONE
        },
    );
    let telegraph = steps(world.tuning.species.hog.telegraph);
    let mut squared = None;
    let mut charges = 0;
    for _ in 0..steps(30.0) {
        let input = bot.input(&world);
        for event in step(&mut world, input) {
            match event {
                Event::SquaredUp { .. } => squared = Some(world.tick),
                Event::Charged { .. } => {
                    let at = squared.take().expect("a warning before the charge");
                    assert!(
                        world.tick - at >= telegraph,
                        "warned {} steps",
                        world.tick - at
                    );
                    charges += 1;
                }
                _ => {}
            }
        }
    }
    assert!(charges >= 2);
}

#[test]
fn the_knife_does_more_to_a_hog_open_after_its_charge_and_less_to_its_armored_front() {
    let blow = |state: State, side: bool, thrust: bool| -> f32 {
        let mut world = world("hog");
        step(
            &mut world,
            Input {
                digit_2: true,
                ..Input::NONE
            },
        );
        let hunter = world.hunter.pos();
        {
            let hog = first_mut(&mut world, Species::Hog);
            hog.state = state;
            hog.until = 600;
            hog.encounter = true;
            hog.pos = hunter + vec2(yd(3.5), 0.0);
            // Its side to the hunter, or its head.
            hog.heading = if side {
                std::f32::consts::FRAC_PI_2
            } else {
                std::f32::consts::PI
            };
        }
        let hog = first(&world, Species::Hog).pos;
        let input = Input {
            mouse_left: !thrust,
            mouse_right: thrust,
            ..face(&world, hog)
        };
        let mut events = step(&mut world, input);
        let still = face(&world, hog);
        events.extend(hold(&mut world, still, 30));
        events
            .iter()
            .find_map(|e| match e {
                Event::Hit { damage, .. } => Some(*damage),
                _ => None,
            })
            .unwrap_or(0.0)
    };
    let weapons = backwater::Tuning::default().weapons;
    assert_eq!(blow(State::Alert, true, false), weapons.slash_damage);
    assert_eq!(
        blow(State::Recover, true, false),
        weapons.slash_damage * weapons.recover_bonus
    );
    assert_eq!(
        blow(State::Recover, true, true),
        weapons.thrust_damage * weapons.recover_bonus
    );
    assert_eq!(blow(State::Alert, false, false), weapons.slash_damage * 0.5);
}

#[test]
fn a_charge_into_the_pond_stuns_the_hog_for_longer() {
    let mut world = world("hog");
    // The pond is south and east of the start: stand in its shallows with the
    // deep water behind.
    let shore = world.map.cell_rect(Cell::new(45, 21)).center();
    assert_eq!(world.map.kind(Cell::new(45, 21)), Some("shallows"));
    assert_eq!(world.map.kind(Cell::new(45, 22)), Some("water"));
    world.hunter.place(shore);
    let hunter = world.hunter.pos();
    let hog_at = hunter + vec2(0.0, -yd(15.0));
    first_mut(&mut world, Species::Hog).pos = hog_at;
    let mut stunned = false;
    let mut bot = Bot::default();
    for _ in 0..steps(10.0) {
        let input = bot.input(&world);
        step(&mut world, input);
        let hog = first(&world, Species::Hog);
        if hog.state == State::Recover && hog.stunned {
            stunned = true;
            assert_eq!(hog.until, steps(world.tuning.species.hog.stun));
            break;
        }
    }
    assert!(stunned);
}
