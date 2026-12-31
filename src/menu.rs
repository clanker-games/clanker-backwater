//! The menu Esc opens (the engine's A201), as the owner picked it on
//! 2026-12-31: the signpost at the landing. The rows are the planks nailed to
//! it, one pointing each way, the bank and the part of the day hang from its
//! arm, and the swamp is behind it without the hunt's readouts.

use engine::prelude::*;

use crate::hud::{CREAM, INK, YELLOW, say};
use crate::{World, daytime};

// The palette's colors the post is made of (assets/palette.txt).
const BARK_DARK: Color = Color::hex(0x36262a);
const BARK: Color = Color::hex(0x5c3f2f);
const BARK_LIGHT: Color = Color::hex(0x85603f);
const DIRT_LIGHT: Color = Color::hex(0xa08257);
const YELLOW_DARK: Color = Color::hex(0xb07a2a);
const RED_DARK: Color = Color::hex(0x5e1f2e);
const STONE_DARK: Color = Color::hex(0x45475a);
const STONE_LIGHT: Color = Color::hex(0x9a9ba3);
const WATER_DEEP: Color = Color::hex(0x1e3658);
const WATER: Color = Color::hex(0x2f5e86);
const WATER_LIGHT: Color = Color::hex(0x5289b0);
const GRASS: Color = Color::hex(0x4a7840);
const GRASS_LIGHT: Color = Color::hex(0x6f9a4e);
const PINE_LIGHT: Color = Color::hex(0x3a6b51);

/// The wood's colors, for the title screen and the controls, and where the
/// planks are.
pub const LOOK: MenuLook = MenuLook {
    font: MenuFont::Pixel,
    back: 0x5c3f2f,
    row: 0x36262a,
    chosen: 0x85603f,
    edge: 0xe8b83f,
    ink: 0xf2efe0,
    dim: 0xf2c49b,
    warn: 0xe8b83f,
    rows: Some(MenuRows {
        at: (152.0, 88.0),
        wide: 336.0,
        pitch: 56.0,
        gap: 4.0,
        foot: 316.0,
    }),
};

/// A plank's length without its point, how far the point goes, and the most
/// it is high.
const LONG: f32 = 270.0;
const POINT: f32 = 20.0;
const HIGH: f32 = 44.0;
/// How far each plank's right end hangs under its left, round.
const SLANTS: [f32; 4] = [-2.0, 0.0, 3.0, -1.0];

/// The post, and where the water comes up it.
const POST: Rect = Rect::new(296.0, 14.0, 46.0, 322.0);
const SHORE: f32 = 316.0;
/// The room for the title, left of the post.
pub const TITLE: Rect = Rect::new(12.0, 34.0, 276.0, 42.0);
/// The board the numbers are on, and the paper under it for a note.
pub const BOARD: Rect = Rect::new(510.0, 80.0, 120.0, 108.0);
pub const PAPER: Rect = Rect::new(500.0, 200.0, 132.0, 38.0);

/// What the board says: the bank as it stands, and the part of the day.
pub fn board(world: &World) -> [(&'static str, String); 4] {
    let bank = &world.bank;
    [
        ("REP", bank.rep.to_string()),
        ("CASH", format!("${}", bank.cash)),
        ("HUNTS", bank.hunts.to_string()),
        ("LIGHT", daytime::part(world).name().to_string()),
    ]
}

/// A whole number from 0 to `below`, the same each frame, for where the `n`th
/// of a kind of mark is.
fn spot(kind: u32, n: u32, below: u32) -> f32 {
    let mut h = kind.wrapping_mul(0x9E37_79B1) ^ n.wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) % below.max(1)) as f32
}

/// `text` in lines of at most `room` letters, broken between its words.
fn lines(text: &str, room: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split(' ') {
        let line = lines.last_mut().expect("there is always a line");
        if line.is_empty() {
            line.push_str(word);
        } else if line.len() + 1 + word.len() <= room {
            line.push(' ');
            line.push_str(word);
        } else {
            lines.push(word.to_string());
        }
    }
    lines
}

fn water(d: &mut DrawList) {
    d.rect(Rect::new(0.0, SHORE, 640.0, 360.0 - SHORE), WATER_DEEP);
    d.rect(Rect::new(0.0, SHORE, 640.0, 2.0), WATER);
    for n in 0..60 {
        let at = vec2(spot(1, n, 640), SHORE + 4.0 + spot(2, n, 38));
        let color = if n % 4 == 0 { WATER_LIGHT } else { WATER };
        d.rect(Rect::new(at.x, at.y, 6.0 + spot(3, n, 20), 1.0), color);
    }
}

