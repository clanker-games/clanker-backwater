//! Cover: an animal deep in a patch of trees or brush is hidden from the
//! hunter, and shows only near the patch's edge or once he is close.
//!
//! Until now nothing hid an animal but the night and the edge of the screen:
//! the animals were drawn over the trees' crowns and the brush. Now an animal
//! on `woods` or `brush` ground is drawn with `hide` of it dropped, by the
//! world's noise, so it shows through the leaves in specks or not at all, when
//! it is more than `edge` yards in from the patch's edge and more than `near`
//! yards from the hunter. Over the next `band` yards out it comes into sight,
//! so it never pops. An animal giving a warning (squaring up, a gator's or a
//! snake's gape), charging, in its recover or in a death roll is always in
//! plain sight, as is a body: cover never hides a warning (pillar 1), and its
//! `!` and `?` and a trophy's name are left off while it is hidden.
//!
//! Three tells say something is in there. **A rustle**: a hidden animal on the
//! move shakes the leaves or the stalks round it, flecks of them and, in the
//! woods, the crowns over it; one in flight always does, one walking now and
//! then, one standing still now and then less. Where and when come from its id
//! and the step, so nothing is kept. **A bird flushing**: a hidden animal that
//! notices something or runs puts up a bird, which flies off out of the cover
//! for `flush_time` seconds. **Eyes at night**: the eyes that shine back at the
//! hunter's lamp (`daytime.rs`) shine through the leaves as well.
//!
//! **Stands of trees**: a woods patch inside the map, not touching the woods
//! at its edge. A bedded animal (deer at midday) lies up in one, out of sight
//! deep in it, `stand` of the time, and in the brush the rest.
//!
//! The cover is one way: the animals see, hear and smell the hunter in it as in
//! the open. The numbers are `[cover]` in `tuning.toml`.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::{Animal, State};
use crate::terrain::Ground;
use crate::{Event, World, steps, yd};

/// How a kind of cover hides an animal in it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hide {
    /// Yards in from the patch's edge an animal still shows at; 0 for none,
    /// so it is hidden out to the patch's rim.
    pub edge: f32,
    /// Yards from the hunter inside which it shows, wherever it is.
    pub near: f32,
    /// The part of it dropped while it is hidden, from 0 to 1: 1 is out of
    /// sight, less shows specks of it through the cover.
    pub hide: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverTuning {
    pub woods: Hide,
    pub brush: Hide,
    /// Yards over which an animal comes into sight, past `edge` and `near`.
    pub band: f32,
    /// The chance a second that a hidden animal rustles: walking, and
    /// standing; one in flight always does. Each rustle lasts `rustle_time`.
    pub rustle: f32,
    pub rustle_still: f32,
    pub rustle_time: f32,
    /// A flushed bird: its seconds in the air, its speed in yards a second,
    /// and the seconds before the same animal may put up another.
    pub flush_time: f32,
    pub flush_speed: f32,
    pub flush_gap: f32,
    /// The part of the animals bedded by the part of the day (deer at midday)
    /// that lie up in a stand of trees, out of sight, in place of the brush.
    pub stand: f32,
}

impl CoverTuning {
    pub fn of(&self, ground: Ground) -> Option<&Hide> {
        match ground {
            Ground::Woods => Some(&self.woods),
            Ground::Brush => Some(&self.brush),
            _ => None,
        }
    }
}

/// A bird, a white egret, put up out of cover: where from, which way, when,
/// and by whom.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Flush {
    pub at: Vec2,
    pub dir: Vec2,
    pub start: u32,
    pub animal: u32,
}

/// The cover at a place: the woods or the brush.
pub fn cover_at(map: &Map, at: Vec2) -> Option<Ground> {
    match Ground::at(map, at) {
        ground @ (Ground::Woods | Ground::Brush) => Some(ground),
        _ => None,
    }
}

/// The cells a bedded animal may lie up in, in the stands of trees: woods
/// cells deep enough in that it is out of sight from outside, in a patch of
/// woods that does not touch the map's edge.
pub fn stands(map: &Map, tuning: &CoverTuning) -> Vec<Cell> {
    let (w, h) = (map.width(), map.height());
    let woods = |col: u32, row: u32| {
        Ground::at(map, map.cell_rect(Cell::new(col, row)).center()) == Ground::Woods
    };
    let mut seen = vec![false; (w * h) as usize];
    let mut cells = Vec::new();
    for row in 0..h {
        for col in 0..w {
            if seen[(row * w + col) as usize] || !woods(col, row) {
                continue;
            }
            // One patch of woods, and whether it reaches the map's edge.
            seen[(row * w + col) as usize] = true;
            let mut patch = vec![(col, row)];
            let mut next = 0;
            let mut border = false;
            while next < patch.len() {
                let (c, r) = patch[next];
                next += 1;
                border |= c == 0 || r == 0 || c + 1 == w || r + 1 == h;
                for (dc, dr) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
                    let (nc, nr) = (i64::from(c) + dc, i64::from(r) + dr);
                    if nc < 0 || nr < 0 || nc >= i64::from(w) || nr >= i64::from(h) {
                        continue;
                    }
                    let (nc, nr) = (nc as u32, nr as u32);
                    if !seen[(nr * w + nc) as usize] && woods(nc, nr) {
                        seen[(nr * w + nc) as usize] = true;
                        patch.push((nc, nr));
                    }
                }
            }
            if border {
                continue;
            }
            let deep = yd(tuning.woods.edge + tuning.band);
            for (c, r) in patch {
                let cell = Cell::new(c, r);
                let at = map.cell_rect(cell).center();
                if depth(map, at, Ground::Woods, deep * 2.0) >= deep {
                    cells.push(cell);
                }
            }
        }
    }
    cells
}

