//! Under the trees: the hunter walks in under the woods' edge, slowly, and the
//! leaves over him thin out in a ring so he can still be seen.
//!
//! The woods were a wall to the hunter and open to the animals. Now a woods
//! cell within `reach` yards of open ground, ground the hunter can stand on, is
//! the canopy: he walks there at `speed`, a part of his speed in place of the
//! ground's, and deeper in the woods are still a wall, so the map's edge and
//! its thick woods keep him in as before. A tree clump narrow enough is his to
//! cross. A shot or a throw from under the trees flies out of them, and the
//! woods stop it only once it is out, or where they are too thick to walk; a
//! hog's charge runs on in under the canopy and is stunned only by the thick
//! woods, so the trees' edge is no place to wait out a hog.
//!
//! The crowns of the trees are drawn here, not by the map's ground, so they can
//! be drawn over the hunter: each frame, a crown about every `SPACING` pixels
//! in the woods, placed by a hash of its square, so they stand still and need
//! no state. While the hunter is under the trees, the crowns within `ring`
//! yards of him are drawn after him, each with its leaves dropped in blots, a
//! `see` part of them over him and fewer out to the ring's edge, opening and
//! closing over `fade` seconds as he goes in and out. The animals are drawn
//! over the trees, faded by `cover.rs` when they are deep in them, and a crown
//! shakes when a hidden animal pushes through under it. The numbers are `[terrain.canopy]` in
//! `tuning.toml`.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::terrain::Ground;
use crate::{World, steps, yd};

/// Pixels between crowns, about, each way.
pub const SPACING: i64 = 13;
/// Crowns in a hundred of the places they could stand.
pub const CHANCE: u32 = 90;
/// The frames of the `crown` sprite.
pub const FRAMES: u32 = 3;
/// How far a crown's leaves reach from its middle, in pixels.
const CROWN_HALF: f32 = 8.0;
/// The world's noise the ring's leaves are dropped by.
const SEED: u32 = 0x7ee5;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanopyTuning {
    /// Yards into the woods from open ground that the hunter may walk, under
    /// the trees; deeper, the woods are a wall.
    pub reach: f32,
    /// The hunter's speed under the trees, as a part, in place of the ground's.
    pub speed: f32,
    /// The see-through ring: its radius in yards, the part of the leaves over
    /// the hunter that are dropped, from 0 to 1, fewer out to its edge, and
    /// the seconds it takes to open or close.
    pub ring: f32,
    pub see: f32,
    pub fade: f32,
}

/// The cells of `map` that `reach` yards covers, from open ground.
fn reach_cells(map: &Map, tuning: &CanopyTuning) -> i64 {
    let (cw, _) = map.cell_size();
    (yd(tuning.reach) / cw as f32).floor().max(0.0) as i64
}

/// Whether the cell at `col`, `row` is on the map and of the woods.
fn woods(map: &Map, col: i64, row: i64) -> bool {
    on_map(map, col, row) && map.kind(Cell::new(col as u32, row as u32)) == Some("woods")
}

fn on_map(map: &Map, col: i64, row: i64) -> bool {
    (0..i64::from(map.width())).contains(&col) && (0..i64::from(map.height())).contains(&row)
}

/// Whether a woods cell is the canopy, with ground the hunter can stand on no
/// more than `reach` cells from it either way.
fn canopy_cell(map: &Map, reach: i64, col: i64, row: i64) -> bool {
    if !woods(map, col, row) {
        return false;
    }
    for r in (row - reach)..=(row + reach) {
        for c in (col - reach)..=(col + reach) {
            if on_map(map, c, r) && !map.is_solid(Cell::new(c as u32, r as u32)) {
                return true;
            }
        }
    }
    false
}

/// Whether the hunter stops at the cell: a solid one, but for the canopy.
fn solid(map: &Map, reach: i64, col: i64, row: i64) -> bool {
    on_map(map, col, row)
        && map.is_solid(Cell::new(col as u32, row as u32))
        && !canopy_cell(map, reach, col, row)
}

