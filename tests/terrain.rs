//! The ground: each kind sets how loud a step or a roll is on it and how fast
//! the hunter goes over it, and a step, a roll or a run in water is a splash
//! (design, "Terrain", M2).

mod common;

use backwater::noise::NoiseKind;
use backwater::terrain::{self, Ground};
use backwater::{Event, yd};
use common::*;
use engine::prelude::*;

fn middle(world: &backwater::World, col: u32, row: u32) -> Vec2 {
    world.map.cell_rect(Cell::new(col, row)).center()
}

#[test]
fn the_clearing_has_each_kind_of_ground() {
    let world = world("empty");
    for (col, row, ground) in [
        (20, 5, Ground::Grass),
        (0, 0, Ground::Woods),
        (37, 9, Ground::Trail),
        (46, 5, Ground::Brush),
        (40, 22, Ground::Shallows),
        (48, 26, Ground::Water),
        (33, 32, Ground::Mud),
        (38, 24, Ground::Boardwalk),
    ] {
        assert_eq!(
            Ground::at(&world.map, middle(&world, col, row)),
            ground,
            "cell {col},{row}"
        );
    }
}

#[test]
fn a_step_is_as_loud_as_its_ground_makes_it_and_a_wet_one_is_a_splash() {
    let world = world("empty");
    let tuning = &world.tuning.terrain;
    let at = |col, row, kind| {
        terrain::noise_at(&world.map, tuning, middle(&world, col, row), 10.0, kind)
    };
    assert_eq!(at(20, 5, NoiseKind::Step), (10.0, NoiseKind::Step));
    assert_eq!(
        at(46, 5, NoiseKind::Step),
        (10.0 * tuning.brush.noise, NoiseKind::Step)
    );
    assert_eq!(
        at(33, 32, NoiseKind::Step),
        (10.0 * tuning.mud.noise, NoiseKind::Step)
    );
    assert_eq!(
        at(40, 22, NoiseKind::Roll),
        (10.0 * tuning.shallows.noise, NoiseKind::Splash)
    );
    // A shot is a shot wherever it is fired from.
    assert_eq!(at(40, 22, NoiseKind::Shot), (10.0, NoiseKind::Shot));
    assert!(tuning.brush.noise > 1.0 && tuning.trail.noise < 1.0);
}

#[test]
fn mud_slows_the_hunter_and_the_boardwalk_speeds_them() {
    let walked = |col, row| {
        let mut world = world("empty");
        world.hunter.place(middle(&world, col, row));
        let start = world.hunter.pos();
        hold(
            &mut world,
            Input {
                right: true,
                ..Input::NONE
            },
            30,
        );
        (world.hunter.pos().x - start.x) / yd(1.0)
    };
    let tuning = backwater::Tuning::default();
    let grass = walked(10, 32);
    let mud = walked(31, 32);
    let boardwalk = walked(36, 24);
    assert!((grass - tuning.hunter.walk * 0.5).abs() < 0.3, "{grass}");
    assert!(
        (mud - grass * tuning.terrain.mud.speed).abs() < 0.3,
        "{mud}"
    );
    assert!(
        (boardwalk - grass * tuning.terrain.boardwalk.speed).abs() < 0.3,
        "{boardwalk}"
    );
}

#[test]
fn a_roll_in_the_shallows_splashes_and_is_louder_than_on_grass() {
    let roll = |col, row| {
        let mut world = world("empty");
        world.hunter.place(middle(&world, col, row));
        let mut events = hold(
            &mut world,
            Input {
                left: true,
                a: true,
                ..Input::NONE
            },
            3,
        );
        events.extend(step(
            &mut world,
            Input {
                left: true,
                ..Input::NONE
            },
        ));
        let noise = world
            .noises
            .list
            .iter()
            .find(|noise| matches!(noise.kind, NoiseKind::Roll | NoiseKind::Splash))
            .map(|noise| (noise.kind, noise.loudness));
        let splashed = events.iter().any(|e| matches!(e, Event::Splashed { .. }));
        (noise, splashed)
    };
    let tuning = backwater::Tuning::default();
    let loud = tuning.hunter.noise_roll;
    assert_eq!(roll(20, 5), (Some((NoiseKind::Roll, loud)), false));
    assert_eq!(
        roll(41, 25),
        (
            Some((NoiseKind::Splash, loud * tuning.terrain.shallows.noise)),
            true
        )
    );
}

#[test]
fn near_water_reaches_only_its_yards_from_the_pond() {
    let world = world("empty");
    // The grass two cells west of the shallows of row 22.
    let bank = middle(&world, 35, 22);
    assert!(terrain::near_water(&world.map, bank, 9.0));
    assert!(!terrain::near_water(&world.map, bank, 4.0));
    assert!(!terrain::near_water(
        &world.map,
        middle(&world, 20, 5),
        10.0
    ));
}

#[test]
fn the_water_shines_only_on_water_and_the_same_on_every_run() {
    // Art pass: glints come and go on the water and the shallows, drawn from
    // the cell and the step alone, so a replay draws them the same.
    let world = world("empty");
    let view = world.map_rect();
    let mut seen = 0;
    for tick in (0..600).step_by(7) {
        let mut a = DrawList::new();
        let mut b = DrawList::new();
        terrain::draw_shine(&world.map, view, tick, &mut a);
        terrain::draw_shine(&world.map, view, tick, &mut b);
        assert_eq!(a.commands(), b.commands());
        for command in a.tagged("shine") {
            let Op::Rect { rect, .. } = command.op else {
                panic!("a glint is a rect: {command:?}");
            };
            let at = rect.center();
            assert!(Ground::at(&world.map, at).wet(), "a glint at {at:?}");
            seen += 1;
        }
    }
    assert!(seen > 0, "the water shines");
}
