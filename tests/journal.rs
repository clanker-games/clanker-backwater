//! The journal (M5): granddaddy's almanac, filled in by what the hunter sees
//! the animals do on the screen. A ring is written as a range of yards that
//! narrows as it is seen again; nothing off the screen is written; granddaddy's
//! notes are there from the start; `start` or `0` opens it and the swamp waits.

mod common;

use backwater::animals::{Species, State};
use backwater::hunt::Phase;
use backwater::journal::{self, Entry, Journal, Known, Note};
use backwater::weapons::Weapon;
use backwater::{Event, steps, yd};
use common::*;
use engine::prelude::*;

const ENTER: Input = Input {
    start: true,
    ..Input::NONE
};
const ZERO: Input = Input {
    digit_0: true,
    ..Input::NONE
};

fn wrote(events: &[Event], species: Species, note: Note) -> bool {
    events.contains(&Event::Wrote { species, note })
}

#[test]
fn walking_at_a_deer_writes_where_it_noticed_and_where_it_ran() {
    let mut world = world("deer");
    hold_head(first_mut(&mut world, Species::Deer), false);
    let mut all = Vec::new();
    let mut seen = Vec::new();
    for _ in 0..steps(6.0) {
        let deer = first(&world, Species::Deer).pos;
        let input = walk_to(&world, deer);
        let events = step(&mut world, input);
        let at = yards(&world, first(&world, Species::Deer));
        if events
            .iter()
            .any(|e| matches!(e, Event::Alerted { .. } | Event::Fled { .. }))
        {
            seen.push(at);
        }
        let fled = events.iter().any(|e| matches!(e, Event::Fled { .. }));
        all.extend(events);
        if fled {
            break;
        }
    }
    assert!(wrote(&all, Species::Deer, Note::Aware), "{all:?}");
    assert!(wrote(&all, Species::Deer, Note::React), "{all:?}");
    let book = &world.bank.journal;
    let aware = book.entry(Species::Deer, Note::Aware).expect("aware");
    let react = book.entry(Species::Deer, Note::React).expect("react");
    let row = &world.tuning.species.deer;
    assert!((aware.lo - row.aware).abs() < 1.5, "{aware:?}");
    assert!((react.lo - row.react).abs() < 1.5, "{react:?}");
    assert_eq!((aware.seen, react.seen), (1, 1));
    // Once seen, the range is the margin either side.
    let (lo, hi) = journal::range(aware, world.tuning.journal.margin);
    assert!(lo as f32 <= row.aware && hi as f32 >= row.aware);
    let margin = world.tuning.journal.margin as u32;
    assert!(
        (2 * margin..=2 * margin + 1).contains(&(hi - lo)),
        "{lo}-{hi}"
    );
    let line = journal::line(&world, Species::Deer, Note::Aware);
    assert!(line.contains(&format!("{lo}-{hi} YD")), "{line}");
}

#[test]
fn a_range_narrows_with_every_sighting() {
    let mut book = Journal::default();
    assert!(book.witness(Species::Hog, Note::Aware, Some(30.4)));
    let first = journal::range(book.entry(Species::Hog, Note::Aware).unwrap(), 10.0);
    assert_eq!(first, (20, 41));
    assert!(!book.witness(Species::Hog, Note::Aware, Some(29.6)));
    assert!(!book.witness(Species::Hog, Note::Aware, Some(30.0)));
    let entry: &Entry = book.entry(Species::Hog, Note::Aware).unwrap();
    assert_eq!(entry.seen, 3);
    let third = journal::range(entry, 10.0);
    assert_eq!(third, (26, 34));
    assert!(third.1 - third.0 < first.1 - first.0);
}

#[test]
fn a_fresh_journal_holds_only_granddaddys_notes() {
    let world = world("prep");
    let tuning = &world.tuning.journal;
    let book = &world.bank.journal;
    assert!(book.entries.is_empty());
    assert_eq!(
        book.known(tuning, Species::Deer, Note::GoesForGood),
        Known::Granddaddy
    );
    assert_eq!(
        book.known(tuning, Species::Hog, Note::SquaresUp),
        Known::Granddaddy
    );
    assert_eq!(book.known(tuning, Species::Hog, Note::Charges), Known::No);
    // Every page is part filled and part blank.
    for species in journal::PAGES {
        let (known, all) = book.filled(tuning, species);
        assert!(known > 0 && known < all, "{species:?} {known} of {all}");
    }
}