/// Whether `at` is under the canopy, the woods the hunter may walk.
pub fn canopy_at(map: &Map, tuning: &CanopyTuning, at: Vec2) -> bool {
    map.cell_at(at).is_some_and(|cell| {
        canopy_cell(
            map,
            reach_cells(map, tuning),
            i64::from(cell.col),
            i64::from(cell.row),
        )
    })
}

/// Whether `at` is in the thick woods, past the canopy.
pub fn thick_at(map: &Map, tuning: &CanopyTuning, at: Vec2) -> bool {
    Ground::at(map, at) == Ground::Woods && !canopy_at(map, tuning, at)
}

/// Whether the hunter is under the trees at `at`.
pub fn under(map: &Map, at: Vec2) -> bool {
    Ground::at(map, at) == Ground::Woods
}

/// Whether a box of whole pixels at `x`, `y` overlaps a cell the hunter stops at.
fn blocked(map: &Map, reach: i64, x: i64, y: i64, w: i64, h: i64) -> bool {
    if w <= 0 || h <= 0 {
        return false;
    }
    let (cw, ch) = map.cell_size();
    let (cw, ch) = (i64::from(cw), i64::from(ch));
    let (left, top) = map.at();
    let (left, top) = (i64::from(left), i64::from(top));
    let cols = (x - left).div_euclid(cw).max(0)
        ..=(x + w - 1 - left)
            .div_euclid(cw)
            .min(i64::from(map.width()) - 1);
    let rows = (y - top).div_euclid(ch).max(0)
        ..=(y + h - 1 - top)
            .div_euclid(ch)
            .min(i64::from(map.height()) - 1);
    for row in rows {
        for col in cols.clone() {
            if solid(map, reach, col, row) {
                return true;
            }
        }
    }
    false
}

/// Whether the hunter's body overlaps a cell he stops at: never, by the rules.
pub fn stuck(map: &Map, tuning: &CanopyTuning, body: &Body) -> bool {
    blocked(
        map,
        reach_cells(map, tuning),
        i64::from(body.x),
        i64::from(body.y),
        i64::from(body.w),
        i64::from(body.h),
    )
}

/// Moves the hunter's body by `delta` pixels as `Map::move_body` does, against
/// the solid cells but for the canopy: along x, then y, a whole pixel at a
/// time, the fraction kept, flush against what stops it.
pub fn move_body(map: &Map, tuning: &CanopyTuning, body: &mut Body, delta: Vec2) {
    let reach = reach_cells(map, tuning);
    move_axis(map, reach, body, delta.x, true);
    move_axis(map, reach, body, delta.y, false);
}

fn move_axis(map: &Map, reach: i64, body: &mut Body, delta: f32, horizontal: bool) {
    let (w, h) = (i64::from(body.w), i64::from(body.h));
    let at = |position: i64, body: &Body| {
        if horizontal {
            (position, i64::from(body.y))
        } else {
            (i64::from(body.x), position)
        }
    };
    let start = i64::from(if horizontal { body.x } else { body.y });
    let toward: i64 = if delta > 0.0 {
        1
    } else if delta < 0.0 {
        -1
    } else {
        0
    };
    // Toward what it is flush against: stopped before it starts.
    if toward != 0 {
        let (x, y) = at(start + toward, body);
        if blocked(map, reach, x, y, w, h) {
            if horizontal {
                body.rem.x = 0.0;
            } else {
                body.rem.y = 0.0;
            }
            return;
        }
    }
    let fraction = if horizontal { body.rem.x } else { body.rem.y } + delta;
    let whole = i64::from((f64::from(fraction) + 0.5).floor() as i32);
    let mut kept = fraction - whole as f32;
    let sign = whole.signum();
    let mut left = whole.abs();
    let mut position = start;
    while left > 0 {
        let (x, y) = at(position + sign, body);
        if blocked(map, reach, x, y, w, h) {
            kept = 0.0;
            break;
        }
        position += sign;
        left -= 1;
    }
    let position = position.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
    if horizontal {
        body.x = position;
        body.rem.x = kept;
    } else {
        body.y = position;
        body.rem.y = kept;
    }
}

