//! Cover: an animal deep in the woods or the brush is hidden from the hunter
//! until he is close or it nears the patch's edge; a warning always shows; and
//! three tells give it away: a rustle, a bird flushing, and eyes at night.

mod common;

use backwater::animals::{Species, State};
use backwater::cover;
use backwater::daytime::Part;
use backwater::hunt::Bank;
use backwater::regions::Region;
use backwater::terrain::Ground;
use backwater::{Event, Tuning, World, steps, yd};
use common::*;
use engine::prelude::*;

fn middle(world: &World, col: u32, row: u32) -> Vec2 {
    world.map.cell_rect(Cell::new(col, row)).center()
}

fn drawn(world: &World) -> DrawList {
    let mut list = DrawList::new();
    world.draw(&mut list);
    list
}

fn ids(list: &DrawList, tag: &str) -> Vec<u32> {
    list.tagged(tag)
        .filter_map(|command| command.tag.map(|tag| tag.id))
        .collect()
}

/// The clearing with no animals, the hunter on the grass east of the west
/// woods, and a deer held deep in them, at column 1 of row 12, 14 yards in.
fn deer_in_the_woods() -> (World, u32) {
    let mut world = world("empty");
    world.animals.clear();
    let spot = middle(&world, 12, 12);
    put_hunter(&mut world, spot);
    let at = middle(&world, 1, 12);
    let deer = add_held(&mut world, Species::Deer, at, false);
    (world, deer)
}

#[test]
fn deep_in_the_woods_an_animal_is_out_of_sight() {
    let (world, deer) = deer_in_the_woods();
    let animal = world.animal(deer).unwrap();
    assert!(cover::depth(&world.map, animal.pos, Ground::Woods, yd(20.0)) > yd(10.0));
    assert_eq!(cover::hidden(&world, animal), 1.0);
    assert!(!cover::seen(&world, animal));
    let list = drawn(&world);
    assert!(!ids(&list, "deer").contains(&deer), "the deer is drawn");
    // The hunter's shadow alone.
    assert_eq!(list.tagged("shadow").count(), 1, "its shadow is drawn");
}

#[test]
fn at_the_woods_edge_an_animal_shows() {
    let (mut world, deer) = deer_in_the_woods();
    // Column 4 is the last of the woods: two yards in from the grass.
    let spot = middle(&world, 4, 12);
    animal_mut(&mut world, deer).pos = spot;
    let animal = world.animal(deer).unwrap();
    assert_eq!(cover::hidden(&world, animal), 0.0);
    let list = drawn(&world);
    assert!(ids(&list, "deer").contains(&deer));
    assert!(!ids(&list, "hidden").contains(&deer));
}

#[test]
fn the_hunter_close_by_sees_an_animal_deep_in_the_woods() {
    let (mut world, deer) = deer_in_the_woods();
    let at = world.animal(deer).unwrap().pos;
    let near = world.tuning.cover.woods.near;
    let band = world.tuning.cover.band;
    // Inside `near`: in plain sight.
    put_hunter(&mut world, at + vec2(yd(near - 1.0), 0.0));
    assert_eq!(cover::hidden(&world, world.animal(deer).unwrap()), 0.0);
    // Half way through the band: coming into sight, in specks.
    put_hunter(&mut world, at + vec2(yd(near + band / 2.0), 0.0));
    let hidden = cover::hidden(&world, world.animal(deer).unwrap());
    assert!(hidden > 0.2 && hidden < 0.8, "hidden {hidden}");
    let list = drawn(&world);
    assert!(ids(&list, "deer").contains(&deer));
    assert!(
        ids(&list, "hidden").contains(&deer),
        "not drawn through the leaves"
    );
    // Past the band: gone again.
    put_hunter(&mut world, at + vec2(yd(near + band + 1.0), 0.0));
    assert_eq!(cover::hidden(&world, world.animal(deer).unwrap()), 1.0);
}