/// Pixels from `at` to the nearest cell of the map not of `ground`, looked
/// for out to `most` pixels; `most` if there is none so near. Past the map's
/// edge the cover goes on.
pub fn depth(map: &Map, at: Vec2, ground: Ground, most: f32) -> f32 {
    let Some(cell) = map.cell_at(at) else {
        return 0.0;
    };
    let (cw, ch) = map.cell_size();
    let cols = (most / cw as f32).ceil() as i64 + 1;
    let rows = (most / ch as f32).ceil() as i64 + 1;
    let (col, row) = (i64::from(cell.col), i64::from(cell.row));
    let mut best = most;
    for r in (row - rows)..=(row + rows) {
        for c in (col - cols)..=(col + cols) {
            if !(0..i64::from(map.width())).contains(&c)
                || !(0..i64::from(map.height())).contains(&r)
            {
                continue;
            }
            let rect = map.cell_rect(Cell::new(c as u32, r as u32));
            if Ground::at(map, rect.center()) == ground {
                continue;
            }
            let dx = (rect.x - at.x).max(at.x - rect.right()).max(0.0);
            let dy = (rect.y - at.y).max(at.y - rect.bottom()).max(0.0);
            best = best.min((dx * dx + dy * dy).sqrt());
        }
    }
    best
}

