//! Tags and the Warden (M5): a tag bought once at prep, with cash and with the
//! reputation the Warden wants first; a kill with no tag is poaching; the
//! Warden at the return takes the bodies poached the first time, and the whole
//! haul after; a death meets no Warden; the journal is never taken.

mod common;

use backwater::animals::Species;
use backwater::hunt::{Bank, Phase, Take};
use backwater::journal::Note;
use backwater::prep;
use backwater::tags::{self, Offer, Verdict};
use backwater::weapons::Weapon;
use backwater::{Event, Tuning, World, yd};
use common::*;
use engine::prelude::*;
use serde::Serialize;

const B: Input = Input {
    b: true,
    ..Input::NONE
};

fn digit(n: usize) -> Input {
    let mut input = Input::NONE;
    match n {
        4 => input.digit_4 = true,
        5 => input.digit_5 = true,
        _ => panic!("no digit {n} here"),
    }
    input
}

/// An animal of the hunt killed where it stands with the knife; its id.
fn kill(world: &mut World, species: Species) -> u32 {
    let index = world
        .animals
        .iter()
        .position(|animal| animal.species == species && animal.alive())
        .expect("an animal of the species");
    let mut events = Vec::new();
    backwater::animals::harm(world, index, 1000.0, Weapon::Knife, &mut events);
    world.animals[index].id
}

/// A body taken into the haul, as `b` beside it would.
fn take_body(world: &mut World, id: u32) {
    let body = world.animals.iter().find(|a| a.id == id).expect("the body");
    put_hunter(world, body.pos + vec2(yd(1.0), 0.0));
    let events = step(world, B);
    assert!(
        events.iter().any(|e| matches!(e, Event::Took { .. })),
        "{events:?}"
    );
    step(world, Input::NONE);
}

/// To the launch, and `b`: home.
fn go_home(world: &mut World) -> Vec<Event> {
    let launch = world.launch;
    put_hunter(world, launch);
    let events = step(world, B);
    assert_eq!(world.phase, Phase::Home, "{events:?}");
    events
}

#[test]
fn a_new_bank_holds_no_tags_and_only_the_deer_and_rabbit_are_lawful() {
    let world = world("prep");
    let table = &world.tuning.species;
    assert!(world.bank.tags.is_empty());
    assert!(tags::tagged(&world.bank, table, Species::Deer));
    assert!(tags::tagged(&world.bank, table, Species::Rabbit));
    assert!(!tags::tagged(&world.bank, table, Species::Hog));
    assert!(!tags::tagged(&world.bank, table, Species::Gator));
    assert!(!tags::tagged(&world.bank, table, Species::Cottonmouth));
    assert!(!tags::tagged(&world.bank, table, Species::Turtle));
    assert_eq!(
        tags::for_sale(table),
        [
            Species::Hog,
            Species::Gator,
            Species::Cottonmouth,
            Species::Turtle
        ]
    );
    assert_eq!(
        tags::offer(&world.bank, table, Species::Hog),
        Offer::Short(table.hog.tag)
    );
    assert_eq!(
        tags::offer(&world.bank, table, Species::Gator),
        Offer::NeedRep(table.gator.tag_rep)
    );
}

#[test]
fn key_4_buys_the_hog_tag_once_with_cash_and_saves() {
    let mut world = world("prep");
    let price = world.tuning.species.hog.tag;
    world.bank.cash = price + 7;

    let events = step(&mut world, digit(4));
    assert_eq!(
        events,
        [Event::TagBought {
            species: Species::Hog,
            cost: price
        }]
    );
    assert!(events.iter().any(World::saves), "a tag bought saves");
    assert_eq!(world.bank.cash, 7);
    assert_eq!(world.bank.tags, [Species::Hog]);
    assert_eq!(
        tags::offer(&world.bank, &world.tuning.species, Species::Hog),
        Offer::Owned
    );

    // Again: nothing, it is owned.
    step(&mut world, Input::NONE);
    assert!(step(&mut world, digit(4)).is_empty());
    assert_eq!(world.bank.cash, 7);
    // The weapons are as they were.
    assert_eq!(world.prep.picks.len(), 2);
}

#[test]
fn a_tag_short_of_cash_or_reputation_is_not_bought() {
    let mut world = world("prep");
    world.bank.cash = world.tuning.species.hog.tag - 1;
    assert!(step(&mut world, digit(4)).is_empty());
    step(&mut world, Input::NONE);

    // The gator wants reputation first, however much cash.
    world.bank.cash = 10_000;
    world.bank.rep = world.tuning.species.gator.tag_rep - 1;
    assert!(step(&mut world, digit(5)).is_empty());
    step(&mut world, Input::NONE);
    world.bank.rep += 1;
    let events = step(&mut world, digit(5));
    assert!(events.contains(&Event::TagBought {
        species: Species::Gator,
        cost: world.tuning.species.gator.tag
    }));
    assert_eq!(world.bank.tags, [Species::Gator]);
}

