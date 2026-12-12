//! Under the trees: the hunter walks in under the woods' edge at the canopy's
//! slower pace and stops at the thick woods, the crowns round him thin in a
//! ring while he is under them, a shot from under the trees flies out of them,
//! a hog's charge runs on in under them, and his lamp still lights the way out
//! at night (design, "Terrain").

mod common;

use backwater::canopy;
use backwater::daytime::Part;
use backwater::terrain::Ground;
use backwater::{World, steps, yd};
use common::*;
use engine::prelude::*;

fn middle(world: &World, col: u32, row: u32) -> Vec2 {
    world.map.cell_rect(Cell::new(col, row)).center()
}

fn west() -> Input {
    Input {
        left: true,
        ..Input::NONE
    }
}

fn down() -> Input {
    Input {
        down: true,
        ..Input::NONE
    }
}

#[test]
fn the_woods_edge_is_canopy_and_deeper_in_they_are_thick() {
    let world = world("empty");
    let tuning = &world.tuning.terrain.canopy;
    // The clearing's west woods, row 12: woods to column 4, grass from 5.
    for col in [2, 3, 4] {
        let at = middle(&world, col, 12);
        assert!(canopy::canopy_at(&world.map, tuning, at), "column {col}");
        assert!(!canopy::thick_at(&world.map, tuning, at), "column {col}");
    }
    for col in [0, 1] {
        let at = middle(&world, col, 12);
        assert!(canopy::thick_at(&world.map, tuning, at), "column {col}");
    }
    // The stand of trees in the brush south-west of the start is canopy round
    // its rim and thick at its heart.
    for (col, row) in [(13, 24), (16, 27), (17, 25)] {
        assert!(canopy::canopy_at(
            &world.map,
            tuning,
            middle(&world, col, row)
        ));
    }
    assert!(canopy::thick_at(&world.map, tuning, middle(&world, 15, 25)));
    // Open ground is neither.
    let grass = middle(&world, 20, 12);
    assert!(!canopy::canopy_at(&world.map, tuning, grass));
    assert!(!canopy::thick_at(&world.map, tuning, grass));
}

#[test]
fn the_hunter_walks_in_under_the_trees_and_stops_at_the_thick_woods() {
    let mut world = world("empty");
    let at = middle(&world, 7, 12);
    put_hunter(&mut world, at);
    hold(&mut world, west(), steps(6.0));
    let pos = world.hunter.pos();
    let tuning = &world.tuning.terrain.canopy;
    assert!(canopy::under(&world.map, pos), "under the trees at {pos:?}");
    assert!(canopy::canopy_at(&world.map, tuning, pos));
    // He stands against the thick woods: column 1 ends at 32 pixels.
    let (x, _) = world.map.at();
    let left = world.hunter.body.rect().x - x as f32;
    assert!((32.0..36.0).contains(&left), "his left side at {left}");
    // And walks back out.
    hold(
        &mut world,
        Input {
            right: true,
            ..Input::NONE
        },
        steps(3.0),
    );
    assert_eq!(Ground::at(&world.map, world.hunter.pos()), Ground::Grass);
}

#[test]
fn under_the_trees_he_goes_at_the_canopys_part_of_his_speed() {
    let mut world = world("empty");
    let n = 30;
    // Down a column of woods, all canopy, then down open grass.
    let at = middle(&world, 3, 10);
    put_hunter(&mut world, at);
    let from = world.hunter.pos();
    hold(&mut world, down(), n);
    let under = world.hunter.pos().y - from.y;
    assert!(canopy::under(&world.map, world.hunter.pos()));
    let at = middle(&world, 20, 10);
    put_hunter(&mut world, at);
    let from = world.hunter.pos();
    hold(&mut world, down(), n);
    let open = world.hunter.pos().y - from.y;
    let speed = world.tuning.terrain.canopy.speed;
    assert!(open > 0.0 && under > 0.0);
    assert!(
        (under / open - speed).abs() < 0.05,
        "{under} under the trees, {open} in the open, want {speed} of it"
    );
}

#[test]
fn the_ring_opens_over_him_under_the_trees_and_closes_when_he_is_out() {
    let mut world = world("empty");
    assert!(canopy::ring(&world).is_none());
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("canopy_ring").count(), 0);
    assert!(list.tagged("canopy").count() > 0, "crowns drawn");

    let at = middle(&world, 15, 26);
    put_hunter(&mut world, at);
    let fade = steps(world.tuning.terrain.canopy.fade);
    step(&mut world, Input::NONE);
    let (_, open) = canopy::ring(&world).expect("the ring opens");
    assert!(open > 0.0 && open < 1.0, "opening: {open}");
    hold(&mut world, Input::NONE, fade);
    let (at, open) = canopy::ring(&world).unwrap();
    assert_eq!(open, 1.0);
    assert_eq!(at, world.hunter.pos());
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(
        list.tagged("canopy_ring").count() > 0,
        "crowns thinned over him"
    );

    let at = middle(&world, 20, 12);
    put_hunter(&mut world, at);
    hold(&mut world, Input::NONE, fade + 1);
    assert!(canopy::ring(&world).is_none(), "closed out in the open");
}

