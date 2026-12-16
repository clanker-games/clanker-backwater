//! The rifle's scoped shot, placed: with the scope up, a bullet that would meet
//! a big animal in sight opens a side view of it across the middle of the
//! screen, the hunt slowed behind it, and the player has `window` seconds to
//! click where the bullet lands. The place decides the blow: the head or the
//! heart and lungs drop it, the shoulder staggers it, the gut bleeds it out
//! slowly, a leg lames it, and a click off the body misses. No click in time
//! and the shot lands where `late` says, the gut by default.
//!
//! Only the rifle, only scoped, only the species `species` lists: the shotgun,
//! the knife and every fight in close stay real time, so the hog's charge and
//! the roll are as they were. `on = false` turns it off, and every scoped shot
//! lands at once as before.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::{self, Animal, Species, State};
use crate::hud::{CREAM, INK, RED, YELLOW, say, say_small};
use crate::weapons::Weapon;
use crate::{Event, World, steps};

/// Where on the animal the bullet lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Zone {
    /// The head and the neck.
    Head,
    /// The heart and the lungs, low behind the shoulder.
    Vitals,
    Shoulder,
    /// The belly and the hindquarters.
    Gut,
    Leg,
    /// The gator's tail.
    Tail,
    /// Off the body.
    Miss,
}

