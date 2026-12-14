//! The animals' voices and the background: a warning has one voice every time,
//! from where the animal stands; other voices not twice from one animal in a
//! moment; a grazing hog grunts now and then and a deer never does; and the
//! background plays the part of the day's clips.

mod common;

use backwater::animals::{Species, State};
use backwater::{Event, World, daytime, voices};
use common::*;
use engine::prelude::*;

/// The voices of `events` as the system gives them, with the world's tick on.
fn voiced(world: &mut World, events: Vec<Event>) -> Vec<(&'static str, f32, f32)> {
    let mut events = events;
    let first = 0;
    world.tick += 1;
    voices::step(world, first, &mut events);
    events
        .iter()
        .filter_map(|event| match *event {
            Event::Voice { sound, x, y } => Some((sound, x, y)),
            _ => None,
        })
        .collect()
}

/// A world with a background that never comes, so only the voices sound.
fn quiet(start: &str) -> World {
    world_with(start, |tuning| {
        tuning.voices.ambient_gap = [1000.0, 1000.0];
        tuning.voices.hog_idle = 1.0e6;
        tuning.voices.gator_idle = 1.0e6;
    })
}

#[test]
fn a_hog_squaring_up_squeals_from_where_it_stands_every_time() {
    let mut world = quiet("hog");
    world.voices.next_ambient = u32::MAX;
    let hog = first(&world, Species::Hog);
    let (id, pos) = (hog.id, hog.pos);
    for _ in 0..2 {
        let heard = voiced(&mut world, vec![Event::SquaredUp { animal: id }]);
        assert_eq!(heard, vec![("hog_squeal", pos.x, pos.y)]);
    }
    assert_eq!(
        World::sound(&Event::Voice {
            sound: "hog_squeal",
            x: pos.x,
            y: pos.y
        }),
        Some("hog_squeal")
    );
    assert_eq!(
        World::sound_at(&Event::Voice {
            sound: "hog_squeal",
            x: pos.x,
            y: pos.y
        }),
        Some((pos.x, pos.y))
    );
}

#[test]
fn a_voice_that_is_no_warning_is_not_given_twice_in_a_moment() {
    let mut world = quiet("hog");
    world.voices.next_ambient = u32::MAX;
    let id = first(&world, Species::Hog).id;
    let alerted = || vec![Event::Alerted { animal: id }];
    assert_eq!(voiced(&mut world, alerted()).len(), 1, "the grunt");
    assert!(
        voiced(&mut world, alerted()).is_empty(),
        "not again at once"
    );
    world.tick += backwater::steps(world.tuning.voices.again);
    assert_eq!(voiced(&mut world, alerted()).len(), 1, "again later");
}

#[test]
fn each_animal_has_its_own_voice_and_the_rabbit_none() {
    let mut world = quiet("clearing");
    world.voices.next_ambient = u32::MAX;
    let at = world.hunter.pos() + vec2(200.0, 0.0);
    let deer = add_held(&mut world, Species::Deer, at, false);
    let rabbit = add_held(&mut world, Species::Rabbit, at, false);
    let gator = add_held(&mut world, Species::Gator, at, false);
    let snake = add_held(&mut world, Species::Cottonmouth, at, false);
    let turtle = add_held(&mut world, Species::Turtle, at, false);
    let name = |heard: Vec<(&'static str, f32, f32)>| heard.first().map(|h| h.0);
    assert_eq!(
        name(voiced(&mut world, vec![Event::Fled { animal: deer }])),
        Some("deer_alarm")
    );
    assert!(voiced(&mut world, vec![Event::Fled { animal: rabbit }]).is_empty());
    assert_eq!(
        name(voiced(&mut world, vec![Event::SquaredUp { animal: gator }])),
        Some("gator_hiss")
    );
    assert_eq!(
        name(voiced(&mut world, vec![Event::Charged { animal: gator }])),
        Some(voices::GATOR_BELLOWS[0]),
        "the lunge always sounds, hiss or no hiss before it"
    );
    for animal in [snake, turtle] {
        assert_eq!(
            name(voiced(&mut world, vec![Event::SquaredUp { animal }])),
            Some("snake_hiss")
        );
    }
    assert_eq!(
        name(voiced(&mut world, vec![Event::Flushed { animal: rabbit }])),
        Some("bird_flush")
    );
}

#[test]
fn a_grazing_hog_grunts_now_and_then_and_a_dead_one_never() {
    let mut world = world_with("hog", |tuning| {
        tuning.voices.hog_idle = 0.5;
        tuning.voices.ambient_gap = [1000.0, 1000.0];
    });
    world.voices.next_ambient = u32::MAX;
    let hog = first(&world, Species::Hog);
    let (id, pos) = (hog.id, hog.pos);
    assert_eq!(hog.state, State::Graze);
    // Ten seconds: a grunt about every half second, none within `again` of
    // the last.
    let mut grunts = Vec::new();
    for _ in 0..600 {
        grunts.extend(voiced(&mut world, Vec::new()));
    }
    assert!(grunts.len() >= 3, "{grunts:?}");
    for (sound, x, y) in &grunts {
        assert!(voices::HOG_GRUNTS.contains(sound), "{sound}");
        assert_eq!((*x, *y), (pos.x, pos.y));
    }

    animal_mut(&mut world, id).state = State::Dead;
    for _ in 0..120 {
        assert!(voiced(&mut world, Vec::new()).is_empty());
    }
}

#[test]
fn the_background_plays_the_part_of_the_day_s_clips() {
    let mut world = world("hunt");
    let mut heard = Vec::new();
    for _ in 0..backwater::steps(30.0) {
        for event in step(&mut world, Input::NONE) {
            if let Event::Ambient { sound } = event {
                heard.push((sound, daytime::part(&world)));
            }
        }
    }
    assert!(heard.len() >= 2, "{heard:?}");
    for (sound, part) in &heard {
        assert!(
            voices::ambient(*part).contains(sound),
            "{sound} at {part:?}"
        );
        assert_eq!(World::sound_at(&Event::Ambient { sound }), None);
    }
}

#[test]
fn the_call_is_heard_where_it_is_thrown() {
    let event = Event::Called { x: 40.0, y: 50.0 };
    assert_eq!(World::sound(&event), Some("game_call"));
    assert_eq!(World::sound_at(&event), Some((40.0, 50.0)));
}