#[test]
fn in_the_brush_an_animal_shows_only_in_specks_out_to_the_rim() {
    let mut world = world("empty");
    world.animals.clear();
    let brush = world.tuning.cover.brush.clone();
    let band = world.tuning.cover.band;
    // The north-east brush, its strips a cell or so wide: at the middle of a
    // cell and right at a cell's rim beside the grass, the same.
    let at = middle(&world, 44, 5);
    assert_eq!(Ground::at(&world.map, at), Ground::Brush);
    assert!(cover::depth(&world.map, at, Ground::Brush, yd(20.0)) <= yd(2.0));
    put_hunter(&mut world, at + vec2(0.0, yd(brush.near + band + 10.0)));
    let deer = add_held(&mut world, Species::Deer, at, true);
    let hidden = cover::hidden(&world, world.animal(deer).unwrap());
    assert_eq!(hidden, brush.hide);
    assert!(hidden < 1.0 && cover::seen(&world, world.animal(deer).unwrap()) == (hidden < 0.5));
    let list = drawn(&world);
    assert!(
        ids(&list, "hidden").contains(&deer),
        "not drawn through the brush"
    );
    assert!(ids(&list, "deer").contains(&deer));
    // Once he is near, all of it.
    put_hunter(&mut world, at + vec2(0.0, yd(brush.near - 1.0)));
    assert_eq!(cover::hidden(&world, world.animal(deer).unwrap()), 0.0);
}

#[test]
fn out_in_the_open_an_animal_is_never_hidden() {
    let mut world = world("empty");
    world.animals.clear();
    let spot = middle(&world, 12, 12);
    put_hunter(&mut world, spot);
    let deer = {
        let spot = middle(&world, 40, 14);
        add_held(&mut world, Species::Deer, spot, false)
    };
    assert_eq!(cover::hidden(&world, world.animal(deer).unwrap()), 0.0);
}

#[test]
fn cover_never_hides_a_warning_a_charge_or_an_animal_open_after_one() {
    let (mut world, _) = deer_in_the_woods();
    let hog = {
        let spot = middle(&world, 1, 13);
        add_held(&mut world, Species::Hog, spot, false)
    };
    for state in [
        State::SquareUp,
        State::Charge,
        State::Recover,
        State::DeathRoll,
    ] {
        animal_mut(&mut world, hog).state = state;
        assert_eq!(
            cover::hidden(&world, world.animal(hog).unwrap()),
            0.0,
            "{state:?}"
        );
    }
    animal_mut(&mut world, hog).state = State::SquareUp;
    assert!(cover::check(&world).is_ok());
    let list = drawn(&world);
    assert!(ids(&list, "hog").contains(&hog));
    assert!(ids(&list, "mark").contains(&hog), "no red ! over the hog");
    // An alert hog deep in the woods shows no mark.
    animal_mut(&mut world, hog).state = State::Alert;
    let list = drawn(&world);
    assert!(!ids(&list, "mark").contains(&hog));
}

#[test]
fn a_hidden_animal_in_flight_rustles_the_cover_and_a_still_one_now_and_then() {
    let (mut world, deer) = deer_in_the_woods();
    animal_mut(&mut world, deer).state = State::Flee;
    assert!(cover::rustling(&world, world.animal(deer).unwrap()));
    let list = drawn(&world);
    assert!(ids(&list, "rustle").contains(&deer), "no flecks");
    // The crowns over it shake: drawn a pixel off their places.
    let still = {
        let mut list = DrawList::new();
        backwater::canopy::draw(&world, Rect::new(0.0, 0.0, 640.0, 640.0), &mut list);
        list
    };
    world.tick += 3;
    let moved = {
        let mut list = DrawList::new();
        backwater::canopy::draw(&world, Rect::new(0.0, 0.0, 640.0, 640.0), &mut list);
        list
    };
    let crowns = |list: &DrawList| {
        format!(
            "{:?}",
            list.tagged("canopy")
                .map(|c| c.op.clone())
                .collect::<Vec<_>>()
        )
    };
    assert_ne!(crowns(&still), crowns(&moved), "no crown shook");
    // Standing still, it rustles in some spans and not in others, near the
    // chance in tuning, the same for the same step.
    hold_head(animal_mut(&mut world, deer), false);
    let span = steps(world.tuning.cover.rustle_time);
    let spans = 400;
    let mut rustled = 0;
    for n in 0..spans {
        world.tick = n * span;
        let animal = world.animal(deer).unwrap().clone();
        if cover::rustling(&world, &animal) {
            rustled += 1;
        }
        assert_eq!(
            cover::rustling(&world, &animal),
            cover::rustling(&world.clone(), &animal)
        );
    }
    let expected = world.tuning.cover.rustle_still * world.tuning.cover.rustle_time;
    let got = rustled as f32 / spans as f32;
    assert!(
        (got - expected).abs() < 0.05,
        "rustled {got}, about {expected}"
    );
    // Out in the open, never.
    let spot = middle(&world, 40, 14);
    animal_mut(&mut world, deer).pos = spot;
    animal_mut(&mut world, deer).state = State::Flee;
    assert!(!cover::rustling(&world, world.animal(deer).unwrap()));
}

