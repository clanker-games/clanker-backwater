//! The time of day (design, "Conditions", M6): dawn, day, dusk and night.
//!
//! The hunter picks the part a hunt starts in at prep, and the clock moves on
//! one part each `part_time` of the hunt, night into dawn again. Each part says
//! who is out (`out`, how many of each the hunt holds and the clearing refills
//! to) and lays a variant over their rows: deer peak at dawn and dusk and are
//! bedded in the brush or the trees and hair-triggered at midday; hogs are bolder at night
//! and roam the open ground; the gator suns on the bank at midday, plain to
//! see, and hunts from the water after dark. A kill at night earns `rep` times
//! more. The light is the part's too: the ambient where no lamp reaches, the
//! hunter's lamp and its beam, the boat's lantern, and the eyes that shine back
//! at the lamp out of the dark, drawn over the dark so an animal's stare is
//! never hidden (pillar 1). The light changes over the last `fade` seconds of
//! a part.
//!
//! A variant (`Variant`) is the design's one mechanism for a layer over a
//! species' row: a few numbers times or plus the row, and three ways of acting
//! the row may switch on. Time of day is its first use; enraged and notable
//! animals (M7, M8) are the same thing with other numbers.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::{Species, SpeciesTable, SpeciesTuning, State};
use crate::hunt::Phase;
use crate::{Event, World, steps, yd};

/// The four parts of the day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    #[default]
    Dawn,
    Day,
    Dusk,
    Night,
}

impl Part {
    pub const ALL: [Part; 4] = [Part::Dawn, Part::Day, Part::Dusk, Part::Night];

    pub fn name(self) -> &'static str {
        match self {
            Part::Dawn => "DAWN",
            Part::Day => "MIDDAY",
            Part::Dusk => "DUSK",
            Part::Night => "NIGHT",
        }
    }

    pub fn index(self) -> usize {
        match self {
            Part::Dawn => 0,
            Part::Day => 1,
            Part::Dusk => 2,
            Part::Night => 3,
        }
    }

    /// The part `n` after this one, night into dawn.
    pub fn after(self, n: u32) -> Part {
        Part::ALL[(self.index() + n as usize) % 4]
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DaytimeTuning {
    /// The part a new game's prep offers first, and the part every scenario
    /// but the hunt runs in.
    pub start: Part,
    /// Seconds of a hunt a part lasts before the next.
    pub part_time: f32,
    /// Seconds at the end of a part over which the light turns to the next's.
    pub fade: f32,
    pub dawn: PartTuning,
    pub day: PartTuning,
    pub dusk: PartTuning,
    pub night: PartTuning,
}

impl DaytimeTuning {
    pub fn of(&self, part: Part) -> &PartTuning {
        match part {
            Part::Dawn => &self.dawn,
            Part::Day => &self.day,
            Part::Dusk => &self.dusk,
            Part::Night => &self.night,
        }
    }
}

/// One part of the day: its light, who is out, and the variants over the rows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartTuning {
    /// The light where no lamp reaches: white is full day, black no light.
    pub ambient: Color,
    /// A color added over the whole lit view, so the low sun warms what the
    /// ambient alone can only darken: dusk's water then reads red, not grey.
    /// None adds nothing.
    #[serde(default)]
    pub glow: Option<Color>,
    /// Yards the hunter's lamp lights round the hunter; 0 is no lamp.
    pub lamp: f32,
    /// Yards the lamp's beam reaches the way the hunter aims, and degrees to
    /// each side of it; 0 is no beam.
    pub beam: f32,
    pub beam_angle: f32,
    /// Yards the lantern on the boat lights, so the way home can be found.
    pub lantern: f32,
    /// Yards from the hunter inside which an animal's eyes shine back out of
    /// the dark when it faces the hunter; 0 is none.
    pub eyeshine: f32,
    /// Reputation times this for a kill made in this part.
    pub rep: f32,
    /// How many of each the hunt holds, and the clearing refills to.
    pub out: Out,
    #[serde(default)]
    pub deer: Variant,
    #[serde(default)]
    pub hog: Variant,
    #[serde(default)]
    pub gator: Variant,
    #[serde(default)]
    pub rabbit: Variant,
    #[serde(default)]
    pub cottonmouth: Variant,
    #[serde(default)]
    pub turtle: Variant,
}

