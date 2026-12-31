//! The hunt as a run (M3): prep picks the loadout of two and launches the boat;
//! a kill is a body that `b` takes into the haul; `b` at the launch sells the
//! haul into the bank and saves; a death loses the haul and nothing else; a save
//! brings the bank back.

mod common;

use backwater::animals::{Species, State};
use backwater::hunt::{Phase, Take};
use backwater::prep;
use backwater::weapons::Weapon;
use backwater::{Event, Tuning, World, steps};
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

/// The game as it opens: prep, with the shotgun and the knife picked.
fn at_prep() -> World {
    let world = world("prep");
    assert_eq!(world.phase, Phase::Prep);
    world
}

/// Long enough on a screen for Enter to count.
fn wait_screen(world: &mut World) {
    hold(world, Input::NONE, steps(world.tuning.hunt.screen_wait) + 1);
}

/// A click on prep's `i`th card.
fn click_card(world: &mut World, i: usize) -> Vec<Event> {
    let at = prep::card(i).center();
    let input = Input {
        mouse_left: true,
        pointer: Some((at.x as i32, at.y as i32)),
        ..Input::NONE
    };
    let events = step(world, input);
    step(world, Input::NONE);
    events
}

/// A deer of the hunt killed where it stands, by `weapon`.
fn kill_first(world: &mut World, species: Species, weapon: Weapon) -> u32 {
    let index = world
        .animals
        .iter()
        .position(|animal| animal.species == species && animal.alive())
        .expect("an animal of the species");
    let mut events = Vec::new();
    backwater::animals::harm(world, index, 1000.0, weapon, &mut events);
    world.animals[index].id
}

/// A take as a kill of `species` would make it.
fn take(world: &World, species: Species, rep: u32) -> Take {
    Take {
        species,
        rep,
        cash: world.tuning.species.of(species).cash,
        weapon: Weapon::Knife,
        clean: true,
        poached: false,
        trophy: None,
    }
}

#[test]
fn prep_picks_two_and_enter_launches_the_boat_with_them_loudest_first() {
    let mut world = at_prep();
    assert_eq!(world.prep.picks, [Weapon::Shotgun, Weapon::Knife]);
    // A third pick puts back the first.
    let events = step(
        &mut world,
        Input {
            digit_1: true,
            ..Input::NONE
        },
    );
    assert_eq!(
        events,
        [
            Event::PutBack {
                weapon: Weapon::Shotgun
            },
            Event::Picked {
                weapon: Weapon::Rifle
            }
        ]
    );
    assert_eq!(world.prep.loadout(), Some([Weapon::Rifle, Weapon::Knife]));
    wait_screen(&mut world);
    let events = step(&mut world, ENTER);
    assert_eq!(
        events,
        [Event::Launched {
            loadout: [Weapon::Rifle, Weapon::Knife]
        }]
    );
    assert_eq!(world.phase, Phase::Hunt);
    assert_eq!(world.scenario, "hunt");
    assert_eq!(world.bank.loadout, [Weapon::Rifle, Weapon::Knife]);
    assert!(
        world.hunter.pos().distance(world.launch) < 2.0,
        "off the boat"
    );
    assert_eq!(world.arms.held, Weapon::Rifle);
    // Every species the shallows hold at dawn is out (the turtle is the
    // bayou's, M7).
    let out = backwater::daytime::out(&world);
    for species in Species::ALL {
        let here = world.animals.iter().any(|animal| animal.species == species);
        assert_eq!(here, out.of(species) > 0, "{species:?} in the hunt");
    }

    // `1` and `2` are the two picked; the shotgun left at home is not to be had.
    let press = |n: u8| Input {
        digit_1: n == 1,
        digit_2: n == 2,
        digit_3: n == 3,
        ..Input::NONE
    };
    for (n, want) in [
        (2, Weapon::Knife),
        (3, Weapon::Knife),
        (1, Weapon::Rifle),
        (3, Weapon::Rifle),
    ] {
        step(&mut world, press(n));
        step(&mut world, Input::NONE);
        assert_eq!(world.arms.held, want, "after {n}");
    }
}

#[test]
fn prep_will_not_launch_with_one_pick_and_a_click_on_a_card_picks_it() {
    let mut world = at_prep();
    // The shotgun's card, the second, put back.
    let events = click_card(&mut world, 1);
    assert_eq!(
        events,
        [Event::PutBack {
            weapon: Weapon::Shotgun
        }]
    );
    wait_screen(&mut world);
    assert!(step(&mut world, ENTER).is_empty());
    step(&mut world, Input::NONE);
    assert_eq!(world.phase, Phase::Prep);
    // The rifle's card, the first, picked: two, and Enter launches.
    let events = click_card(&mut world, 0);
    assert_eq!(
        events,
        [Event::Picked {
            weapon: Weapon::Rifle
        }]
    );
    let events = step(&mut world, ENTER);
    assert!(matches!(events[..], [Event::Launched { .. }]), "{events:?}");
}