#[test]
fn a_shot_seen_sends_the_deer_off_for_good_but_one_off_the_screen_writes_nothing() {
    // On the screen: granddaddy's note, now seen, and no new word of it.
    let mut world = world("deer");
    hold_head(first_mut(&mut world, Species::Deer), true);
    let deer = first(&world, Species::Deer).pos;
    let shot = Input {
        mouse_left: true,
        ..face(&world, deer)
    };
    let events = step(&mut world, shot);
    assert!(events.iter().any(|e| matches!(e, Event::Shot { .. })));
    assert!(events.iter().any(|e| matches!(e, Event::Fled { .. })));
    let entry = world
        .bank
        .journal
        .entry(Species::Deer, Note::GoesForGood)
        .expect("seen");
    assert_eq!(entry.seen, 1);
    assert!(!wrote(&events, Species::Deer, Note::GoesForGood));

    // Off the screen: nothing.
    let mut world = common::world("deer");
    let hunter = world.hunter.pos();
    {
        let deer = first_mut(&mut world, Species::Deer);
        hold_head(deer, true);
        deer.pos = hunter + vec2(yd(100.0), 0.0);
    }
    let deer = first(&world, Species::Deer).pos;
    assert!(!on_screen(&world, deer));
    let shot = Input {
        mouse_left: true,
        ..face(&world, deer)
    };
    let events = step(&mut world, shot);
    assert!(events.iter().any(|e| matches!(e, Event::Fled { .. })));
    assert!(
        world.bank.journal.entries.is_empty(),
        "{:?}",
        world.bank.journal
    );
}

#[test]
fn sneaking_up_on_a_grazing_deer_writes_that_it_sees_nothing_head_down() {
    let mut world = world("deer");
    hold_head(first_mut(&mut world, Species::Deer), true);
    let deer = first(&world, Species::Deer).pos;
    let row = world.tuning.species.deer.clone();
    for _ in 0..steps(20.0) {
        if yards(&world, first(&world, Species::Deer)) < row.aware - 2.0 {
            break;
        }
        let input = Input {
            shift: true,
            ..walk_to(&world, deer)
        };
        step(&mut world, input);
    }
    assert_eq!(first(&world, Species::Deer).state, State::Graze);
    assert!(
        world
            .bank
            .journal
            .entry(Species::Deer, Note::HeadDown)
            .is_some()
    );
    let line = journal::line(&world, Species::Deer, Note::HeadDown);
    assert_eq!(line, "SEES NOTHING WITH ITS HEAD DOWN");
}

#[test]
fn a_deer_that_smells_the_hunter_is_written_nose_up_and_running_from_scent() {
    let mut world = world("empty");
    let at = world.hunter.pos();
    let deer = add_held(&mut world, Species::Deer, at + vec2(-yd(37.0), 0.0), true);
    let mut all = Vec::new();
    for _ in 0..steps(45.0) {
        let events = step(&mut world, Input::NONE);
        let fled = events
            .iter()
            .any(|e| matches!(e, Event::Fled { animal } if *animal == deer));
        all.extend(events);
        if fled {
            break;
        }
    }
    assert!(wrote(&all, Species::Deer, Note::NoseUp), "{all:?}");
    assert!(wrote(&all, Species::Deer, Note::RunsFromScent), "{all:?}");
    assert!(
        world
            .bank
            .journal
            .entry(Species::Deer, Note::Aware)
            .is_none(),
        "it never saw the hunter"
    );
}

#[test]
fn a_hog_walked_at_is_written_squaring_up_charging_and_open_after() {
    let mut world = world("hog");
    hold_head(first_mut(&mut world, Species::Hog), false);
    let mut all = Vec::new();
    let mut squared = false;
    for _ in 0..steps(12.0) {
        let hog = first(&world, Species::Hog).clone();
        let input = if squared {
            face(&world, hog.pos)
        } else {
            walk_to(&world, hog.pos)
        };
        let events = step(&mut world, input);
        squared |= events.iter().any(|e| matches!(e, Event::SquaredUp { .. }));
        all.extend(events);
        if world.bank.journal.entry(Species::Hog, Note::Open).is_some()
            || world
                .bank
                .journal
                .entry(Species::Hog, Note::Stunned)
                .is_some()
        {
            break;
        }
    }
    let book = &world.bank.journal;
    assert!(book.entry(Species::Hog, Note::SquaresUp).is_some());
    assert!(book.entry(Species::Hog, Note::React).is_some());
    assert!(book.entry(Species::Hog, Note::Charges).is_some());
    assert!(
        book.entry(Species::Hog, Note::Open).is_some()
            || book.entry(Species::Hog, Note::Stunned).is_some()
    );
    // Granddaddy knew it squares up; the charge is news.
    assert!(!wrote(&all, Species::Hog, Note::SquaresUp));
    assert!(wrote(&all, Species::Hog, Note::Charges));
}

#[test]
fn a_knife_on_a_hogs_front_is_written_as_armor() {
    let mut world = world("hog");
    let hunter = world.hunter.pos();
    {
        let hog = first_mut(&mut world, Species::Hog);
        hog.pos = hunter + vec2(yd(2.0), 0.0);
        hog.heading = std::f32::consts::PI;
        hog.state = State::Alert;
    }
    let index = world
        .animals
        .iter()
        .position(|a| a.species == Species::Hog)
        .unwrap();
    let mut events = Vec::new();
    backwater::animals::harm(&mut world, index, 1.0, Weapon::Knife, &mut events);
    let id = world.animals[index].id;
    assert!(world.animals[index].struck < 1.0);
    // The watch reads the hits of a step from its events.
    let first_event = events.len();
    events.push(Event::Hit {
        animal: id,
        damage: 1.0,
    });
    journal::watch(&mut world, first_event, &mut events);
    assert!(
        world
            .bank
            .journal
            .entry(Species::Hog, Note::Armored)
            .is_some()
    );
}