/// How far anything flying from `from` along `dir` goes, out to `range`
/// pixels: less where it meets the woods or the map's edge. From under the
/// trees it flies on out of them, and the woods stop it once it is out, or
/// in the thick woods.
pub fn flight(
    map: &Map,
    area: Rect,
    tuning: &CanopyTuning,
    from: Vec2,
    dir: Vec2,
    range: f32,
) -> f32 {
    let stride = 2.0;
    let mut out = !under(map, from);
    let mut at = 0.0;
    while at < range {
        let point = from + dir * at;
        if !area.contains(point) {
            return at;
        }
        if under(map, point) {
            if out || thick_at(map, tuning, point) {
                return at;
            }
        } else {
            out = true;
        }
        at += stride;
    }
    range
}

/// Whether the woods stop at `point` something flown there in a straight line
/// from `from`: at the woods, if it has been out from under the trees on the
/// way, a look every two pixels, or if they are thick there.
pub fn stops(map: &Map, tuning: &CanopyTuning, from: Vec2, point: Vec2) -> bool {
    if !under(map, point) {
        return false;
    }
    if thick_at(map, tuning, point) || !under(map, from) {
        return true;
    }
    let way = point - from;
    let length = way.length();
    let dir = if length > 0.0 { way / length } else { way };
    let mut at = 0.0;
    while at < length {
        if !under(map, from + dir * at) {
            return true;
        }
        at += 2.0;
    }
    false
}

/// A crown of a tree: its middle, its frame, and an id for its tag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crown {
    pub at: Vec2,
    pub frame: u32,
    pub id: u32,
}

fn mix(mut h: u32) -> u32 {
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    h
}

/// The crowns whose leaves fall in `rect`, top to bottom, then left to right:
/// one a square of `SPACING` pixels at most, at a place in the middle half of
/// the square by a hash of it, where the woods are, on `CHANCE` squares in a
/// hundred.
pub fn crowns(map: &Map, rect: Rect) -> Vec<Crown> {
    let mut found = Vec::new();
    let (left, top) = map.at();
    let (left, top) = (i64::from(left), i64::from(top));
    let (cw, ch) = map.cell_size();
    let width = i64::from(map.width()) * i64::from(cw);
    let height = i64::from(map.height()) * i64::from(ch);
    let pad = CROWN_HALF as i64 + 1;
    let x0 = (rect.x as i64 - pad - left).max(0);
    let y0 = (rect.y as i64 - pad - top).max(0);
    let x1 = (rect.right() as i64 + pad - left).min(width - 1);
    let y1 = (rect.bottom() as i64 + pad - top).min(height - 1);
    if x0 > x1 || y0 > y1 {
        return found;
    }
    let across = width.div_euclid(SPACING) + 1;
    for gy in y0.div_euclid(SPACING)..=y1.div_euclid(SPACING) {
        for gx in x0.div_euclid(SPACING)..=x1.div_euclid(SPACING) {
            let square = (gy * across + gx) as u32;
            let h = mix(square.wrapping_mul(0x9e37_79b1) ^ 0x85eb_ca77);
            let roll = mix(h ^ 0x68e3_1da4);
            if roll % 100 >= CHANCE {
                continue;
            }
            let part = |n: u32| i64::from((h >> (16 * n)) & 0xffff);
            let x = gx * SPACING + SPACING / 4 + ((part(0) * (SPACING / 2)) >> 16);
            let y = gy * SPACING + SPACING / 4 + ((part(1) * (SPACING / 2)) >> 16);
            let at = vec2((left + x) as f32, (top + y) as f32);
            if Ground::at(map, at) != Ground::Woods {
                continue;
            }
            found.push(Crown {
                at,
                frame: (roll / 100) % FRAMES,
                id: square,
            });
        }
    }
    found
}