fn post(d: &mut DrawList) {
    let Rect { x, y, w, h } = POST;
    let cap = [(3.0, 2.0), (43.0, 2.0), (38.0, -6.0), (10.0, -6.0)];
    d.polygon(&cap.map(|(dx, dy)| vec2(x + dx, y + dy)), DIRT_LIGHT);
    d.rect(POST, INK);
    d.rect(Rect::new(x + 3.0, y + 2.0, w - 6.0, h - 4.0), BARK);
    d.rect(Rect::new(x + 6.0, y + 2.0, 8.0, h - 4.0), BARK_LIGHT);
    d.rect(Rect::new(x + 34.0, y + 2.0, 9.0, h - 4.0), BARK_DARK);
    for n in 0..40 {
        let at = vec2(x + 6.0 + spot(4, n, 32), y + 6.0 + spot(5, n, 300));
        d.rect(Rect::new(at.x, at.y, 2.0, 5.0 + spot(6, n, 11)), BARK_DARK);
    }
    d.rect(Rect::new(x - 16.0, 330.0, 78.0, 3.0), WATER_LIGHT);
    d.rect(Rect::new(x - 26.0, 336.0, 98.0, 2.0), WATER);
}

/// The moss at the post's foot, the reeds on both shores and what swims.
fn shore(d: &mut DrawList) {
    for (k, x) in [286.0, 300.0, 318.0, 334.0, 346.0].into_iter().enumerate() {
        for n in 0..5 {
            let n = k as u32 * 5 + n;
            let color = if n.is_multiple_of(2) {
                GRASS
            } else {
                PINE_LIGHT
            };
            let at = vec2(x - 5.0 + spot(7, n, 11), 306.0 + spot(8, n, 24));
            d.rect(Rect::new(at.x, at.y, 3.0, 6.0 + spot(9, n, 10)), color);
        }
    }
    let left = (0..17).map(|n| 20.0 + n as f32 * 9.0);
    let right = (0..20).map(|n| 470.0 + n as f32 * 8.0);
    for (n, x) in left.chain(right).enumerate() {
        let n = n as u32;
        let high = 20.0 + spot(10, n, 40);
        let tip = vec2(x - 6.0 + spot(11, n, 13), 340.0 - high);
        let color = if n.is_multiple_of(2) {
            GRASS
        } else {
            GRASS_LIGHT
        };
        d.stroke(&[vec2(x, 340.0), tip], 2.0, color);
        if high > 44.0 {
            d.rect(Rect::new(tip.x - 2.0, tip.y - 9.0, 5.0, 12.0), BARK);
        }
    }
    d.sprite("turtle", vec2(564.0, 326.0));
    d.sprite("lily", vec2(404.0, 338.0));
    d.sprite("lily", vec2(214.0, 346.0));
}

/// A row: a plank with its point right for an even one and left for an odd
/// one, its words, and what it is set to.
fn plank(d: &mut DrawList, index: usize, row: &MenuRow) {
    let [left, top, _, room] = row.at;
    let h = room.min(HIGH);
    let y = top + ((room - h) / 2.0).floor();
    let right = index.is_multiple_of(2);
    let x = left + POINT + if right { 26.0 } else { 0.0 };
    let slant = if row.chosen { -3.0 } else { SLANTS[index % 4] };
    let slant = (slant * h / HIGH).round();
    let (face, light, grain) = match row.chosen {
        true => (YELLOW, CREAM, YELLOW_DARK),
        false => (BARK_LIGHT, DIRT_LIGHT, BARK),
    };

    let middle = y + (h / 2.0).floor();
    let mut edge = vec![vec2(x, y), vec2(x + LONG, y + slant)];
    if right {
        edge.push(vec2(x + LONG + POINT, middle + slant));
    }
    edge.extend([vec2(x + LONG, y + h + slant), vec2(x, y + h)]);
    if !right {
        edge.push(vec2(x - POINT, middle));
    }
    let under = edge.iter().map(|p| *p + vec2(3.0, 5.0));
    d.polygon(&under.collect::<Vec<_>>(), INK);
    d.polygon(&edge, face).tag("plank", index as u32);
    d.stroke(&edge, 2.0, INK).closed();
    let shine = [
        vec2(x + 5.0, y + 4.0),
        vec2(x + LONG - 6.0, y + 4.0 + slant),
    ];
    d.stroke(&shine, 2.0, light);
    for n in 0..(h / 3.6) as u32 {
        let n = index as u32 * 16 + n;
        let at = vec2(
            x + 6.0 + spot(12, n, LONG as u32 - 46),
            y + 8.0 + spot(13, n, h as u32 - 12),
        );
        d.rect(Rect::new(at.x, at.y, 12.0 + spot(14, n, 18), 1.0), grain);
    }
    for nail in [311.0, 323.0] {
        d.rect(Rect::new(nail, y + 5.0, 3.0, 3.0), STONE_DARK);
        // A thin plank has room for no more over its words.
        if h >= 30.0 {
            d.rect(Rect::new(nail, y + h - 8.0, 3.0, 3.0), STONE_DARK);
        }
    }

    let words = row.words.to_uppercase();
    let at = vec2(x + 24.0, y + ((h - 14.0) / 2.0).floor());
    let mut write = |at: Vec2, text: &str| {
        if row.chosen {
            d.text_scaled(at, text, 2, INK);
        } else {
            d.text_scaled(at + vec2(2.0, 2.0), text, 2, BARK_DARK);
            d.text_scaled(at, text, 2, CREAM);
        }
    };
    write(at, &words);
    if let Some(value) = &row.value {
        let value = value.to_uppercase();
        let space = LONG - 24.0 - 10.0 - 8.0 - words.len() as f32 * 16.0;
        let wide = format!("< {value} >");
        let value = if wide.len() as f32 * 16.0 <= space {
            wide
        } else {
            format!("<{value}>")
        };
        let end = x + LONG - 10.0;
        write(vec2(end - value.len() as f32 * 16.0, at.y), &value);
    }
}