/// The part of an animal hidden by the cover it is in, from 0, in plain
/// sight, to its cover's `hide`.
pub fn hidden(world: &World, animal: &Animal) -> f32 {
    if !animal.alive()
        || animal.under > 0
        || matches!(
            animal.state,
            State::SquareUp | State::Charge | State::Recover | State::DeathRoll
        )
    {
        return 0.0;
    }
    let Some(ground) = cover_at(&world.map, animal.pos) else {
        return 0.0;
    };
    let tuning = &world.tuning.cover;
    let Some(hide) = tuning.of(ground) else {
        return 0.0;
    };
    let band = yd(tuning.band).max(1.0);
    let edge = yd(hide.edge);
    let near = yd(hide.near);
    // An `edge` of 0 hides it out to the patch's very rim: the brush, whose
    // patches are narrow strips.
    let from_edge = if edge > 0.0 {
        let deep = depth(&world.map, animal.pos, ground, edge + band);
        ((edge + band - deep) / band).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let off = animal.pos.distance(world.hunter.pos());
    let from_hunter = ((near + band - off) / band).clamp(0.0, 1.0);
    let shown = from_edge.max(from_hunter);
    (hide.hide * (1.0 - shown)).clamp(0.0, 1.0)
}

/// Whether the hunter can make an animal out: less than half of it hidden.
pub fn seen(world: &World, animal: &Animal) -> bool {
    hidden(world, animal) < 0.5
}

fn mix(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^= h >> 16;
    h
}

fn hash(a: u32, b: u32) -> u32 {
    mix(a.wrapping_mul(0x9e37_79b1) ^ mix(b ^ 0x5bd1_e995))
}

/// Whether the animal is going somewhere: in flight, going to look, or
/// wandering as it grazes.
fn moving(animal: &Animal) -> bool {
    matches!(animal.state, State::Flee | State::Investigate)
        || (animal.state == State::Graze && animal.goal.is_some())
}

/// Whether a hidden animal rustles the cover now: always in flight, and
/// otherwise in `rustle_time` spans picked by its id and the span's number.
pub fn rustling(world: &World, animal: &Animal) -> bool {
    if hidden(world, animal) <= 0.0 {
        return false;
    }
    if animal.state == State::Flee {
        return true;
    }
    let tuning = &world.tuning.cover;
    let span = steps(tuning.rustle_time).max(1);
    let chance = if moving(animal) {
        tuning.rustle
    } else {
        tuning.rustle_still
    };
    let odds = (chance * tuning.rustle_time).clamp(0.0, 1.0);
    let roll = hash(animal.id, world.tick / span) % 10_000;
    (roll as f32) < odds * 10_000.0
}

/// Where the cover rustles now, and of what: each hidden animal rustling.
pub fn rustles(world: &World) -> Vec<(Vec2, Ground, u32)> {
    world
        .animals
        .iter()
        .filter(|animal| rustling(world, animal))
        .filter_map(|animal| {
            cover_at(&world.map, animal.pos).map(|ground| (animal.pos, ground, animal.id))
        })
        .collect()
}

/// The way a crown shakes over a rustle within `RUSTLE_REACH` pixels of it, at
/// `tick`: a pixel to one side, then the other.
pub fn shake(world: &World, rustles: &[(Vec2, Ground, u32)], at: Vec2) -> Vec2 {
    let near = rustles
        .iter()
        .any(|(pos, ground, _)| *ground == Ground::Woods && pos.distance(at) < RUSTLE_REACH);
    if !near {
        return Vec2::ZERO;
    }
    if (world.tick / 3).is_multiple_of(2) {
        vec2(1.0, 0.0)
    } else {
        vec2(-1.0, 0.0)
    }
}

/// Pixels from a rustle that the leaves shake at.
pub const RUSTLE_REACH: f32 = 12.0;

/// Birds put up this step, by the hidden animals that noticed something or
/// ran, and those gone out of the air let go.
pub fn step(world: &mut World, first: usize, events: &mut Vec<Event>) {
    let tuning = world.tuning.cover.clone();
    let keep = steps(tuning.flush_time.max(tuning.flush_gap));
    let tick = world.tick;
    world
        .flushes
        .retain(|flush| tick.saturating_sub(flush.start) < keep);
    let mut put_up = Vec::new();
    for event in &events[first..] {
        let id = match *event {
            Event::Alerted { animal } | Event::Fled { animal } => animal,
            _ => continue,
        };
        let Some(animal) = world.animal(id) else {
            continue;
        };
        if hidden(world, animal) < 0.5 {
            continue;
        }
        let gap = steps(tuning.flush_gap);
        let lately = world
            .flushes
            .iter()
            .chain(put_up.iter())
            .any(|flush: &Flush| flush.animal == id && tick.saturating_sub(flush.start) < gap);
        if lately {
            continue;
        }
        // Up and away from the hunter, a little to one side or the other.
        let away = animal.pos - world.hunter.pos();
        let base = if away.length() > 0.5 {
            away.angle()
        } else {
            animal.heading
        };
        let turn = (hash(id, tick) % 1000) as f32 / 1000.0 * 1.6 - 0.8;
        put_up.push(Flush {
            at: animal.pos,
            dir: Vec2::from_angle(base + turn),
            start: tick,
            animal: id,
        });
    }
    for flush in put_up {
        events.push(Event::Flushed {
            animal: flush.animal,
        });
        world.flushes.push(flush);
    }
}

/// The flecks of leaves or stalks thrown up by each rustle.
pub fn draw_rustles(world: &World, d: &mut DrawList) {
    for (pos, ground, id) in rustles(world) {
        // Leaves, green and dry, in the woods; stalks, pale and yellow, in the
        // brush.
        let (light, dark) = if ground == Ground::Woods {
            (Color::hex(0x6f9a4e), Color::hex(0xa08257))
        } else {
            (Color::hex(0xa08257), Color::hex(0xe8b83f))
        };
        let beat = world.tick / 3;
        for n in 0..10u32 {
            let h = hash(id ^ (n << 20), beat);
            let x = (h & 0xff) as f32 / 255.0 * 20.0 - 10.0;
            let y = ((h >> 8) & 0xff) as f32 / 255.0 * 16.0 - 8.0;
            let color = if n % 2 == 0 { light } else { dark };
            let size = if (h >> 16) & 1 == 0 {
                vec2(2.0, 2.0)
            } else {
                vec2(2.0, 1.0)
            };
            d.rect(
                Rect::new((pos.x + x).round(), (pos.y + y).round(), size.x, size.y),
                color,
            )
            .tag("rustle", id);
        }
    }
}

/// Each bird in the air: its shadow on the ground under it, falling behind as
/// it climbs, and the bird, its wings beating.
pub fn draw_flushes(world: &World, d: &mut DrawList) {
    let tuning = &world.tuning.cover;
    let all = steps(tuning.flush_time).max(1);
    for flush in &world.flushes {
        let age = world.tick.saturating_sub(flush.start);
        if age >= all {
            continue;
        }
        let gone = age as f32 * DT;
        let at = flush.at + flush.dir * yd(tuning.flush_speed) * gone;
        let climb = (age as f32 / all as f32) * 6.0;
        let frame = (age / 4) % 2;
        d.sprite("bird", at + vec2(2.0 + climb, 3.0 + climb))
            .frame(frame)
            .rotate(flush.dir.angle())
            .blend(Blend::Darker)
            .tag("bird_shadow", flush.animal);
        d.sprite("bird", at)
            .frame(frame)
            .rotate(flush.dir.angle())
            .tag("bird", flush.animal);
    }
}

/// What must never be true of the cover: an animal hidden while it warns,
/// charges or is open.
pub fn check(world: &World) -> Result<(), String> {
    for animal in &world.animals {
        let shows = matches!(
            animal.state,
            State::SquareUp | State::Charge | State::Recover | State::DeathRoll
        );
        if shows && hidden(world, animal) > 0.0 {
            return Err(format!(
                "{} {} is hidden in cover in its {:?}",
                animal.species.name(),
                animal.id,
                animal.state
            ));
        }
    }
    Ok(())
}