#[test]
fn the_gator_is_written_gaping_before_it_lunges() {
    let mut world = world("gator");
    let at = world.hunter.pos() + vec2(yd(3.5), 0.0);
    {
        let g = first_mut(&mut world, Species::Gator);
        g.pos = at;
        g.heading = std::f32::consts::PI;
    }
    let mut all = Vec::new();
    for _ in 0..steps(3.0) {
        all.extend(step(&mut world, Input::NONE));
        if matches!(
            first(&world, Species::Gator).state,
            State::Charge | State::DeathRoll
        ) {
            break;
        }
    }
    assert!(wrote(&all, Species::Gator, Note::Gapes), "{all:?}");
}

#[test]
fn enter_opens_the_journal_in_a_hunt_and_the_swamp_waits_until_it_closes() {
    let mut world = world("deer");
    let tick = world.tick;
    let deer = first(&world, Species::Deer).pos;

    let events = step(&mut world, ENTER);
    assert_eq!(events, [Event::JournalOpened { page: 0 }]);
    assert_eq!(world.reading, Some(0));
    // A held shot does nothing while it is open.
    let shoot = Input {
        mouse_left: true,
        ..face(&world, deer)
    };
    let events = hold(&mut world, shoot, 120);
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(world.tick, tick, "no step passed");
    assert_eq!(first(&world, Species::Deer).pos, deer);

    // The arrows and the digits turn the pages.
    step(&mut world, Input::NONE);
    step(
        &mut world,
        Input {
            right: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.reading, Some(1));
    step(&mut world, Input::NONE);
    step(
        &mut world,
        Input {
            digit_4: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.reading, Some(3));
    step(&mut world, Input::NONE);
    step(
        &mut world,
        Input {
            left: true,
            ..Input::NONE
        },
    );
    assert_eq!(world.reading, Some(2));

    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("journal").count() > 0);
    assert_eq!(
        list.tagged("journal_tab").count() % backwater::journal::PAGES.len(),
        0
    );
    assert!(list.tagged("journal_granddaddy").count() > 0);
    assert!(list.tagged("journal_blank").count() > 0);

    step(&mut world, Input::NONE);
    let events = step(&mut world, ENTER);
    assert_eq!(events, [Event::JournalClosed]);
    assert_eq!(world.reading, None);
    step(&mut world, Input::NONE);
    assert_eq!(world.tick, tick + 1);
    // It opens again at the page it was left at.
    step(&mut world, ZERO);
    assert_eq!(world.reading, Some(2));
}

#[test]
fn at_prep_0_opens_the_journal_and_enter_closes_it_without_launching() {
    let mut world = world("prep");
    let wait = steps(world.tuning.hunt.screen_wait) + 1;
    hold(&mut world, Input::NONE, wait);
    let events = step(&mut world, ZERO);
    assert_eq!(events, [Event::JournalOpened { page: 0 }]);
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("journal").count() > 0);
    step(&mut world, Input::NONE);
    let events = step(&mut world, ENTER);
    assert_eq!(events, [Event::JournalClosed]);
    assert_eq!(world.phase, Phase::Prep);
    step(&mut world, Input::NONE);
    let events = step(&mut world, ENTER);
    assert!(
        events.iter().any(|e| matches!(e, Event::Launched { .. })),
        "{events:?}"
    );
}

#[test]
fn what_is_written_is_saved_and_kept_through_a_death() {
    let mut world = world("hog");
    world
        .bank
        .journal
        .witness(Species::Hog, Note::Charges, None);
    world.hunter.health = 0;
    world.hunter.dead = true;
    step(&mut world, Input::NONE);
    assert_eq!(world.bank.deaths, 1);
    let saved: backwater::hunt::Bank = world.save().unwrap().read().unwrap();
    assert!(saved.journal.entry(Species::Hog, Note::Charges).is_some());
    // The dead write nothing new.
    let before = world.bank.journal.clone();
    hold(&mut world, Input::NONE, 60);
    assert_eq!(world.bank.journal, before);
}

#[test]
fn a_new_entry_shows_on_the_screen_for_a_moment() {
    let mut world = world("deer");
    hold_head(first_mut(&mut world, Species::Deer), false);
    let mut jotted = None;
    for _ in 0..steps(6.0) {
        let deer = first(&world, Species::Deer).pos;
        let input = walk_to(&world, deer);
        let events = step(&mut world, input);
        if events.iter().any(|e| matches!(e, Event::Wrote { .. })) {
            jotted = Some(world.tick);
            break;
        }
    }
    jotted.expect("an entry written");
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("jot").count() > 0);
    let wait = steps(world.tuning.journal.jot_time) + 1;
    hold(&mut world, Input::NONE, wait);
    assert!(world.jots.is_empty());
}

#[test]
fn random_input_through_prep_the_hunt_and_the_journal_never_breaks_a_rule() {
    for start in ["prep", "hunt"] {
        let batch = Batch::<backwater::World> {
            seed: 23,
            runs: 6,
            frames: 2400,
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