impl PartTuning {
    pub fn variant(&self, species: Species) -> &Variant {
        match species {
            Species::Deer => &self.deer,
            Species::Hog => &self.hog,
            Species::Gator => &self.gator,
            Species::Rabbit => &self.rabbit,
            Species::Cottonmouth => &self.cottonmouth,
            Species::Turtle => &self.turtle,
        }
    }
}

/// How many of each species are out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Out {
    pub deer: u32,
    pub hogs: u32,
    pub gators: u32,
    pub rabbits: u32,
    /// M7's: none where left out.
    #[serde(default)]
    pub cottonmouths: u32,
    #[serde(default)]
    pub turtles: u32,
}

impl Out {
    pub fn of(&self, species: Species) -> u32 {
        match species {
            Species::Deer => self.deer,
            Species::Hog => self.hogs,
            Species::Gator => self.gators,
            Species::Rabbit => self.rabbits,
            Species::Cottonmouth => self.cottonmouths,
            Species::Turtle => self.turtles,
        }
    }
}

/// A layer over a species' row (design, "Animals"): times (`aware`, `react`,
/// `hearing`, `recover`, `hp`, `wander`, `rep`, `cash`, `charge`) or plus
/// (`scent`, `aggression`, `telegraph`), a floor under the telegraph
/// (`telegraph_min`, M7's enraged), and three ways of acting switched on. A
/// field left out changes nothing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Variant {
    pub aware: f32,
    pub react: f32,
    /// Its hearing, of a splash too.
    pub hearing: f32,
    pub scent: f32,
    pub aggression: f32,
    pub telegraph: f32,
    pub recover: f32,
    pub hp: f32,
    pub wander: f32,
    pub rep: f32,
    pub cash: f32,
    /// The speed of its charge or lunge (M7: the cottonmouth cold at dawn and
    /// at night).
    pub charge: f32,
    /// The least its telegraph may be after this layer, in seconds: so a
    /// layer that shortens the warning never takes it away (pillar 1).
    pub telegraph_min: f32,
    /// Lying up in cover: it does not wander off while unaware.
    pub bedded: bool,
    /// The gator's: out on the bank in the sun while unaware.
    pub basking: bool,
    /// Runs at what would only put it on alert.
    pub skittish: bool,
    /// Runs at its first alert, off the map if it noticed the hunter (M8's
    /// notables).
    pub wary: bool,
}

impl Default for Variant {
    fn default() -> Self {
        Variant {
            aware: 1.0,
            react: 1.0,
            hearing: 1.0,
            scent: 0.0,
            aggression: 0.0,
            telegraph: 0.0,
            recover: 1.0,
            hp: 1.0,
            wander: 1.0,
            rep: 1.0,
            cash: 1.0,
            charge: 1.0,
            telegraph_min: 0.0,
            bedded: false,
            basking: false,
            skittish: false,
            wary: false,
        }
    }
}

impl Variant {
    /// The row with this layer over it.
    pub fn apply(&self, row: &mut SpeciesTuning) {
        row.aware *= self.aware;
        row.react *= self.react;
        row.hearing *= self.hearing;
        row.splash *= self.hearing;
        row.scent = (row.scent + self.scent).max(0.0);
        row.aggression += self.aggression;
        row.telegraph = (row.telegraph + self.telegraph)
            .max(self.telegraph_min.min(row.telegraph))
            .max(0.0);
        row.charge *= self.charge;
        row.recover *= self.recover;
        row.hp *= self.hp;
        row.wander *= self.wander;
        row.rep = (row.rep as f32 * self.rep).round() as u32;
        row.cash = (row.cash as f32 * self.cash).round() as u32;
        row.bedded |= self.bedded;
        row.basking |= self.basking;
        row.skittish |= self.skittish;
        row.wary |= self.wary;
    }
}