#[test]
fn a_hidden_animal_that_notices_puts_up_a_bird_that_flies_off() {
    let (mut world, deer) = deer_in_the_woods();
    let mut events = vec![Event::Alerted { animal: deer }];
    cover::step(&mut world, 0, &mut events);
    assert_eq!(world.flushes.len(), 1);
    assert!(events.contains(&Event::Flushed { animal: deer }));
    let start = world.flushes[0].at;
    let drawn_at = |world: &World| {
        let list = drawn(world);
        let bird = list.tagged("bird").next().expect("the bird").clone();
        format!("{:?}", bird.op)
    };
    let first_at = drawn_at(&world);
    let list = drawn(&world);
    assert!(ids(&list, "bird").contains(&deer));
    // Away from the hunter, who is to the east.
    assert!(world.flushes[0].dir.x < 0.0, "toward the hunter");
    // It runs, a moment later: no second bird so soon.
    world.tick += steps(1.0);
    let mut events = vec![Event::Fled { animal: deer }];
    cover::step(&mut world, 0, &mut events);
    assert_eq!(world.flushes.len(), 1);
    // The bird flies on, and is gone after its time in the air.
    assert_ne!(drawn_at(&world), first_at, "the bird stays put");
    world.tick += steps(world.tuning.cover.flush_time + world.tuning.cover.flush_gap);
    cover::step(&mut world, 0, &mut Vec::new());
    assert!(world.flushes.is_empty());
    assert!(ids(&drawn(&world), "bird").is_empty());
    assert!(world.flushes.is_empty() || start.x > 0.0);
}

#[test]
fn an_animal_in_sight_puts_up_no_bird() {
    let (mut world, deer) = deer_in_the_woods();
    let spot = middle(&world, 4, 12);
    animal_mut(&mut world, deer).pos = spot;
    let mut events = vec![Event::Alerted { animal: deer }];
    cover::step(&mut world, 0, &mut events);
    assert!(world.flushes.is_empty());
}

#[test]
fn a_shot_puts_a_bird_up_out_of_the_woods_from_the_deer_hidden_there() {
    let (mut world, deer) = deer_in_the_woods();
    // The hunter 20 yards out on the grass fires into the air, away.
    let at = world.animal(deer).unwrap().pos + vec2(yd(24.0), 0.0);
    put_hunter(&mut world, at);
    let aim = at + vec2(yd(10.0), 0.0);
    let mut fire = face(&world, aim);
    fire.mouse_left = true;
    let mut events = step(&mut world, fire);
    let look = face(&world, aim);
    events.extend(hold(&mut world, look, steps(1.0)));
    assert!(
        events.contains(&Event::Flushed { animal: deer }),
        "no bird: {:?}",
        world.animal(deer).map(|a| a.state)
    );
}

#[test]
fn at_night_eyes_shine_out_of_the_woods() {
    let mut world = world_with("empty", |tuning| tuning.daytime.start = Part::Night);
    world.animals.clear();
    let at = middle(&world, 1, 12);
    put_hunter(&mut world, at + vec2(yd(30.0), 0.0));
    let deer = add_held(&mut world, Species::Deer, at, false);
    animal_mut(&mut world, deer).heading = 0.0;
    assert!(!cover::seen(&world, world.animal(deer).unwrap()));
    let list = drawn(&world);
    assert!(!ids(&list, "deer").contains(&deer));
    assert!(ids(&list, "eyes").contains(&deer), "no eyes in the woods");
}

#[test]
fn the_journal_writes_nothing_of_an_animal_it_cannot_see() {
    let (mut world, deer) = deer_in_the_woods();
    world.phase = backwater::hunt::Phase::Hunt;
    let before = world.bank.journal.clone();
    let mut events = vec![Event::Alerted { animal: deer }];
    backwater::journal::watch(&mut world, 0, &mut events);
    assert_eq!(world.bank.journal, before);
}

#[test]
fn a_hunt_with_animals_in_the_woods_keeps_its_rules() {
    // A minute of the hunt at each part with the cover's check each step.
    for part in [Part::Dawn, Part::Day, Part::Dusk, Part::Night] {
        let mut world = world_with("hunt", |tuning| tuning.daytime.start = part);
        hold(&mut world, Input::NONE, steps(30.0));
        assert!(cover::check(&world).is_ok());
    }
}