#[test]
fn enter_held_from_before_does_not_skip_a_screen() {
    let mut world = at_prep();
    let events = hold(&mut world, ENTER, 3);
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(world.phase, Phase::Prep);
}

#[test]
fn a_kill_is_a_body_until_b_beside_it_takes_it_into_the_haul() {
    let mut world = world("deer");
    let id = kill_first(&mut world, Species::Deer, Weapon::Knife);
    let body = world.animal(id).expect("the body").clone();
    assert_eq!(body.state, State::Dead);
    let rep = body.kill.expect("a kill on the body").rep;
    assert_eq!(world.bank.rep, 0, "nothing banked in the swamp");

    // Out of reach, `b` takes nothing.
    assert!(
        !step(&mut world, B)
            .iter()
            .any(|e| matches!(e, Event::Took { .. }))
    );
    step(&mut world, Input::NONE);
    for _ in 0..steps(15.0) {
        if yards(&world, world.animal(id).expect("the body")) <= 4.0 {
            break;
        }
        let input = walk_to(&world, body.pos);
        step(&mut world, input);
    }
    let events = step(&mut world, B);
    let cash = world.tuning.species.deer.cash;
    assert!(
        events.contains(&Event::Took {
            animal: id,
            species: Species::Deer,
            rep,
            cash
        }),
        "{events:?}"
    );
    assert!(world.animal(id).is_none(), "the body is carried");
    assert_eq!(world.haul.len(), 1);
    assert_eq!((world.haul[0].rep, world.haul[0].cash), (rep, cash));
    assert_eq!((world.bank.rep, world.bank.cash), (0, 0));
}

#[test]
fn b_beside_a_body_takes_it_and_does_not_load_the_shotgun() {
    let mut world = world("deer");
    world.arms.shells = 0;
    let id = kill_first(&mut world, Species::Deer, Weapon::Shotgun);
    let at = world.animal(id).expect("the body").pos;
    world.hunter.place(at - vec2(14.0, 0.0));
    let events = step(&mut world, B);
    assert!(events.iter().any(|e| matches!(e, Event::Took { .. })));
    assert_eq!(world.arms.loading, None);
}

#[test]
fn b_at_the_launch_sells_the_haul_banks_it_counts_its_kills_and_saves() {
    let mut world = world("hunt");
    world.bank.rep = 100;
    world.bank.cash = 20;
    let deer = take(&world, Species::Deer, 94);
    let hog = take(&world, Species::Hog, 50);
    world.haul = vec![deer.clone(), hog.clone()];
    let rep = deer.rep + hog.rep;
    let cash = deer.cash + hog.cash;

    let events = step(&mut world, B);
    assert!(
        events.contains(&Event::Returned {
            taken: 2,
            rep,
            cash
        }),
        "{events:?}"
    );
    assert!(events.iter().any(World::saves), "the return saves");
    assert_eq!(world.phase, Phase::Home);
    assert!(world.haul.is_empty());
    assert_eq!(world.ledger, [deer, hog]);
    assert_eq!(world.bank.rep, 100 + rep);
    assert_eq!(world.bank.cash, 20 + cash);
    assert_eq!(world.bank.hunts, 1);
    assert_eq!(world.bank.killed(Species::Deer), 1);
    assert_eq!(world.bank.killed(Species::Hog), 1);
    let save = world.save().expect("a save");
    let kept: backwater::hunt::Bank = save.read().expect("the bank");
    assert_eq!(kept, world.bank);

    // The screen waits, then Enter goes to prep with the bank kept.
    assert!(step(&mut world, ENTER).is_empty());
    step(&mut world, Input::NONE);
    wait_screen(&mut world);
    let events = step(&mut world, ENTER);
    assert_eq!(events, [Event::Prepping]);
    assert_eq!(world.phase, Phase::Prep);
    assert_eq!(world.bank.rep, 100 + rep);
    assert_eq!(world.prep.loadout(), Some(world.bank.loadout));
}

#[test]
fn b_away_from_the_launch_with_nothing_in_reach_ends_nothing() {
    let mut world = world("hunt");
    let away = world.launch + vec2(160.0, 0.0);
    world.hunter.place(away);
    let events = step(&mut world, B);
    assert!(
        !events.iter().any(|e| matches!(e, Event::Returned { .. })),
        "{events:?}"
    );
    assert_eq!(world.phase, Phase::Hunt);
}

