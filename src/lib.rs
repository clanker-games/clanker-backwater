//! Backwater: a top-down swamp hunting game. M1 is the combat slice: one
//! clearing with a pond's edge, the shotgun and the knife, deer and a hog. M2
//! adds the ground, trail, brush, shallows, mud and a dock, each with its noise
//! and speed, splashes, and the gator in the pond.
//!
//! `World` holds the systems, a module each, and `step` and `draw` call them in a
//! fixed order. The design speaks yards and seconds and so does `tuning.toml`; the
//! world is in pixels, 4 to a yard (`YARD`). Its tests are in `tests/`, a file a
//! system. `cargo sim` runs it headless; `cargo play` opens its window.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

pub mod animals;
pub mod camera;
pub mod deer;
pub mod gator;
pub mod hog;
pub mod hud;
pub mod hunter;
pub mod noise;
pub mod scenarios;
pub mod terrain;
pub mod weapons;

use animals::{Animal, Species, SpeciesTable};
use camera::CameraTuning;
use hunter::{Hunter, HunterTuning};
use noise::{NoiseTuning, Noises};
use scenarios::ClearingTuning;
use terrain::TerrainTuning;
use weapons::{Arms, Weapon, WeaponsTuning};

/// Pixels a yard.
pub const YARD: f32 = 4.0;

/// Yards as pixels.
pub fn yd(yards: f32) -> f32 {
    yards * YARD
}

/// Seconds as a count of steps, at least one for any time above zero.
pub fn steps(seconds: f32) -> u32 {
    let n = (seconds * 60.0).round();
    if n < 1.0 && seconds > 0.0 {
        1
    } else {
        n.max(0.0) as u32
    }
}

/// The numbers a person tunes while watching.
///
/// `tuning.toml` is the only place the values live. It is embedded here as the
/// default, `play` watches it on disk, and `sim` replaces or overrides it per run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    /// The clear color, under the map.
    pub bg_color: Color,
    /// Where the game starts: a scenario of `scenarios.rs`.
    pub start: String,
    /// Draws every animal's rings in the window too, while the game is tuned.
    /// They are always in the debug layer, which `sim --overlay` shows.
    pub show_rings: bool,
    pub hunter: HunterTuning,
    pub noise: NoiseTuning,
    pub terrain: TerrainTuning,
    pub weapons: WeaponsTuning,
    pub camera: CameraTuning,
    pub clearing: ClearingTuning,
    pub species: SpeciesTable,
}

impl Default for Tuning {
    /// The embedded `tuning.toml`. Panics if that file is not a complete tuning,
    /// which any test that makes a world would catch.
    fn default() -> Self {
        match parse_tuning(include_str!("../tuning.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
}

/// A fact the game emits during a step.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// The hunter rolled.
    Rolled,
    /// Something hit the water hard enough to hear: the hunter rolling in it, or
    /// the gator lunging out of it.
    Splashed {
        x: f32,
        y: f32,
    },
    /// The shotgun fired, from `x`, `y`.
    Shot {
        x: f32,
        y: f32,
    },
    /// The knife slashed or thrust.
    Slashed,
    Thrust,
    /// A shell went into the shotgun.
    Loaded {
        shells: u32,
    },
    /// An animal was harmed: `damage` hit points.
    Hit {
        animal: u32,
        damage: f32,
    },
    /// An animal noticed something: the hunter, or a noise.
    Alerted {
        animal: u32,
    },
    /// An animal ran from something.
    Fled {
        animal: u32,
    },
    /// An animal went to look at a noise or at the hunter.
    Investigated {
        animal: u32,
    },
    /// A hog squared up, the warning before its charge.
    SquaredUp {
        animal: u32,
    },
    /// A hog charged, or a gator lunged.
    Charged {
        animal: u32,
    },
    /// A gator's bite held: the death roll begins.
    Seized {
        animal: u32,
    },
    /// The hunter rolled out of a gator's jaws.
    BrokeFree,
    /// An animal left the clearing for good.
    Left {
        animal: u32,
    },
    /// An animal came into the clearing.
    Arrived {
        animal: u32,
        species: Species,
    },
    /// An animal died: the reputation it earned and the loudest weapon of the
    /// encounter, which set the multiplier.
    Killed {
        animal: u32,
        species: Species,
        rep: u32,
        weapon: Weapon,
        clean: bool,
    },
    /// The hunter was hurt, and has `health` left.
    Hurt {
        health: u32,
    },
    /// The hunter died.
    Died,
    /// The clearing began again after a death.
    Restarted,
}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    pub ids: Ids,
    /// Steps since the world began or began again.
    pub tick: u32,
    pub map: Map,
    pub hunter: Hunter,
    pub arms: Arms,
    pub animals: Vec<Animal>,
    pub noises: Noises,
    /// The top-left of the view in the world, and the camera: the view in
    /// whole pixels.
    pub view: Vec2,
    pub camera: Vec2,
    /// Reputation earned, kept through deaths.
    pub rep: u32,
    /// Kills by species, kept through deaths.
    pub kills: Vec<(Species, u32)>,
    pub deaths: u32,
    /// Steps until the next animal may arrive, while the clearing is short of one.
    pub arrive_in: u32,
    /// The input of the last step, for `newly_pressed`.
    pub prev_input: Input,
    /// Cosmetic bursts: dust, blood.
    pub bursts: Vec<Burst>,
}

impl World {
    /// The map's extent in the world.
    pub fn map_rect(&self) -> Rect {
        let (cw, ch) = self.map.cell_size();
        let (x, y) = self.map.at();
        Rect::new(
            x as f32,
            y as f32,
            (self.map.width() * cw) as f32,
            (self.map.height() * ch) as f32,
        )
    }