impl Zone {
    /// The word the view shows.
    pub fn word(self) -> &'static str {
        match self {
            Zone::Head => "HEAD",
            Zone::Vitals => "HEART",
            Zone::Shoulder => "SHOULDER",
            Zone::Gut => "GUT",
            Zone::Leg => "LEG",
            Zone::Tail => "TAIL",
            Zone::Miss => "MISS",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShotViewTuning {
    /// Whether a scoped rifle shot opens the view at all.
    pub on: bool,
    /// Seconds of real time to click where the shot lands.
    pub window: f32,
    /// How fast the hunt goes on behind the view: 0.15 is a step in seven.
    pub slow: f32,
    /// Seconds the place and its word show after the click.
    pub linger: f32,
    /// Pixels a moving animal's side sways in the view, so a running shot is
    /// harder.
    pub sway: f32,
    /// Where a shot lands when no click comes.
    pub late: Zone,
    /// The species a scoped shot opens the view for.
    pub species: Vec<Species>,
    /// The harm of each place, times the rifle's.
    pub head: f32,
    pub vitals: f32,
    pub shoulder: f32,
    pub gut: f32,
    pub leg: f32,
    pub tail: f32,
    /// Seconds a shoulder shot staggers the animal.
    pub shoulder_stagger: f32,
    /// A gut shot bleeds the animal `gut_bleed` hit points a second for
    /// `gut_bleed_for` seconds.
    pub gut_bleed: f32,
    pub gut_bleed_for: f32,
    /// The most of its pace a leg shot leaves it, for good.
    pub lame: f32,
}

impl ShotViewTuning {
    /// The harm of a place, times the rifle's.
    pub fn times(&self, zone: Zone) -> f32 {
        match zone {
            Zone::Head => self.head,
            Zone::Vitals => self.vitals,
            Zone::Shoulder => self.shoulder,
            Zone::Gut => self.gut,
            Zone::Leg => self.leg,
            Zone::Tail => self.tail,
            Zone::Miss => 0.0,
        }
    }
}

/// The view while it is open, and the word left over the animal after.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ShotView {
    pub open: Option<Open>,
    pub label: Option<Label>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Open {
    /// The animal's id.
    pub animal: u32,
    pub species: Species,
    /// Where the bullet left the gun, for the animal's armor.
    pub muzzle: Vec2,
    /// Frames left to click, and frames since it opened.
    pub left: u32,
    pub frame: u32,
    /// The slowed hunt's part of a step, carried from frame to frame.
    pub carry: f32,
    /// The pointer as the shot was fired, which the hunter holds while the
    /// view is open, scope up.
    pub aim: Option<(i32, i32)>,
    /// The nose to the left.
    pub flip: bool,
    pub moving: bool,
    /// Pixels it sways, as the tuning had it when it opened.
    pub sway: f32,
    /// Where the click landed, in the canvas, and the place it hit; then the
    /// frames it shows.
    pub placed: Option<(Zone, Vec2)>,
    pub linger: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Label {
    pub animal: u32,
    pub zone: Zone,
    pub left: u32,
}

/// The band's top and height, in the canvas.
pub const BAND_TOP: f32 = 96.0;
pub const BAND_HEIGHT: f32 = 168.0;

/// Whether a scoped shot meeting the animal at `index` opens the view.
pub fn wants(world: &World, index: usize) -> bool {
    let tuning = &world.tuning.shot_view;
    let animal = &world.animals[index];
    tuning.on
        && world.arms.scoped
        && tuning.species.contains(&animal.species)
        && crate::cover::seen(world, animal)
}

/// Opens the view on the animal at `index`, for a bullet from `muzzle` fired
/// with the pointer at `aim`.
pub fn open(world: &mut World, index: usize, muzzle: Vec2, aim: Option<(i32, i32)>) {
    let animal = &world.animals[index];
    let moving = !matches!(
        animal.state,
        State::Graze | State::Alert | State::SquareUp | State::Recover
    );
    world.shot_view.open = Some(Open {
        animal: animal.id,
        species: animal.species,
        muzzle,
        left: steps(world.tuning.shot_view.window).max(1),
        frame: 0,
        carry: 0.0,
        aim,
        flip: animal.facing().x < 0.0,
        moving,
        sway: world.tuning.shot_view.sway,
        placed: None,
        linger: 0,
    });
}

pub fn is_open(world: &World) -> bool {
    world.shot_view.open.is_some()
}

/// What the hunter does while the view is open: holds the scope up on the
/// aim, and nothing else.
pub fn hands_off(world: &World) -> Input {
    Input {
        pointer: world.shot_view.open.as_ref().and_then(|open| open.aim),
        mouse_right: true,
        ..Input::NONE
    }
}

/// One frame of the open view: the click, or the time running out, or the
/// place shown a moment. True if a slowed step of the hunt passes.
pub fn step(world: &mut World, input: &Input, pressed: &Input, events: &mut Vec<Event>) -> bool {
    let tuning = world.tuning.shot_view.clone();
    let alive = world
        .shot_view
        .open
        .as_ref()
        .and_then(|open| index_of(world, open.animal))
        .is_some();
    let Some(open) = world.shot_view.open.as_mut() else {
        return false;
    };
    if world.hunter.dead || (!alive && open.placed.is_none()) {
        world.shot_view.open = None;
        return false;
    }
    open.frame += 1;
    if open.placed.is_some() {
        open.linger = open.linger.saturating_sub(1);
        if open.linger == 0 {
            world.shot_view.open = None;
            return false;
        }
    } else if let (true, Some((x, y))) = (pressed.mouse_left, input.pointer) {
        let at = vec2(x as f32 + 0.5, y as f32 + 0.5);
        let zone = zone_at(open, at);
        place(world, zone, at, events);
        pass_now(world);
    } else {
        open.left = open.left.saturating_sub(1);
        if open.left == 0 {
            let zone = tuning.late;
            let at = middle_of(open, zone);
            place(world, zone, at, events);
            pass_now(world);
        }
    }
    let Some(open) = world.shot_view.open.as_mut() else {
        return false;
    };
    open.carry += tuning.slow.clamp(0.0, 1.0);
    if open.carry >= 1.0 {
        open.carry -= 1.0;
        true
    } else {
        false
    }
}

/// A step of the hunt passes on the frame the shot lands, so its blow is
/// heard, seen and written in the journal at once.
fn pass_now(world: &mut World) {
    if let Some(open) = world.shot_view.open.as_mut() {
        open.carry = open
            .carry
            .max(1.0 - world.tuning.shot_view.slow.clamp(0.0, 1.0));
    }
}

fn index_of(world: &World, id: u32) -> Option<usize> {
    world
        .animals
        .iter()
        .position(|animal| animal.id == id && animal.alive())
}

/// The bullet lands at `zone`, clicked at `at` in the canvas.
fn place(world: &mut World, zone: Zone, at: Vec2, events: &mut Vec<Event>) {
    let tuning = world.tuning.shot_view.clone();
    let Some(open) = world.shot_view.open.as_mut() else {
        return;
    };
    open.placed = Some((zone, at));
    open.linger = steps(tuning.linger).max(1);
    let (id, muzzle) = (open.animal, open.muzzle);
    world.shot_view.label = Some(Label {
        animal: id,
        zone,
        left: steps(1.0),
    });
    events.push(Event::Placed { animal: id, zone });
    let Some(index) = index_of(world, id) else {
        return;
    };
    if zone == Zone::Miss {
        return;
    }
    let animal = &world.animals[index];
    let row = world.tuning.species.of(animal.species);
    let damage =
        world.tuning.rifle.damage * animals::armor(animal, row, muzzle) * tuning.times(zone);
    animals::harm(world, index, damage, Weapon::Rifle, events);
    let animal = &mut world.animals[index];
    if !animal.alive() {
        return;
    }
    match zone {
        Zone::Shoulder => {
            animal.stagger = animal.stagger.max(steps(tuning.shoulder_stagger));
        }
        Zone::Gut => {
            animal.bleed = tuning.gut_bleed;
            animal.bled = tuning.gut_bleed * tuning.gut_bleed_for;
        }
        Zone::Leg => {
            animal.lame = animal.lame.min(tuning.lame);
        }
        _ => {}
    }
}

/// One step of the hunt: the gut-shot bleed, and the word over the animal
/// counting down.
pub fn after(world: &mut World, events: &mut Vec<Event>) {
    if let Some(label) = world.shot_view.label.as_mut() {
        label.left = label.left.saturating_sub(1);
        if label.left == 0 {
            world.shot_view.label = None;
        }
    }
    for index in 0..world.animals.len() {
        let animal = &mut world.animals[index];
        if !animal.alive() || animal.bled <= 0.0 {
            continue;
        }
        let amount = (animal.bleed / 60.0).min(animal.bled).max(0.0);
        animal.bled = (animal.bled - amount).max(0.0);
        if animal.bled <= 0.0 {
            animal.bleed = 0.0;
        }
        animals::bleed(world, index, amount, events);
    }
}

/// A part of an animal's side, in the profile's own space: 0 at the tail to 1
/// at the nose, 0 at the top to 1 at the ground.
#[derive(Clone, Copy)]
enum Shape {
    Oval(f32, f32, f32, f32),
    Bar(f32, f32, f32, f32),
    Wedge([(f32, f32); 3]),
}

#[derive(Clone, Copy)]
enum Ink {
    Coat,
    Dark,
    Light,
    Pink,
}

/// A part: its shape, the place it counts as, and its color, or no color for
/// a place drawn nowhere (the heart, the shoulder).
#[derive(Clone, Copy)]
struct Part(Shape, Zone, Option<Ink>);

use Shape::{Bar, Oval, Wedge};

const DEER: &[Part] = &[
    Part(Bar(0.22, 0.55, 0.27, 0.97), Zone::Leg, Some(Ink::Dark)),
    Part(Bar(0.64, 0.55, 0.69, 0.97), Zone::Leg, Some(Ink::Dark)),
    Part(Oval(0.13, 0.33, 0.04, 0.07), Zone::Gut, Some(Ink::Light)),
    Part(Oval(0.43, 0.45, 0.29, 0.19), Zone::Gut, Some(Ink::Coat)),
    Part(Oval(0.45, 0.58, 0.20, 0.05), Zone::Gut, Some(Ink::Light)),
    Part(Oval(0.73, 0.31, 0.07, 0.15), Zone::Head, Some(Ink::Coat)),
    Part(Oval(0.84, 0.17, 0.09, 0.07), Zone::Head, Some(Ink::Coat)),
    Part(Oval(0.79, 0.07, 0.03, 0.05), Zone::Head, Some(Ink::Dark)),
    Part(Oval(0.92, 0.20, 0.04, 0.04), Zone::Head, Some(Ink::Dark)),
    Part(Bar(0.28, 0.57, 0.33, 1.0), Zone::Leg, Some(Ink::Coat)),
    Part(Bar(0.58, 0.57, 0.63, 1.0), Zone::Leg, Some(Ink::Coat)),
    Part(Oval(0.63, 0.38, 0.10, 0.14), Zone::Shoulder, None),
    Part(Oval(0.61, 0.50, 0.06, 0.08), Zone::Vitals, None),
];

const HOG: &[Part] = &[
    Part(Bar(0.25, 0.70, 0.30, 0.97), Zone::Leg, Some(Ink::Dark)),
    Part(Bar(0.66, 0.70, 0.71, 0.97), Zone::Leg, Some(Ink::Dark)),
    Part(Oval(0.10, 0.42, 0.03, 0.05), Zone::Gut, Some(Ink::Dark)),
    Part(Oval(0.45, 0.52, 0.34, 0.23), Zone::Gut, Some(Ink::Coat)),
    Part(Oval(0.48, 0.32, 0.26, 0.06), Zone::Gut, Some(Ink::Dark)),
    Part(Oval(0.83, 0.55, 0.12, 0.14), Zone::Head, Some(Ink::Coat)),
    Part(Oval(0.80, 0.37, 0.03, 0.06), Zone::Head, Some(Ink::Dark)),
    Part(Oval(0.95, 0.62, 0.04, 0.06), Zone::Head, Some(Ink::Pink)),
    Part(Bar(0.91, 0.66, 0.93, 0.74), Zone::Head, Some(Ink::Light)),
    Part(Bar(0.30, 0.70, 0.35, 1.0), Zone::Leg, Some(Ink::Coat)),
    Part(Bar(0.62, 0.70, 0.67, 1.0), Zone::Leg, Some(Ink::Coat)),
    Part(Oval(0.65, 0.45, 0.09, 0.15), Zone::Shoulder, None),
    Part(Oval(0.63, 0.58, 0.06, 0.08), Zone::Vitals, None),
];

const GATOR: &[Part] = &[
    Part(
        Wedge([(0.0, 0.58), (0.24, 0.42), (0.24, 0.70)]),
        Zone::Tail,
        Some(Ink::Coat),
    ),
    Part(Bar(0.33, 0.68, 0.38, 0.92), Zone::Leg, Some(Ink::Dark)),
    Part(Bar(0.62, 0.68, 0.67, 0.92), Zone::Leg, Some(Ink::Dark)),
    Part(Oval(0.43, 0.56, 0.22, 0.16), Zone::Gut, Some(Ink::Coat)),
    Part(Oval(0.43, 0.42, 0.18, 0.04), Zone::Gut, Some(Ink::Dark)),
    Part(Oval(0.43, 0.66, 0.17, 0.04), Zone::Gut, Some(Ink::Light)),
    Part(Oval(0.78, 0.58, 0.16, 0.09), Zone::Head, Some(Ink::Coat)),
    Part(Bar(0.70, 0.60, 0.94, 0.62), Zone::Head, Some(Ink::Dark)),
    Part(Oval(0.75, 0.47, 0.02, 0.04), Zone::Head, Some(Ink::Light)),
    Part(Bar(0.37, 0.70, 0.42, 0.96), Zone::Leg, Some(Ink::Coat)),
    Part(Bar(0.58, 0.70, 0.63, 0.96), Zone::Leg, Some(Ink::Coat)),
    Part(Oval(0.58, 0.52, 0.06, 0.10), Zone::Shoulder, None),
    Part(Oval(0.53, 0.58, 0.05, 0.07), Zone::Vitals, None),
];

/// The parts of a species' side, and the size of its box in the canvas.
fn profile(species: Species) -> (&'static [Part], Vec2) {
    match species {
        Species::Hog => (HOG, vec2(210.0, 120.0)),
        Species::Gator => (GATOR, vec2(300.0, 96.0)),
        _ => (DEER, vec2(220.0, 128.0)),
    }
}

fn colors(species: Species) -> [Color; 4] {
    let pink = Color::hex(0xd08a8a);
    match species {
        Species::Hog => [
            Color::hex(0x5d5a6e),
            Color::hex(0x2c2a36),
            Color::hex(0xe8e0cc),
            pink,
        ],
        Species::Gator => [
            Color::hex(0x4f6b3a),
            Color::hex(0x2a3a22),
            Color::hex(0xb8b48a),
            pink,
        ],
        _ => [
            Color::hex(0xa87a4a),
            Color::hex(0x5a3e26),
            Color::hex(0xe8dcc0),
            pink,
        ],
    }
}

/// The middle of the profile's box in the canvas this frame: the band's
/// middle, swaying if the animal was moving.
pub fn middle(open: &Open) -> Vec2 {
    let sway = open.sway;
    let (w, _) = <World as Game>::CANVAS_SIZE;
    let t = open.frame as f32 / 60.0;
    let (sx, sy) = if open.moving {
        (
            trig::sin(t * 4.2) * sway,
            trig::sin(t * 9.0).abs() * -sway * 0.4,
        )
    } else {
        (trig::sin(t * 1.3) * sway * 0.15, 0.0)
    };
    vec2(w as f32 / 2.0 + sx, BAND_TOP + BAND_HEIGHT / 2.0 + 6.0 + sy)
}

/// A point of the profile's own space in the canvas.
fn to_canvas(open: &Open, size: Vec2, middle: Vec2, (x, y): (f32, f32)) -> Vec2 {
    let x = if open.flip { 1.0 - x } else { x };
    middle + vec2((x - 0.5) * size.x, (y - 0.5) * size.y)
}

/// A point of the canvas in the profile's own space.
fn to_profile(open: &Open, size: Vec2, middle: Vec2, at: Vec2) -> (f32, f32) {
    let x = (at.x - middle.x) / size.x + 0.5;
    let y = (at.y - middle.y) / size.y + 0.5;
    (if open.flip { 1.0 - x } else { x }, y)
}

fn inside(shape: Shape, (x, y): (f32, f32)) -> bool {
    match shape {
        Oval(cx, cy, rx, ry) => {
            let dx = (x - cx) / rx;
            let dy = (y - cy) / ry;
            dx * dx + dy * dy <= 1.0
        }
        Bar(x0, y0, x1, y1) => x >= x0 && x <= x1 && y >= y0 && y <= y1,
        Wedge([a, b, c]) => {
            let side =
                |p: (f32, f32), q: (f32, f32)| (q.0 - p.0) * (y - p.1) - (q.1 - p.1) * (x - p.0);
            let (d1, d2, d3) = (side(a, b), side(b, c), side(c, a));
            let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
            let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
            !(neg && pos)
        }
    }
}

/// The place a point of the profile's space falls on: the head first, then
/// the heart, the shoulder, the body, the legs and the tail.
pub fn zone_in(species: Species, point: (f32, f32)) -> Zone {
    let (parts, _) = profile(species);
    for zone in [
        Zone::Head,
        Zone::Vitals,
        Zone::Shoulder,
        Zone::Gut,
        Zone::Leg,
        Zone::Tail,
    ] {
        if parts
            .iter()
            .any(|part| part.1 == zone && inside(part.0, point))
        {
            return zone;
        }
    }
    Zone::Miss
}

/// The place under a point of the canvas this frame.
pub fn zone_at(open: &Open, at: Vec2) -> Zone {
    let (_, size) = profile(open.species);
    let middle = middle(open);
    zone_in(open.species, to_profile(open, size, middle, at))
}

/// A point of the canvas on `zone` this frame: the middle of its first part,
/// or off the body for a miss.
pub fn middle_of(open: &Open, zone: Zone) -> Vec2 {
    let (parts, size) = profile(open.species);
    let middle = middle(open);
    let point = parts
        .iter()
        .rev()
        .find(|part| part.1 == zone)
        .map(|part| match part.0 {
            Oval(cx, cy, _, _) => (cx, cy),
            Bar(x0, y0, x1, y1) => ((x0 + x1) / 2.0, (y0 + y1) / 2.0),
            Wedge([a, b, c]) => ((a.0 + b.0 + c.0) / 3.0, (a.1 + b.1 + c.1) / 3.0),
        })
        .unwrap_or((0.5, -0.2));
    to_canvas(open, size, middle, point)
}

/// The view, over the hunt: a dark band, the animal's side, the time left,
/// and the place clicked with its word.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(open) = world.shot_view.open.as_ref() else {
        return;
    };
    let (w, _) = <World as Game>::CANVAS_SIZE;
    let w = w as f32;
    let band = Rect::new(0.0, BAND_TOP, w, BAND_HEIGHT);
    d.rect(band, Color::hex(0x1b2418).with_alpha(235))
        .tag("shot_view", open.animal);
    d.rect(
        Rect::new(0.0, BAND_TOP + BAND_HEIGHT - 34.0, w, 34.0),
        Color::hex(0x2a3322).with_alpha(235),
    );
    for y in [BAND_TOP, BAND_TOP + BAND_HEIGHT - 2.0] {
        d.rect(Rect::new(0.0, y, w, 2.0), CREAM.with_alpha(200));
    }
    let (parts, size) = profile(open.species);
    let middle = middle(open);
    let inks = colors(open.species);
    let flash = matches!(open.placed, Some((zone, _)) if zone != Zone::Miss)
        && open.linger + 4 > steps(world.tuning.shot_view.linger);
    for part in parts {
        let Some(ink) = part.2 else {
            continue;
        };
        let color = if flash { CREAM } else { inks[ink as usize] };
        match part.0 {
            Oval(cx, cy, rx, ry) => {
                let at = to_canvas(open, size, middle, (cx, cy));
                d.ellipse(at, rx * size.x, ry * size.y, color);
            }
            Bar(x0, y0, x1, y1) => {
                let a = to_canvas(open, size, middle, (x0, y0));
                let b = to_canvas(open, size, middle, (x1, y1));
                let rect = Rect::new(a.x.min(b.x), a.y, (b.x - a.x).abs(), b.y - a.y);
                d.rect(rect, color);
            }
            Wedge(points) => {
                let points: Vec<Vec2> = points
                    .iter()
                    .map(|&p| to_canvas(open, size, middle, p))
                    .collect();
                d.polygon(&points, color);
            }
        }
    }
    // The eye, so the head reads as one.
    let eye = match open.species {
        Species::Hog => (0.86, 0.50),
        Species::Gator => (0.75, 0.47),
        _ => (0.87, 0.15),
    };
    d.circle(to_canvas(open, size, middle, eye), 2.0, INK);

    // The time left, as a bar under the band.
    let full = steps(world.tuning.shot_view.window).max(1) as f32;
    let part = if open.placed.is_some() {
        0.0
    } else {
        open.left as f32 / full
    };
    let bar = Rect::new(w / 2.0 - 120.0, BAND_TOP + BAND_HEIGHT - 12.0, 240.0, 4.0);
    d.rect(bar, INK.with_alpha(200));
    d.rect(
        Rect::new(bar.x, bar.y, bar.w * part, bar.h),
        if part < 0.35 { RED } else { YELLOW },
    )
    .tag("shot_view_time", open.animal);

    match open.placed {
        None => {
            let text = "CLICK WHERE THE SHOT LANDS";
            let x = (w - text.len() as f32 * 8.0) / 2.0;
            say_small(d, vec2(x, BAND_TOP + 8.0), text, CREAM, "shot_view_hint");
        }
        Some((zone, at)) => {
            d.circle(at, 4.0, INK);
            d.circle(at, 3.0, RED).tag("shot_view_mark", open.animal);
            let word = zone.word();
            let x = (w - word.len() as f32 * 16.0) / 2.0;
            let color = match zone {
                Zone::Head | Zone::Vitals => YELLOW,
                Zone::Miss => crate::hud::GREY,
                _ => CREAM,
            };
            say(d, vec2(x, BAND_TOP + 8.0), word, color, "shot_view_word");
        }
    }
}

/// The word over the animal for a moment after the view closes, in the
/// world's own place.
pub fn draw_label(world: &World, d: &mut DrawList) {
    let Some(label) = world.shot_view.label.as_ref() else {
        return;
    };
    if world.shot_view.open.is_some() {
        return;
    }
    let Some(animal) = world.animals.iter().find(|a| a.id == label.animal) else {
        return;
    };
    let word = label.zone.word();
    let rise = (steps(1.0).saturating_sub(label.left)) as f32 * 0.2;
    let at = animal.pos + vec2(-(word.len() as f32) * 4.0, -22.0 - rise);
    say_small(d, at, word, CREAM, "shot_label");
}

/// The view's per-step rules: it is open only in the hunt, on a living animal
/// or with its place shown.
pub fn check(world: &World) -> Result<(), String> {
    if let Some(open) = &world.shot_view.open {
        if open.placed.is_none() && open.left == 0 {
            return Err("the shot view is open with no time left and no place".into());
        }
        if !(0.0..1.0).contains(&open.carry) {
            return Err(format!("the shot view's carry is {}", open.carry));
        }
    }
    for animal in &world.animals {
        if animal.bled < 0.0 || animal.bleed < 0.0 {
            return Err(format!("animal {} bleeds a negative amount", animal.id));
        }
    }
    Ok(())
}

/// The animal's side for a test: the place under a point of its own space.
pub fn place_of(animal: &Animal, point: (f32, f32)) -> Zone {
    zone_in(animal.species, point)
}