#[test]
fn a_death_loses_the_haul_and_nothing_else_then_enter_goes_back_to_prep() {
    let mut tuning = Tuning {
        start: "prep".to_string(),
        ..Tuning::default()
    };
    tuning.clearing.refill = false;
    let mut world = World::new(1, tuning);
    wait_screen(&mut world);
    step(&mut world, ENTER);
    assert_eq!(world.phase, Phase::Hunt);
    world.bank.rep = 300;
    world.bank.cash = 75;
    world.haul = vec![take(&world, Species::Deer, 19)];

    let hits = world.tuning.hunter.clone();
    let mut events = Vec::new();
    for _ in 0..hits.health {
        world.hunter.safe = 0;
        world.hunter.take_hit(vec2(0.0, 1.0), &hits, &mut events);
    }
    let events = step(&mut world, Input::NONE);
    assert!(
        events.contains(&Event::HaulLost {
            taken: 1,
            rep: 19,
            cash: world.tuning.species.deer.cash
        }),
        "{events:?}"
    );
    assert!(world.haul.is_empty());
    assert_eq!((world.bank.rep, world.bank.cash), (300, 75));
    assert_eq!(world.bank.deaths, 1);

    wait_screen(&mut world);
    let events = step(&mut world, ENTER);
    assert_eq!(events, [Event::Prepping]);
    assert_eq!(world.phase, Phase::Prep);
    assert_eq!(
        (world.bank.rep, world.bank.cash, world.bank.deaths),
        (300, 75, 1)
    );
}

#[test]
fn the_results_and_the_death_screen_are_no_time_played() {
    let mut world = at_prep();
    assert!(world.in_play(0), "a plan before a hunt is play");
    wait_screen(&mut world);
    step(&mut world, ENTER);
    assert_eq!(world.phase, Phase::Hunt);
    assert!(world.in_play(0));
    // The journal is read in the hunt, and is play.
    step(&mut world, Input::NONE);
    step(&mut world, ENTER);
    assert!(world.reading.is_some());
    assert!(world.in_play(0));
    step(&mut world, Input::NONE);
    step(&mut world, ENTER);
    assert!(world.reading.is_none());

    // Back at the launch, the results wait for Enter.
    step(&mut world, B);
    assert_eq!(world.phase, Phase::Home);
    assert!(!world.in_play(0));
    wait_screen(&mut world);
    assert!(!world.in_play(0));
    step(&mut world, ENTER);
    assert_eq!(world.phase, Phase::Prep);
    assert!(world.in_play(0));

    // And so does the death screen.
    wait_screen(&mut world);
    step(&mut world, ENTER);
    assert_eq!(world.phase, Phase::Hunt);
    let hits = world.tuning.hunter.clone();
    for _ in 0..hits.health {
        assert!(world.in_play(0), "hurt is still play");
        world.hunter.safe = 0;
        world
            .hunter
            .take_hit(vec2(0.0, 1.0), &hits, &mut Vec::new());
    }
    step(&mut world, Input::NONE);
    assert!(world.hunter.dead);
    assert!(!world.in_play(0));
    wait_screen(&mut world);
    assert!(!world.in_play(0));
    step(&mut world, ENTER);
    assert_eq!(world.phase, Phase::Prep);
    assert!(world.in_play(0));
}

#[test]
fn the_save_brings_back_the_bank_at_prep() {
    let mut world = world("hunt");
    world.bank.rep = 412;
    world.bank.cash = 230;
    world.bank.hunts = 5;
    world.bank.deaths = 2;
    world.bank.kills = vec![(Species::Deer, 4), (Species::Hog, 2)];
    world.bank.loadout = [Weapon::Rifle, Weapon::Knife];
    let save = world.save().expect("a save");
    let loaded = World::load(9, Tuning::default(), &save).expect("it loads");
    assert_eq!(loaded.bank, world.bank);
    assert_eq!(loaded.phase, Phase::Prep);
    assert_eq!(loaded.prep.loadout(), Some([Weapon::Rifle, Weapon::Knife]));
    assert_eq!(loaded.save(), Some(save));
}

#[test]
fn a_save_of_the_same_weapon_twice_does_not_load() {
    let mut bank = backwater::hunt::Bank::new(&Tuning::default().hunt);
    bank.loadout = [Weapon::Knife, Weapon::Knife];
    let save = Save::of(&bank);
    assert!(World::load(1, Tuning::default(), &save).is_err());
}