#[test]
fn the_ring_drops_the_most_leaves_over_him_and_none_past_its_edge() {
    let world = world("empty");
    let tuning = &world.tuning.terrain.canopy;
    let radius = yd(tuning.ring);
    assert_eq!(canopy::dropped(tuning, 1.0, 0.0), tuning.see);
    assert_eq!(canopy::dropped(tuning, 0.5, 0.0), tuning.see * 0.5);
    let mut last = f32::MAX;
    for i in 0..=10 {
        let t = canopy::dropped(tuning, 1.0, radius * i as f32 / 10.0);
        assert!(t <= last && (0.0..=1.0).contains(&t));
        last = t;
    }
    assert_eq!(canopy::dropped(tuning, 1.0, radius), 0.0);
    assert_eq!(canopy::dropped(tuning, 1.0, radius * 2.0), 0.0);
    assert_eq!(canopy::dropped(tuning, 0.0, 0.0), 0.0);
}

#[test]
fn the_crowns_stand_still_on_the_woods() {
    let world = world("empty");
    let rect = world.map_rect();
    let crowns = canopy::crowns(&world.map, rect);
    assert_eq!(crowns, canopy::crowns(&world.map, rect));
    assert!(crowns.len() > 500, "{} crowns", crowns.len());
    for crown in &crowns {
        assert_eq!(Ground::at(&world.map, crown.at), Ground::Woods);
        assert!(crown.frame < canopy::FRAMES);
    }
    // A part of the map draws the same crowns as the whole has there.
    let part = Rect::new(rect.x + 10.0, rect.y + 100.0, 100.0, 150.0);
    let some = canopy::crowns(&world.map, part);
    assert!(!some.is_empty());
    for crown in &some {
        assert!(crowns.contains(crown));
    }
}

#[test]
fn a_shot_from_under_the_trees_flies_out_and_the_thick_woods_stop_it() {
    let world = world("empty");
    let tuning = &world.tuning.terrain.canopy;
    let area = world.map_rect();
    let from = middle(&world, 3, 12);
    let range = yd(world.tuning.rifle.range);
    // East, out over the open ground.
    let east = canopy::flight(&world.map, area, tuning, from, vec2(1.0, 0.0), range);
    assert!(east > yd(40.0), "{east} px east");
    // West, into the thick woods, within a cell or so.
    let west = canopy::flight(&world.map, area, tuning, from, vec2(-1.0, 0.0), range);
    assert!(west < 40.0, "{west} px west");
    // Into the trees from the open, the woods stop it at their edge.
    let open = middle(&world, 9, 12);
    let into = canopy::flight(&world.map, area, tuning, open, vec2(-1.0, 0.0), range);
    // Column 9 to the trees at column 4 is four and a half cells, 72 pixels.
    assert!((70.0..80.0).contains(&into), "{into} px into the trees");
    // A spear's throw the same.
    assert!(!canopy::stops(
        &world.map,
        tuning,
        from,
        middle(&world, 6, 12)
    ));
    assert!(canopy::stops(
        &world.map,
        tuning,
        open,
        middle(&world, 4, 12)
    ));
}

#[test]
fn at_night_his_lamp_lights_the_way_out_from_under_the_trees() {
    let mut world = world_with("empty", |t| t.daytime.start = Part::Night);
    let at = middle(&world, 3, 12);
    put_hunter(&mut world, at);
    let shade = canopy::shade(&world, yd(20.0)).expect("a shade map under the trees");
    assert!(
        !shade.is_solid(Cell::new(3, 12)),
        "his own cell lets the light out"
    );
    assert!(
        shade.is_solid(Cell::new(1, 12)),
        "the thick woods still cast shadows"
    );
    let at = middle(&world, 20, 12);
    put_hunter(&mut world, at);
    assert!(canopy::shade(&world, yd(20.0)).is_none());
}

#[test]
fn walking_the_woods_edge_never_breaks_the_per_step_checks() {
    let mut world = world("clearing");
    let at = middle(&world, 6, 14);
    put_hunter(&mut world, at);
    // A wander along and into the west woods, the checks run each step.
    let ways = [
        west(),
        down(),
        Input {
            up: true,
            left: true,
            ..Input::NONE
        },
        Input {
            right: true,
            down: true,
            ..Input::NONE
        },
        Input {
            up: true,
            ..Input::NONE
        },
    ];
    for i in 0..steps(30.0) {
        step(&mut world, ways[(i / 37) as usize % ways.len()]);
        assert!(!canopy::thick_at(
            &world.map,
            &world.tuning.terrain.canopy,
            world.hunter.pos()
        ));
    }
}

#[test]
fn a_hogs_charge_runs_on_in_under_the_trees_to_the_hunter() {
    use backwater::Event;
    use backwater::animals::{Species, State};
    let mut world = world_with("hog", |t| t.hunter.health = 99);
    let at = middle(&world, 3, 12);
    put_hunter(&mut world, at);
    first_mut(&mut world, Species::Hog).pos = middle(&world, 9, 12);
    let tuning = world.tuning.terrain.canopy.clone();
    let mut hurt = false;
    for _ in 0..steps(20.0) {
        let events = step(&mut world, Input::NONE);
        hurt |= events.iter().any(|e| matches!(e, Event::Hurt { .. }));
        let hog = first(&world, Species::Hog);
        if hog.state == State::Recover && hog.stunned {
            // Stunned only with the thick woods just ahead.
            let ahead = hog.pos + hog.charge_dir * 12.0;
            assert!(
                canopy::thick_at(&world.map, &tuning, ahead),
                "stunned at {:?} with no thick woods ahead",
                hog.pos
            );
        }
    }
    assert!(hurt, "the charge reaches the hunter under the trees");
}
