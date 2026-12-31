//! The menu Esc opens (`menu.rs`, the engine's A201): the signpost at the
//! landing, with the bank and the part of the day on its board.

mod common;

use backwater::daytime::Part;
use backwater::hunt::Phase;
use backwater::{World, menu};
use engine::assets::Assets;
use engine::prelude::*;

/// A title, and a note under the board with whether it warns.
type Says = (&'static str, Option<(&'static str, bool)>);

const SAYS: [Says; 4] = [
    ("Paused", None),
    ("Settings", Some(("Unsaved play is lost", true))),
    ("Paused by player 2 of 8", Some(("Saved", false))),
    ("The match goes on", None),
];

fn drawn(world: &World, view: &MenuView) -> DrawList {
    let mut d = DrawList::new();
    world.draw_menu(0, view, &mut d);
    d
}

fn rows(count: usize, says: Says) -> MenuView {
    let words = (0..count)
        .map(|row| match row {
            1 => ("Effects".to_string(), Some("off".to_string())),
            2 => ("Sound".to_string(), Some("100%".to_string())),
            _ => ("Quit to title".to_string(), None),
        })
        .collect();
    let note = says.1.map(|(note, warns)| (note.to_string(), warns));
    menu_view(&World::MENU.rows.unwrap(), says.0, words, count - 1, note)
}

/// Every word drawn and the box its letters fill. A word's shadow is the same
/// word a little down and right of it.
fn words(d: &DrawList) -> Vec<(String, Rect)> {
    d.commands()
        .iter()
        .filter_map(|command| match &command.op {
            Op::Text {
                pos, text, scale, ..
            } => {
                let scale = *scale as f32;
                let wide = (text.len() as f32 * 8.0 - 1.0) * scale;
                Some((text.clone(), Rect::new(pos.x, pos.y, wide, 7.0 * scale)))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn every_word_has_its_board_with_any_number_of_rows() {
    // The scenario of nothing, so the only words are the menu's.
    let mut world = common::world("empty");
    world.bank.cash = 123_456;
    world.bank.rep = 99_999;
    for count in 1..=8 {
        for says in SAYS {
            let view = rows(count, says);
            let d = drawn(&world, &view);
            d.check_vectors().unwrap();
            let all = words(&d);
            for (text, at) in &all {
                let on = [menu::TITLE, menu::BOARD, menu::PAPER]
                    .iter()
                    .any(|r| r.contains_rect(*at))
                    || view.rows.iter().any(|row| {
                        let [x, y, w, h] = row.at;
                        Rect::new(x, y, w, h).contains_rect(*at)
                    });
                assert!(on, "{count} rows, {}: `{text}` at {at:?}", says.0);
                for (other, beside) in &all {
                    let same = text == other && (at.x - beside.x).abs() < 4.0;
                    assert!(same || !at.overlaps(*beside), "`{text}` is over `{other}`");
                }
            }
            let all: Vec<&str> = all.iter().map(|(text, _)| text.as_str()).collect();
            let all = all.join(" ");
            assert!(count < 2 || all.contains("EFFECTS") && all.contains("< OFF >"));
            assert!(says.1.is_none_or(|(note, _)| all.contains(note)));
            // Each word of a title over two lines is there.
            for word in says.0.to_uppercase().split(' ') {
                assert!(all.contains(word), "{word} is not in {all}");
            }
        }
    }
}

#[test]
fn the_board_is_the_banks_and_the_days_own() {
    let mut world = common::world("hunt");
    world.bank.rep = 12;
    world.bank.cash = 340;
    world.bank.hunts = 9;
    assert_eq!(world.phase, Phase::Hunt);
    let values = |world: &World| menu::board(world).map(|(_, value)| value);
    assert_eq!(values(&world), ["12", "$340", "9", "DAWN"]);

    // The light moves on with the hunt, as the light itself does.
    world.daytime = Part::Dusk;
    assert_eq!(values(&world)[3], "DUSK");
    world.tick = backwater::steps(world.tuning.daytime.part_time);
    assert_eq!(values(&world)[3], "NIGHT");
}

/// The swamp behind the post is the hunt's, without its readouts, in a hunt,
/// at prep and back at the launch.
#[test]
fn the_swamp_is_behind_it_without_the_readouts() {
    for start in ["prep", "hunt"] {
        let world = common::world(start);
        let view = menu_of(&world, 0, false).unwrap();
        let d = drawn(&world, &view);
        for readout in ["health", "stamina", "rep", "cash", "prep", "bank", "home"] {
            assert_eq!(d.tagged(readout).count(), 0, "{start}: {readout}");
        }
        let has = |d: &DrawList| {
            (d.commands().iter()).any(|command| matches!(command.op, Op::Tiles { .. }))
        };
        assert!(has(&d), "{start} has no ground");
    }
}

/// The menu with eight rows and a warning, written to `out/menu_8.png`.
#[test]
#[ignore]
fn menu_shot() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out");
    std::fs::create_dir_all(&dir).expect("out");
    let world = common::world("hunt");
    for (name, count, says) in [("menu_8", 8, SAYS[1]), ("menu_5", 5, SAYS[2])] {
        let d = drawn(&world, &rows(count, says));
        let assets = Assets::of::<World>().unwrap();
        rasterize_at(&d, assets, World::CANVAS_SIZE, Overlay::Off)
            .to_image()
            .write_png(dir.join(format!("{name}.png")), 2)
            .expect("a png");
    }
}