    /// The animal with this id, if it is still in the world.
    pub fn animal(&self, id: u32) -> Option<&Animal> {
        self.animals.iter().find(|animal| animal.id == id)
    }

    /// The clearing again after a death, with the reputation and the kills kept.
    fn restart(&mut self, events: &mut Vec<Event>) {
        let seed = u64::from(self.rng.u32()) | (u64::from(self.deaths) << 32);
        let mut fresh = World::new(seed, self.tuning.clone());
        fresh.rep = self.rep;
        fresh.kills = std::mem::take(&mut self.kills);
        fresh.deaths = self.deaths;
        *self = fresh;
        events.push(Event::Restarted);
    }
}

impl Game for World {
    const NAME: &'static str = "backwater";
    const TITLE: &'static str = "Backwater";
    /// 640×360 at 4 pixels a yard, the screen 160 by 90 yards (design, "On
    /// Clanker Engine").
    const CANVAS_SIZE: (u32, u32) = (640, 360);
    /// The mouse aims and attacks.
    const POINTER: bool = true;
    /// Shift sneaks, and the digits and the wheel swap weapons.
    const KEYS: bool = true;

    /// Every file in `assets/`, by its path from that folder, embedded with
    /// `include_bytes!`. A test fails on a file there that this list leaves out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile {
            name: "palette.txt",
            bytes: include_bytes!("../assets/palette.txt"),
        },
        AssetFile {
            name: "figures.sprites",
            bytes: include_bytes!("../assets/figures.sprites"),
        },
        AssetFile {
            name: "clearing.sprites",
            bytes: include_bytes!("../assets/clearing.sprites"),
        },
        AssetFile {
            name: "clearing.map",
            bytes: include_bytes!("../assets/clearing.map"),
        },
        AssetFile {
            name: "sounds.toml",
            bytes: include_bytes!("../assets/sounds.toml"),
        },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let map = Map::load::<Self>("clearing");
        let mut world = World {
            rng: Rng::new(seed),
            hunter: Hunter::new(Vec2::ZERO, &tuning.hunter),
            arms: Arms::new(&tuning.weapons),
            tuning,
            ids: Ids::default(),
            tick: 0,
            map,
            animals: Vec::new(),
            noises: Noises::default(),
            view: Vec2::ZERO,
            camera: Vec2::ZERO,
            rep: 0,
            kills: Vec::new(),
            deaths: 0,
            arrive_in: 0,
            prev_input: Input::default(),
            bursts: Vec::new(),
        };
        let start = world.tuning.start.clone();
        scenarios::build(&mut world, &start);
        world.view = camera::target(&world, world.hunter.pos());
        world.camera = vec2(world.view.x.round(), world.view.y.round());
        world
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev_input);
        self.tick += 1;
        self.bursts.retain(|burst| !burst.finished(self.tick));
        self.noises.begin_step(&self.tuning.noise);

        if self.hunter.dead {
            self.hunter.dead_for += 1;
            if pressed.start && self.hunter.dead_for > steps(0.5) {
                self.restart(events);
                return;
            }
            // The animals go on about their business round the body.
            animals::step(self, events);
            self.prev_input = *input;
            return;
        }

        let map_rect = self.map_rect();
        hunter::step(
            &mut self.hunter,
            input,
            &self.prev_input,
            &self.map,
            map_rect,
            self.camera,
            &self.tuning.hunter,
            &self.tuning.terrain,
            &mut self.noises,
            events,
        );
        weapons::step(self, input, &pressed, events);
        animals::step(self, events);
        scenarios::refill(self, events);
        camera::follow(self);
        self.prev_input = *input;
    }

    fn draw(&self, d: &mut DrawList) {
        d.clear(self.tuning.bg_color);
        d.camera(self.camera);
        d.tiles(&self.map);
        noise::draw(&self.noises, self.tick, &self.tuning.noise, d);
        animals::draw_shadows(self, d);
        hunter::draw_shadow(&self.hunter, d);
        animals::draw(self, d);
        hunter::draw(&self.hunter, &self.arms, d);
        weapons::draw(&self.arms, self.tick, d);
        for burst in &self.bursts {
            burst.draw(d, self.tick);
        }
        animals::draw_marks(self, d);
        animals::draw_rings(self, d);
        d.camera(Vec2::ZERO);
        hud::draw(self, d);
    }

    fn draw_cursor(&self, _seat: u32, pointer: Option<(i32, i32)>, d: &mut DrawList) {
        hud::draw_cursor(self, pointer, d);
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        let area = self.map_rect();
        let pos = self.hunter.pos();
        if !area.contains(pos) {
            return Err(format!(
                "the hunter is off the map at {:.1},{:.1}",
                pos.x, pos.y
            ));
        }
        if self.hunter.health > self.tuning.hunter.health {
            return Err(format!(
                "the hunter has {} health, over the most",
                self.hunter.health
            ));
        }
        if self.hunter.stamina < 0.0 || self.hunter.stamina > self.tuning.hunter.stamina + 0.001 {
            return Err(format!(
                "the hunter's stamina is {:.2}",
                self.hunter.stamina
            ));
        }
        if let Some(id) = self.hunter.held_by
            && self
                .animal(id)
                .is_none_or(|animal| animal.state != animals::State::DeathRoll)
        {
            return Err(format!(
                "the hunter is held by {id}, which is not in its death roll"
            ));
        }
        if self.arms.shells > self.tuning.weapons.shells {
            return Err(format!("the shotgun holds {} shells", self.arms.shells));
        }
        if let Some(burst) = self.bursts.iter().find(|burst| burst.finished(self.tick)) {
            return Err(format!(
                "a finished burst is kept, from step {}",
                burst.start
            ));
        }
        animals::check(self)
    }

    fn sound(event: &Event) -> Option<&'static str> {
        match event {
            Event::Shot { .. } => Some("shotgun"),
            Event::Slashed => Some("slash"),
            Event::Thrust => Some("thrust"),
            Event::Loaded { .. } => Some("reload"),
            Event::Hurt { .. } | Event::Died => Some("hurt"),
            Event::Rolled => Some("roll"),
            Event::Splashed { .. } => Some("splash"),
            _ => None,
        }
    }

    fn sound_at(event: &Event) -> Option<(f32, f32)> {
        match *event {
            Event::Shot { x, y } | Event::Splashed { x, y } => Some((x, y)),
            _ => None,
        }
    }

    fn ear(&self, _seat: u32) -> Option<(f32, f32)> {
        let (w, h) = Self::CANVAS_SIZE;
        Some((
            self.camera.x + w as f32 / 2.0,
            self.camera.y + h as f32 / 2.0,
        ))
    }
}