/// The part the world is in: at prep, the one picked; in a hunt, the one it
/// began in moved on by the clock.
pub fn part(world: &World) -> Part {
    if world.phase == Phase::Prep {
        return world.daytime;
    }
    world.daytime.after(parts_past(world))
}

/// Whole parts gone by since the hunt began.
fn parts_past(world: &World) -> u32 {
    let length = steps(world.tuning.daytime.part_time).max(1);
    world.tick / length
}

/// A species' row as the part of the day has it.
pub fn row(tuning: &crate::Tuning, part: Part, species: Species) -> SpeciesTuning {
    let mut row = tuning.species.of(species).clone();
    tuning.daytime.of(part).variant(species).apply(&mut row);
    row
}

/// Every species' row as the part has it.
pub fn rows(tuning: &crate::Tuning, part: Part) -> SpeciesTable {
    let mut table = tuning.species.clone();
    for species in Species::ALL {
        tuning
            .daytime
            .of(part)
            .variant(species)
            .apply(table.of_mut(species));
    }
    table
}

/// Reputation times this for a kill now.
pub fn rep(world: &World) -> f32 {
    world.tuning.daytime.of(part(world)).rep
}

/// How many of each are out now. The `clearing` scenario keeps the clearing's
/// own counts, as M1 to M5 had them; the hunt takes the part's in the first
/// region, and the region's own for the part in the others (M7,
/// `regions.rs`).
pub fn out(world: &World) -> Out {
    if world.scenario == "hunt" {
        let part = part(world);
        return crate::regions::out(world, part)
            .unwrap_or_else(|| world.tuning.daytime.of(part).out);
    }
    let clearing = &world.tuning.clearing;
    Out {
        deer: clearing.deer,
        hogs: clearing.hogs,
        gators: clearing.gators,
        rabbits: clearing.rabbits,
        cottonmouths: 0,
        turtles: 0,
    }
}

/// The clock's step in a hunt: a new part said when it comes.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let length = steps(world.tuning.daytime.part_time).max(1);
    if world.tick > 0 && world.tick.is_multiple_of(length) {
        events.push(Event::TimeChanged { part: part(world) });
    }
}

/// The light now: the part's, turning to the next's over its last `fade`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub ambient: Color,
    pub glow: Color,
    pub lamp: f32,
    pub beam: f32,
    pub beam_angle: f32,
    pub lantern: f32,
    pub eyeshine: f32,
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn mix_color(a: Color, b: Color, t: f32) -> Color {
    let channel = |x: u8, y: u8| mix(f32::from(x), f32::from(y), t).round() as u8;
    Color::rgb(channel(a.r, b.r), channel(a.g, b.g), channel(a.b, b.b))
}

pub fn light(world: &World) -> Light {
    let tuning = &world.tuning.daytime;
    let now = part(world);
    let here = tuning.of(now);
    let mut t = 0.0;
    if world.phase != Phase::Prep {
        let length = steps(tuning.part_time).max(1);
        let fade = steps(tuning.fade).min(length);
        let into = world.tick % length;
        if fade > 0 && into + fade > length {
            t = (into + fade - length) as f32 / fade as f32;
        }
    }
    let next = tuning.of(now.after(1));
    Light {
        ambient: mix_color(here.ambient, next.ambient, t),
        glow: mix_color(
            here.glow.unwrap_or(Color::BLACK),
            next.glow.unwrap_or(Color::BLACK),
            t,
        ),
        lamp: mix(here.lamp, next.lamp, t),
        beam: mix(here.beam, next.beam, t),
        beam_angle: mix(here.beam_angle, next.beam_angle, t),
        lantern: mix(here.lantern, next.lantern, t),
        eyeshine: mix(here.eyeshine, next.eyeshine, t),
    }
}