fn title(d: &mut DrawList, title: &str) {
    let title = title.to_uppercase();
    let wide = title.len() as f32 * 32.0;
    if wide <= TITLE.w {
        let at = vec2((TITLE.right() - wide).min(80.0), 38.0);
        d.text_scaled(at + vec2(3.0, 3.0), title.as_str(), 4, INK);
        d.text_scaled(at, title.as_str(), 4, CREAM);
        return;
    }
    let long = lines(&title, (TITLE.w / 16.0) as usize);
    let top = TITLE.center().y - long.len() as f32 * 10.0 + 1.0;
    for (n, line) in long.iter().enumerate() {
        let left = (TITLE.right() - line.len() as f32 * 16.0).min(80.0);
        say(
            d,
            vec2(left, top + n as f32 * 20.0),
            line,
            CREAM,
            "menu_title",
        );
    }
}

/// The arm, the board on its two chains, and a note's paper under it.
fn numbers(world: &World, note: Option<&(String, bool)>, d: &mut DrawList) {
    d.rect(Rect::new(POST.right(), 58.0, 281.0, 5.0), INK);
    d.rect(Rect::new(POST.right(), 59.0, 280.0, 3.0), BARK);
    for x in [535.0, 603.0] {
        d.rect(Rect::new(x, 63.0, 2.0, BOARD.y - 63.0), STONE_LIGHT);
    }
    let Rect { x, y, w, h } = BOARD;
    d.rect(BOARD, INK);
    d.rect(Rect::new(x + 2.0, y + 2.0, w - 4.0, h - 4.0), BARK);
    d.rect(Rect::new(x + 2.0, y + 2.0, w - 4.0, 3.0), BARK_LIGHT);
    for (n, (name, value)) in board(world).into_iter().enumerate() {
        let y = y + 15.0 + n as f32 * 23.0;
        d.text(vec2(x + 9.0, y), name, DIRT_LIGHT);
        let left = BOARD.right() - 7.0 - value.len() as f32 * 8.0;
        d.text(vec2(left, y), value, CREAM);
    }

    let Some((note, warns)) = note else { return };
    let Rect { x, y, w, h } = PAPER;
    for x in [535.0, 603.0] {
        d.rect(
            Rect::new(x, BOARD.bottom(), 2.0, y - BOARD.bottom()),
            STONE_LIGHT,
        );
    }
    d.rect(Rect::new(x + 3.0, y + 4.0, w, h), INK);
    d.rect(PAPER, if *warns { YELLOW } else { CREAM });
    for x in [535.0, 602.0] {
        d.rect(Rect::new(x, y + 2.0, 3.0, 3.0), STONE_DARK);
    }
    let written = lines(note, ((w - 10.0) / 8.0) as usize);
    let top = y + 4.0 + (h - 4.0 - written.len() as f32 * 11.0) / 2.0 + 2.0;
    for (n, line) in written.iter().enumerate() {
        let left = x + ((w - line.len() as f32 * 8.0) / 2.0).floor();
        let color = if *warns { RED_DARK } else { INK };
        d.text(
            vec2(left, top.floor() + n as f32 * 11.0),
            line.as_str(),
            color,
        );
    }
}

pub fn draw(world: &World, menu: &MenuView, d: &mut DrawList) {
    // The swamp again, with no readouts, as dim as the engine's own frame.
    world.draw_swamp(d);
    d.camera(Vec2::ZERO);
    let (w, h) = <World as Game>::CANVAS_SIZE;
    d.rect(
        Rect::new(0.0, 0.0, w as f32, h as f32),
        Color::BLACK.with_alpha(128),
    );

    water(d);
    post(d);
    for (index, row) in menu.rows.iter().enumerate() {
        plank(d, index, row);
    }
    title(d, &menu.title);
    shore(d);
    numbers(world, menu.note.as_ref(), d);
}