/// A midday hunt in a region, from a seed, with the stand's part set.
fn midday_hunt(region: Region, seed: u64, stand: f32) -> World {
    let mut tuning = Tuning {
        start: "hunt".to_string(),
        ..Tuning::default()
    };
    tuning.clearing.refill = false;
    tuning.cover.stand = stand;
    let mut bank = Bank::new(&tuning.hunt);
    bank.rep = 5000;
    bank.region = region;
    bank.daytime = Part::Day;
    World::begin(seed, tuning, bank, "hunt")
}

#[test]
fn every_region_has_stands_of_trees_deep_enough_to_hide_in() {
    for region in [Region::Shallows, Region::Bayou, Region::Blackwater] {
        let world = midday_hunt(region, 1, 0.5);
        let stands = cover::stands(&world.map, &world.tuning.cover);
        assert!(!stands.is_empty(), "{}: no stand", region.name());
        for cell in stands {
            assert_eq!(world.map.kind(cell), Some("woods"));
            let (w, h) = (world.map.width(), world.map.height());
            assert!(cell.col > 0 && cell.row > 0 && cell.col + 1 < w && cell.row + 1 < h);
        }
    }
    // The Shallows: the stand in the brush south-west of the start, and the
    // one in the west meadow, each with cells out of sight from outside.
    let world = midday_hunt(Region::Shallows, 1, 0.5);
    let stands = cover::stands(&world.map, &world.tuning.cover);
    let island = stands.iter().filter(|c| c.col < 20 && c.row > 20).count();
    let meadow = stands.iter().filter(|c| c.col > 20 && c.row < 20).count();
    assert!(
        island >= 9 && meadow >= 4,
        "island {island}, meadow {meadow}"
    );
    // The map's own edge woods are not a stand.
    assert!(!stands.contains(&Cell::new(1, 12)));
}

#[test]
fn at_midday_some_deer_lie_up_out_of_sight_in_the_trees_and_the_rest_in_the_brush() {
    let deer_on = |world: &World| -> Vec<(Ground, bool)> {
        world
            .animals
            .iter()
            .filter(|a| a.species == Species::Deer)
            .map(|a| (Ground::at(&world.map, a.pos), cover::seen(world, a)))
            .collect()
    };
    let (mut trees, mut brush) = (0, 0);
    for seed in 1..=12 {
        let world = midday_hunt(Region::Shallows, seed, 0.5);
        for (ground, seen) in deer_on(&world) {
            match ground {
                Ground::Woods => {
                    trees += 1;
                    assert!(!seen, "a deer bedded in a stand shows");
                }
                Ground::Brush => brush += 1,
                other => panic!("a bedded deer on {other:?}"),
            }
        }
    }
    assert!(
        trees > 0 && brush > 0,
        "{trees} in the trees, {brush} in the brush"
    );
    // None in the trees with `stand` 0, all with 1.
    for seed in 1..=4 {
        let world = midday_hunt(Region::Shallows, seed, 0.0);
        assert!(deer_on(&world).iter().all(|(g, _)| *g == Ground::Brush));
        let world = midday_hunt(Region::Shallows, seed, 1.0);
        assert!(deer_on(&world).iter().all(|(g, _)| *g == Ground::Woods));
    }
}

#[test]
fn a_deer_bedded_in_a_stand_stays_put_and_runs_out_of_it_from_a_shot() {
    let mut world = midday_hunt(Region::Shallows, 2, 1.0);
    let deer: Vec<(u32, Vec2)> = world
        .animals
        .iter()
        .filter(|a| a.species == Species::Deer)
        .map(|a| (a.id, a.pos))
        .collect();
    assert!(!deer.is_empty());
    hold(&mut world, Input::NONE, steps(30.0));
    for (id, at) in &deer {
        let animal = world.animal(*id).unwrap();
        assert!(animal.pos.distance(*at) < yd(1.0), "a bedded deer wandered");
    }
    // A shot from the launch: each puts up a bird and runs.
    let aim = world.hunter.pos() + vec2(0.0, -yd(5.0));
    let mut fire = face(&world, aim);
    fire.mouse_left = true;
    let mut events = step(&mut world, fire);
    let look = face(&world, aim);
    events.extend(hold(&mut world, look, steps(2.0)));
    for (id, at) in &deer {
        let animal = world.animal(*id);
        let gone = animal.is_none_or(|a| a.pos.distance(*at) > yd(3.0));
        assert!(gone, "deer {id} stayed put after the shot");
    }
    assert!(
        events.iter().any(|e| matches!(e, Event::Flushed { .. })),
        "no bird out of the trees"
    );
}