#[test]
fn a_click_on_a_tag_buys_it() {
    let mut world = world("prep");
    world.bank.cash = 1000;
    let at = prep::tag_button(0, 2).center();
    let input = Input {
        mouse_left: true,
        pointer: Some((at.x as i32, at.y as i32)),
        ..Input::NONE
    };
    let events = step(&mut world, input);
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::TagBought {
                species: Species::Hog,
                ..
            }
        )),
        "{events:?}"
    );
}

#[test]
fn a_hog_killed_with_no_tag_is_poached_and_said_so() {
    let mut world = world("hunt");
    let index = world
        .animals
        .iter()
        .position(|a| a.species == Species::Hog)
        .expect("a hog");
    let mut events = Vec::new();
    backwater::animals::harm(&mut world, index, 1000.0, Weapon::Knife, &mut events);
    let id = world.animals[index].id;
    assert!(
        events.contains(&Event::Poached {
            animal: id,
            species: Species::Hog
        }),
        "{events:?}"
    );
    assert!(world.animals[index].kill.expect("a kill").poached);
    assert_eq!(world.poached.len(), 1);

    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("poached").count() > 0, "the word on the screen");
    assert!(list.tagged("no_tag").count() > 0);

    // A deer is no poaching.
    let mut events = Vec::new();
    let deer = world
        .animals
        .iter()
        .position(|a| a.species == Species::Deer && a.alive())
        .expect("a deer");
    backwater::animals::harm(&mut world, deer, 1000.0, Weapon::Knife, &mut events);
    assert!(!events.iter().any(|e| matches!(e, Event::Poached { .. })));
    assert!(!world.animals[deer].kill.expect("a kill").poached);
}

#[test]
fn a_tagged_hog_is_lawful_and_banks() {
    let mut world = world("hunt");
    world.bank.tags = vec![Species::Hog];
    let hog = kill(&mut world, Species::Hog);
    assert!(world.poached.is_empty());
    take_body(&mut world, hog);
    let cash = world.tuning.species.hog.cash;
    let events = go_home(&mut world);
    assert!(!events.iter().any(|e| matches!(e, Event::Warden { .. })));
    assert_eq!(world.bank.cash, cash);
    assert_eq!(world.bank.killed(Species::Hog), 1);
    assert_eq!(world.verdict, None);
}

#[test]
fn the_first_poaching_is_a_warning_that_takes_only_the_bodies_poached() {
    let mut world = world("hunt");
    let deer = kill(&mut world, Species::Deer);
    take_body(&mut world, deer);
    let hog = kill(&mut world, Species::Hog);
    take_body(&mut world, hog);
    assert!(world.haul.iter().any(|t| t.poached));

    let events = go_home(&mut world);
    assert!(
        events.contains(&Event::Warden {
            warned: true,
            poached: 1,
            seized: 1
        }),
        "{events:?}"
    );
    let deer_cash = world.tuning.species.deer.cash;
    assert!(events.contains(&Event::Returned {
        taken: 1,
        rep: world.ledger[0].rep,
        cash: deer_cash
    }));
    assert_eq!(world.bank.cash, deer_cash);
    assert_eq!(world.bank.killed(Species::Deer), 1);
    assert_eq!(world.bank.killed(Species::Hog), 0);
    assert_eq!(world.bank.warnings, 1);
    assert_eq!(world.bank.seizures, 0);
    assert_eq!(world.verdict, Some(Verdict::Warned { poached: 1 }));
    assert_eq!(world.seized.len(), 1);
    assert_eq!(world.seized[0].species, Species::Hog);

    let mut list = DrawList::new();
    world.draw(&mut list);
    for tag in ["warden", "seized", "ledger"] {
        assert!(list.tagged(tag).count() > 0, "no `{tag}` at home");
    }
}

#[test]
fn after_the_warning_the_warden_takes_the_whole_haul() {
    let mut world = world("hunt");
    world.bank.warnings = world.tuning.warden.warnings;
    world.bank.rep = 30;
    world.bank.cash = 12;
    let deer = kill(&mut world, Species::Deer);
    take_body(&mut world, deer);
    let hog = kill(&mut world, Species::Hog);
    take_body(&mut world, hog);

    let events = go_home(&mut world);
    assert!(
        events.contains(&Event::Warden {
            warned: false,
            poached: 1,
            seized: 2
        }),
        "{events:?}"
    );
    assert!(events.contains(&Event::Returned {
        taken: 0,
        rep: 0,
        cash: 0
    }));
    assert_eq!((world.bank.rep, world.bank.cash), (30, 12));
    assert_eq!(world.bank.killed(Species::Deer), 0);
    assert_eq!(world.bank.hunts, 1, "the hunt still counts");
    assert_eq!(world.bank.seizures, 1);
    assert!(world.ledger.is_empty());
    assert_eq!(world.seized.len(), 2);
}