/// The ring over the hunter while he is under the trees: its middle and how
/// open it is, from 0 to 1.
pub fn ring(world: &World) -> Option<(Vec2, f32)> {
    let hunter = &world.hunter;
    if hunter.under == 0 {
        return None;
    }
    let full = steps(world.tuning.terrain.canopy.fade).max(1);
    Some((hunter.pos(), (hunter.under as f32 / full as f32).min(1.0)))
}

/// The part of a crown's leaves dropped, at `distance` pixels from the ring's
/// middle: `see` times how open the ring is over the hunter, less out to its
/// edge, and none past it.
pub fn dropped(tuning: &CanopyTuning, open: f32, distance: f32) -> f32 {
    let radius = yd(tuning.ring);
    if radius <= 0.0 || distance >= radius {
        return 0.0;
    }
    let out = distance / radius;
    (tuning.see * open * (1.0 - out * out)).clamp(0.0, 1.0)
}

/// Whether a crown is lifted over the hunter, into the ring.
fn lifted(world: &World, crown: &Crown) -> bool {
    ring(world)
        .is_some_and(|(middle, _)| crown.at.distance(middle) < yd(world.tuning.terrain.canopy.ring))
}

/// The crowns under the figures: every one in `view` but those in the ring.
pub fn draw(world: &World, view: Rect, d: &mut DrawList) {
    let rustles = crate::cover::rustles(world);
    for crown in crowns(&world.map, view) {
        if !lifted(world, &crown) {
            // Over a hidden animal on the move the crown shakes (`cover.rs`).
            let at = crown.at + crate::cover::shake(world, &rustles, crown.at);
            d.sprite("crown", at)
                .frame(crown.frame)
                .tag("canopy", crown.id);
        }
    }
}

/// The crowns in the ring, over the hunter, each with its leaves thinned.
pub fn draw_ring(world: &World, view: Rect, d: &mut DrawList) {
    let Some((middle, open)) = ring(world) else {
        return;
    };
    let tuning = &world.tuning.terrain.canopy;
    for crown in crowns(&world.map, view) {
        if !lifted(world, &crown) {
            continue;
        }
        let t = dropped(tuning, open, crown.at.distance(middle));
        if t <= 0.0 {
            d.sprite("crown", crown.at)
                .frame(crown.frame)
                .tag("canopy", crown.id);
            continue;
        }
        d.layer();
        d.sprite("crown", crown.at)
            .frame(crown.frame)
            .tag("canopy", crown.id);
        d.end_layer().dissolve(t, SEED).tag("canopy_ring", crown.id);
    }
}

/// The map the hunter's lamp casts its shadows from: while he is under the
/// trees, the canopy within `radius` pixels of him is opened, so his light
/// is not shut in the woods cell he stands in (a light in a solid cell
/// lights nothing) and reaches out from under the trees, stopping at the
/// thick woods. Elsewhere, `None`: the map as it is.
pub fn shade(world: &World, radius: f32) -> Option<Map> {
    let map = &world.map;
    let at = world.hunter.pos();
    if !under(map, at) {
        return None;
    }
    let reach = reach_cells(map, &world.tuning.terrain.canopy);
    let (cw, ch) = map.cell_size();
    let cell = map.cell_at(at)?;
    let (cols, rows) = (
        (radius / cw as f32).ceil() as i64 + 1,
        (radius / ch as f32).ceil() as i64 + 1,
    );
    let (col, row) = (i64::from(cell.col), i64::from(cell.row));
    let mut open = map.clone();
    for r in (row - rows)..=(row + rows) {
        for c in (col - cols)..=(col + cols) {
            if canopy_cell(map, reach, c, r) {
                open.set(Cell::new(c as u32, r as u32), "grass");
            }
        }
    }
    Some(open)
}

/// The hunter is never in the woods past the canopy.
pub fn check(world: &World) -> Result<(), String> {
    if stuck(&world.map, &world.tuning.terrain.canopy, &world.hunter.body) {
        let pos = world.hunter.pos();
        return Err(format!(
            "the hunter is in the thick woods at {:.1},{:.1}",
            pos.x, pos.y
        ));
    }
    Ok(())
}