#[test]
fn a_whole_hunt_from_prep_kill_take_and_home_banks_the_kill() {
    let mut tuning = Tuning {
        start: "prep".to_string(),
        ..Tuning::default()
    };
    tuning.clearing.refill = false;
    let mut world = World::new(2, tuning);
    wait_screen(&mut world);
    step(&mut world, ENTER);
    // A deer walked up to and killed with the rifle, then carried home.
    let id = kill_first(&mut world, Species::Deer, Weapon::Rifle);
    let body = world.animal(id).expect("the body").clone();
    let kill = body.kill.expect("a kill");
    assert_eq!(kill.weapon, Weapon::Rifle);
    for _ in 0..steps(40.0) {
        if yards(&world, world.animal(id).expect("the body")) <= 4.0 {
            break;
        }
        let input = walk_to(&world, body.pos);
        step(&mut world, input);
    }
    let events = step(&mut world, B);
    assert!(events.iter().any(|e| matches!(e, Event::Took { .. })));
    step(&mut world, Input::NONE);
    let launch = world.launch;
    for _ in 0..steps(40.0) {
        if world.hunter.pos().distance(launch) <= 8.0 || world.hunter.dead {
            break;
        }
        let input = walk_to(&world, launch);
        step(&mut world, input);
    }
    assert!(!world.hunter.dead);
    let events = step(&mut world, B);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Returned { taken: 1, .. })),
        "{events:?}"
    );
    assert_eq!(world.bank.rep, kill.rep);
    assert_eq!(world.bank.cash, world.tuning.species.deer.cash);
}

#[test]
fn the_prep_and_home_screens_draw() {
    let at = at_prep();
    let mut list = DrawList::new();
    at.draw(&mut list);
    for tag in ["prep", "card", "slot", "bank", "launch_prompt", "boat"] {
        assert!(list.tagged(tag).count() > 0, "no `{tag}` at prep");
    }
    assert_eq!(list.tagged("hunter").count(), 0);

    let mut world = world("hunt");
    world.haul = vec![take(&world, Species::Deer, 19)];
    let mut list = DrawList::new();
    world.draw(&mut list);
    for tag in ["haul", "cash", "rep", "prompt", "boat"] {
        assert!(list.tagged(tag).count() > 0, "no `{tag}` in the hunt");
    }
    step(&mut world, B);
    let mut list = DrawList::new();
    world.draw(&mut list);
    for tag in ["home", "ledger", "bank"] {
        assert!(list.tagged(tag).count() > 0, "no `{tag}` at home");
    }
}

/// The texts drawn under `tag`, their buttons named for `device`.
fn texts(list: &DrawList, tag: &str, device: Device) -> Vec<String> {
    let mut list = list.clone();
    list.name_buttons(device);
    list.tagged(tag)
        .filter_map(|command| match &command.op {
            Op::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_prompts_name_the_buttons_the_player_presses() {
    // `b` is X at the keyboard: a prompt that said B sent players to a key
    // the game never reads.
    let mut world = world("hunt");
    let mut list = DrawList::new();
    world.draw(&mut list);
    let keys = texts(&list, "prompt", Device::Keyboard);
    assert!(keys.contains(&"X  HEAD HOME".to_string()), "{keys:?}");
    let pad = texts(&list, "prompt", Device::Pad);
    assert!(pad.contains(&"B  HEAD HOME".to_string()), "{pad:?}");

    step(&mut world, B);
    let mut list = DrawList::new();
    world.draw(&mut list);
    let home = texts(&list, "home", Device::Keyboard);
    assert!(
        home.contains(&"Enter FOR THE NEXT HUNT".to_string()),
        "{home:?}"
    );

    let mut list = DrawList::new();
    at_prep().draw(&mut list);
    let launch = texts(&list, "launch_prompt", Device::Pad);
    assert!(
        launch.contains(&"Start TO LAUNCH THE BOAT".to_string()),
        "{launch:?}"
    );

    // Beside a body.
    let mut world = common::world("deer");
    let id = kill_first(&mut world, Species::Deer, Weapon::Knife);
    let body = world.animal(id).expect("the body").pos;
    put_hunter(&mut world, body + vec2(12.0, 0.0));
    let mut list = DrawList::new();
    world.draw(&mut list);
    let keys = texts(&list, "prompt", Device::Keyboard);
    assert!(keys.contains(&"X  TAKE THE DEER".to_string()), "{keys:?}");
    let taken = step(&mut world, B);
    assert!(taken.iter().any(|e| matches!(e, Event::Took { .. })));
}

#[test]
fn the_way_home_points_at_the_boat_once_it_is_off_the_screen() {
    let mut world = world("hunt");
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("way_home").count(), 0, "the boat is on screen");
    let far = world.launch + vec2(160.0 * 4.0, 0.0);
    world.hunter.place(far);
    hold(&mut world, Input::NONE, 120);
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("way_home").count() > 0);
}