#[test]
fn a_poached_kill_left_in_the_swamp_still_counts() {
    let mut world = world("hunt");
    world.bank.warnings = world.tuning.warden.warnings;
    let deer = kill(&mut world, Species::Deer);
    take_body(&mut world, deer);
    kill(&mut world, Species::Hog);
    let events = go_home(&mut world);
    assert!(
        events.contains(&Event::Warden {
            warned: false,
            poached: 1,
            seized: 1
        }),
        "{events:?}"
    );
    assert_eq!(world.bank.cash, 0);
}

#[test]
fn a_death_meets_no_warden_and_spends_no_warning_and_keeps_the_journal() {
    let mut world = world("hunt");
    world
        .bank
        .journal
        .witness(Species::Hog, Note::Charges, None);
    let hog = kill(&mut world, Species::Hog);
    take_body(&mut world, hog);
    world.hunter.health = 0;
    world.hunter.dead = true;
    let events = step(&mut world, Input::NONE);
    assert!(!events.iter().any(|e| matches!(e, Event::Warden { .. })));
    assert_eq!(world.bank.warnings, 0);
    assert_eq!(world.bank.seizures, 0);
    assert_eq!(world.bank.deaths, 1);
    assert!(
        world
            .bank
            .journal
            .entry(Species::Hog, Note::Charges)
            .is_some()
    );
}

#[test]
fn the_warden_never_takes_the_journal() {
    let mut world = world("hunt");
    world.bank.warnings = world.tuning.warden.warnings;
    world
        .bank
        .journal
        .witness(Species::Deer, Note::Aware, Some(40.0));
    let before = world.bank.journal.clone();
    let hog = kill(&mut world, Species::Hog);
    take_body(&mut world, hog);
    go_home(&mut world);
    assert_eq!(world.bank.seizures, 1);
    assert_eq!(world.bank.journal, before);
}

#[test]
fn the_warden_stands_at_the_launch() {
    let world = world("hunt");
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("warden").count() > 0);
}

#[test]
fn prep_draws_the_tags_for_sale() {
    let mut world = world("prep");
    world.bank.tags = vec![Species::Hog];
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("tag").count() > 0);
}

/// The bank as M4 saved it, before tags.
#[derive(Serialize)]
struct M4Bank {
    rep: u32,
    cash: u32,
    kills: Vec<(Species, u32)>,
    hunts: u32,
    deaths: u32,
    loadout: [Weapon; 2],
}

#[test]
fn a_save_from_before_tags_loads_with_none_and_an_empty_journal() {
    let old = M4Bank {
        rep: 120,
        cash: 85,
        kills: vec![(Species::Deer, 3)],
        hunts: 4,
        deaths: 1,
        loadout: [Weapon::Rifle, Weapon::Knife],
    };
    let save = Save::of(&old);
    let world = World::load(3, Tuning::default(), &save).expect("it loads");
    assert_eq!(world.bank.rep, 120);
    assert_eq!(world.bank.cash, 85);
    assert!(world.bank.tags.is_empty());
    assert_eq!(world.bank.warnings, 0);
    assert!(world.bank.journal.entries.is_empty());
    let resaved: Bank = world.save().expect("a save").read().expect("a bank");
    assert_eq!(resaved, world.bank);
}

#[test]
fn judge_splits_a_haul_as_the_warden_would() {
    let tuning = Tuning::default();
    let mut bank = Bank::new(&tuning.hunt);
    let lawful = Take {
        species: Species::Deer,
        rep: 15,
        cash: 30,
        weapon: Weapon::Rifle,
        clean: true,
        poached: false,
        trophy: None,
    };
    let poached = Take {
        species: Species::Hog,
        poached: true,
        ..lawful.clone()
    };
    let haul = vec![lawful.clone(), poached.clone()];
    let (kept, seized, verdict) = tags::judge(&mut bank, &tuning.warden, haul.clone(), 0);
    assert_eq!((kept.len(), seized.len(), verdict), (2, 0, None));
    let (kept, seized, _) = tags::judge(&mut bank, &tuning.warden, haul.clone(), 1);
    assert_eq!((kept, seized), (vec![lawful], vec![poached]));
    let (kept, seized, verdict) = tags::judge(&mut bank, &tuning.warden, haul, 1);
    assert_eq!((kept.len(), seized.len()), (0, 2));
    assert_eq!(verdict, Some(Verdict::Seized { poached: 1 }));
}