/// Whether the part darkens the world at all: an ambient short of white.
pub fn lit(light: &Light) -> bool {
    light.ambient.r < 255 || light.ambient.g < 255 || light.ambient.b < 255
}

/// The part's glow over the lit view, added after the light layer and before
/// the marks, so what warns is never tinted. Nothing where there is none.
pub fn draw_glow(world: &World, d: &mut DrawList) {
    let glow = light(world).glow;
    if glow == Color::BLACK {
        return;
    }
    let (w, h) = <World as Game>::CANVAS_SIZE;
    d.rect(
        Rect::new(world.camera.x, world.camera.y, w as f32, h as f32),
        glow,
    )
    .blend(Blend::Add)
    .tag("glow", 0);
}

/// The light layer over the world drawn so far: the ambient, the hunter's lamp
/// and beam, and the boat's lantern. Nothing at full day.
pub fn draw_light(world: &World, d: &mut DrawList) {
    let light = light(world);
    if !lit(&light) {
        return;
    }
    d.lights(light.ambient);
    if light.lantern > 0.0 {
        let at = crate::hunt::boat_at(world);
        d.light(at, yd(light.lantern), Color::rgb(255, 200, 120))
            .bands(5)
            .dither()
            .tag("lantern", 0);
    }
    if world.hunter.dead {
        return;
    }
    let pos = world.hunter.pos();
    // Under the trees, the canopy round him lets his light through.
    let shade = crate::canopy::shade(world, yd(light.lamp.max(light.beam)));
    let map = shade.as_ref().unwrap_or(&world.map);
    if light.lamp > 0.0 {
        d.light(pos, yd(light.lamp), Color::rgb(235, 225, 200))
            .bands(5)
            .dither()
            .shadows(map)
            .tag("lamp", 0);
    }
    if light.beam > 0.0 {
        d.light(pos, yd(light.beam), Color::rgb(240, 235, 210))
            .bands(6)
            .dither()
            .cone(world.hunter.aim, light.beam_angle.to_radians())
            .shadows(map)
            .tag("beam", 0);
    }
}

/// Eyes that shine back out of the dark: an animal alive, inside `eyeshine`
/// yards and facing the hunter, two dots over the dark. The gator's are red.
pub fn draw_eyes(world: &World, d: &mut DrawList) {
    let light = light(world);
    if light.eyeshine <= 0.0 || world.hunter.dead {
        return;
    }
    let pos = world.hunter.pos();
    for animal in &world.animals {
        if animal.state == State::Dead || animal.under > 0 {
            continue;
        }
        let to = pos - animal.pos;
        if to.length() > yd(light.eyeshine) || to.length() < 0.5 {
            continue;
        }
        if to.normalized().dot(animal.facing()) < 0.3 {
            continue;
        }
        let row = world.tuning.species.of(animal.species);
        let face = animal.facing();
        let side = face.perpendicular();
        let head = animal.pos + face * yd(row.radius) * 0.7;
        let color = if animal.species == Species::Gator {
            Color::hex(0xff6a3a)
        } else {
            Color::hex(0xd8f07a)
        };
        for s in [-1.0, 1.0] {
            let at = head + side * 2.0 * s;
            d.rect(Rect::centered(at, 2.0, 2.0), color)
                .tag("eyes", animal.id);
        }
    }
}

/// What must never be true of the clock.
pub fn check(world: &World) -> Result<(), String> {
    let light = light(world);
    for (name, value) in [
        ("lamp", light.lamp),
        ("beam", light.beam),
        ("lantern", light.lantern),
        ("eyeshine", light.eyeshine),
    ] {
        if !value.is_finite() || value < 0.0 {
            return Err(format!("the {name} is {value}"));
        }
    }
    Ok(())
}
