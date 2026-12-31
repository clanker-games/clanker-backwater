//! Backwater: a top-down swamp hunting game. M1 is the combat slice: one
//! clearing with a pond's edge, the shotgun and the knife, deer and a hog. M2
//! adds the ground, trail, brush, shallows, mud and a dock, each with its noise
//! and speed, splashes, and the gator in the pond. M3 makes it a hunt: prep and
//! the loadout of two, the boat launch, the haul, the return to the bank, death
//! that loses the haul, a save, and the scoped rifle. M4 brings the wind and
//! scent: a wind a hunt that carries the hunter's scent downwind, the grass toss
//! that shows it, mudding up, the deer led by its nose, and the swamp rabbit. M5
//! gives cash its use and the swamp its law: tags bought at prep, the Warden at
//! the launch who takes a poacher's haul, and granddaddy's journal, filled in by
//! what the hunter sees the animals do. M6 brings the time of day: dawn,
//! midday, dusk and night, picked at prep with the launch and moving on as the
//! hunt goes, each with who is out and how they act, and night's dark under the
//! engine's lights. M7 is the deep swamp: Cypress Bayou and Blackwater,
//! opened by reputation, enraged animals, the cottonmouth and the turtle, the
//! revolver and the spear, and the trap, the bait and the call. M8 is the
//! trophies: the notables, the named three, the trail cameras and the bar's
//! wall.
//!
//! `World` holds the systems, a module each, and `step` and `draw` call them in a
//! fixed order. The design speaks yards and seconds and so does `tuning.toml`; the
//! world is in pixels, 4 to a yard (`YARD`). Its tests are in `tests/`, a file a
//! system. `cargo sim` runs it headless; `cargo play` opens its window.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

pub mod animals;
pub mod camera;
pub mod canopy;
pub mod cover;
pub mod daytime;
pub mod deer;
pub mod gator;
pub mod hog;
pub mod hud;
pub mod hunt;
pub mod hunter;
pub mod impact;
pub mod journal;
pub mod menu;
pub mod noise;
pub mod prep;
pub mod regions;
pub mod revolver;
pub mod rifle;
pub mod scenarios;
pub mod scent;
pub mod shot_view;
pub mod spear;
pub mod tags;
pub mod terrain;
pub mod tools;
pub mod trophies;
pub mod voices;
pub mod weapons;
pub mod wind;

use animals::{Animal, Species, SpeciesTable};
use camera::CameraTuning;
use daytime::{DaytimeTuning, Part};
use hunt::{Bank, HuntTuning, Phase, Take};
use hunter::{Hunter, HunterTuning};
use journal::{Jot, JournalTuning};
use noise::{NoiseTuning, Noises};
use prep::Prep;
use regions::Region;
use rifle::RifleTuning;
use scenarios::ClearingTuning;
use scent::ScentTuning;
use tags::{Verdict, WardenTuning};
use terrain::TerrainTuning;
use weapons::{Arms, Weapon, WeaponsTuning};
use wind::{Wind, WindTuning};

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
    /// Where the game starts: `prep`, the game, or a scenario of `scenarios.rs`.
    pub start: String,
    /// Draws every animal's rings in the window too, while the game is tuned.
    /// They are always in the debug layer, which `sim --overlay` shows.
    pub show_rings: bool,
    pub hunter: HunterTuning,
    pub noise: NoiseTuning,
    pub terrain: TerrainTuning,
    /// Animals hidden deep in the woods and the brush, and the tells.
    pub cover: cover::CoverTuning,
    pub weapons: WeaponsTuning,
    /// How a hit feels: the freeze, the flash, the shove, the shake.
    pub impact: impact::ImpactTuning,
    pub shot_view: shot_view::ShotViewTuning,
    pub rifle: RifleTuning,
    /// M7's revolver and spear.
    pub revolver: revolver::RevolverTuning,
    pub spear: spear::SpearTuning,
    pub hunt: HuntTuning,
    pub wind: WindTuning,
    pub scent: ScentTuning,
    pub daytime: DaytimeTuning,
    pub warden: WardenTuning,
    pub journal: JournalTuning,
    pub camera: CameraTuning,
    pub clearing: ClearingTuning,
    /// The trap, the bait and the call (M7).
    pub tools: tools::ToolsTuning,
    /// The regions (M7): when each opens, who is out there, who is enraged.
    pub regions: regions::RegionsTuning,
    /// An enraged animal's row, against its species' (M7).
    pub enraged: daytime::Variant,
    /// The notables, the named three, the cameras and the wall (M8).
    pub trophies: trophies::TrophiesTuning,
    pub voices: voices::VoicesTuning,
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

/// A footfall's sound: a sneak's is soft anywhere; a walk's or a sprint's is
/// the ground's.
pub fn step_sound(gait: hunter::Gait, ground: terrain::Ground) -> &'static str {
    use terrain::Ground;
    if gait == hunter::Gait::Sneak {
        return "step_soft";
    }
    match ground {
        Ground::Water | Ground::Shallows => "step_water",
        Ground::Mud => "step_mud",
        Ground::Boardwalk => "step_wood",
        Ground::Brush => "step_brush",
        Ground::Grass | Ground::Woods | Ground::Trail => "step",
    }
}

/// A fact the game emits during a step.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// The hunter rolled.
    Rolled,
    /// An animal's voice, from where it stands (`voices.rs`).
    Voice {
        sound: &'static str,
        x: f32,
        y: f32,
    },
    /// A clip of the swamp's background, with no place.
    Ambient {
        sound: &'static str,
    },
    /// A footfall: once a stride, in this gait, on this ground.
    Stepped {
        gait: hunter::Gait,
        ground: terrain::Ground,
    },
    /// Something hit the water hard enough to hear: the hunter rolling in it, or
    /// the gator lunging out of it.
    Splashed {
        x: f32,
        y: f32,
    },
    /// A scoped rifle shot placed on an animal in the side view.
    Placed {
        animal: u32,
        zone: shot_view::Zone,
    },
    /// A gun fired, from `x`, `y`.
    Shot {
        x: f32,
        y: f32,
        weapon: Weapon,
    },
    /// The rifle's bolt closed on the next round.
    BoltWorked,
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
    /// A bird flew up out of the cover an animal is hidden in.
    Flushed {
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
    /// A cottonmouth's bite put venom in the hunter: `doses` harms to come
    /// (M7).
    Envenomed {
        animal: u32,
        doses: u32,
    },
    /// A dose of venom came due.
    VenomHurt,
    /// A trap set, bait put down and a call made (M7), where; a trap sprung
    /// on an animal.
    SetTrap {
        x: f32,
        y: f32,
    },
    Baited {
        x: f32,
        y: f32,
    },
    Called {
        x: f32,
        y: f32,
    },
    TrapSprung {
        animal: u32,
    },
    /// The spear thrown (M7), stuck in an animal, fallen to the ground, gone
    /// with an animal that left, and pulled out or picked up again.
    Threw,
    Speared {
        animal: u32,
    },
    SpearFell {
        x: f32,
        y: f32,
    },
    SpearLost,
    PulledSpear {
        animal: Option<u32>,
    },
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
    /// The clearing began again after a death, in a scenario start.
    Restarted,
    /// At prep, a weapon picked for the loadout, or put back.
    Picked {
        weapon: Weapon,
    },
    PutBack {
        weapon: Weapon,
    },
    /// The boat put in at the launch with this loadout: a hunt began.
    Launched {
        loadout: [Weapon; 2],
    },
    /// A body taken into the haul, and what it will bring.
    Took {
        animal: u32,
        species: Species,
        rep: u32,
        cash: u32,
    },
    /// Home at the launch with the haul: its bodies, reputation and cash banked.
    Returned {
        taken: u32,
        rep: u32,
        cash: u32,
    },
    /// The haul carried, lost with the hunter.
    HaulLost {
        taken: u32,
        rep: u32,
        cash: u32,
    },
    /// Back to prep, after a return or a death.
    Prepping,
    /// The wind shifted: the compass degrees it now blows from, and its strength.
    WindShifted {
        from: f32,
        strength: f32,
    },
    /// A pinch of grass tossed up to read the wind.
    Tossed,
    /// Mud from the bank smeared on, to cut the scent.
    MuddedUp,
    /// At prep, a species' tag bought, for `cost` dollars.
    TagBought {
        species: Species,
        cost: u32,
    },
    /// An animal killed with no tag for its species.
    Poached {
        animal: u32,
        species: Species,
    },
    /// The Warden at the launch, after a hunt that poached: a warning, which
    /// takes only the bodies poached, or the whole haul taken. `seized` bodies
    /// taken; `poached` kills with no tag.
    Warden {
        warned: bool,
        poached: u32,
        seized: u32,
    },
    /// The journal took a new entry, from something seen on the screen.
    Wrote {
        species: Species,
        note: journal::Note,
    },
    /// The journal opened at a page, and closed.
    JournalOpened {
        page: u32,
    },
    JournalClosed,
    /// In a hunt, the clock came round to a new part of the day.
    TimeChanged {
        part: Part,
    },
    /// At prep, the part of the day or the launch picked for the hunt.
    PickedTime {
        part: Part,
    },
    PickedLaunch {
        launch: u32,
    },
    /// At prep, the region picked (M7).
    PickedRegion {
        region: Region,
    },
    /// At prep, a region's trail camera bought (M8), its photos opened, the
    /// bar's wall opened, and either closed.
    CameraBought {
        region: Region,
        cost: u32,
    },
    PhotosOpened {
        region: Region,
    },
    WallOpened,
    LookClosed,
    /// A trophy banked at the launch: its photo goes up on the wall.
    Mounted {
        trophy: trophies::Trophy,
    },
}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    /// The hunt's supplies (M7).
    pub tools: tools::Tools,
    /// The animals' voices and the background.
    pub voices: voices::Voices,
    pub ids: Ids,
    /// Prep, the hunt or home, and the step it began on.
    pub phase: Phase,
    pub phase_at: u32,
    /// The scenario the hunt in hand began from: `hunt` from the launch, or one
    /// a start names.
    pub scenario: String,
    /// What is kept between hunts, and saved.
    pub bank: Bank,
    /// The bodies carried, and those the last return sold, for its screen.
    pub haul: Vec<Take>,
    pub ledger: Vec<Take>,
    /// Kills with no tag this hunt, taken or not, with the step of each; at the
    /// last return, the bodies the Warden took, and his word.
    pub poached: Vec<(Species, u32)>,
    pub seized: Vec<Take>,
    pub verdict: Option<Verdict>,
    /// The journal's page while it is open, and the page it opens at.
    pub reading: Option<usize>,
    pub page: usize,
    /// Entries newly written, shown for a moment.
    pub jots: Vec<Jot>,
    /// Bodies lost at the last death, and whether the death has been counted.
    pub lost: u32,
    pub mourned: bool,
    pub prep: Prep,
    /// The boat launch: where it is, and which of its region's launches it is.
    pub launch: Vec2,
    pub launch_index: usize,
    /// The region the map is of (M7).
    pub region: Region,
    /// The part of the day the hunt began in, or prep's pick (M6); the clock
    /// moves it on (`daytime::part`).
    pub daytime: Part,
    /// The wind of the hunt, rolled as the world begins, so prep shows it.
    pub wind: Wind,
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
    /// Steps until the next animal may arrive, while the clearing is short of one.
    pub arrive_in: u32,
    /// The input of the last step, for `newly_pressed`.
    pub prev_input: Input,
    /// Cosmetic bursts: dust, blood.
    pub bursts: Vec<Burst>,
    /// What became of the trophy animals this hunt, for the day's end, and
    /// the camera or the wall open at prep (M8).
    #[serde(default)]
    pub outcomes: Vec<trophies::Outcome>,
    #[serde(default)]
    pub looking: Option<trophies::Look>,
    /// Birds in the air, put up out of cover by hidden animals.
    #[serde(default)]
    pub flushes: Vec<cover::Flush>,
    /// The hit freeze, the camera's shake and the red edge of a hurt.
    #[serde(default)]
    pub feel: impact::Feel,
    /// The rifle's scoped shot placed in a side view (`shot_view.rs`).
    #[serde(default)]
    pub shot_view: shot_view::ShotView,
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

    /// A species' row as the time of day has it now.
    pub fn row(&self, species: Species) -> animals::SpeciesTuning {
        daytime::row(&self.tuning, daytime::part(self), species)
    }

    /// An animal's row: its species' as the time of day has it now, and
    /// enraged if it is (M7).
    pub fn row_of(&self, animal: &Animal) -> animals::SpeciesTuning {
        let mut row = self.row(animal.species);
        if animal.enraged {
            self.tuning.enraged.apply(&mut row);
        }
        if let Some(trophy) = animal.trophy {
            trophies::apply(&self.tuning.trophies, trophy, &mut row);
        }
        row
    }

    /// The map of a region, the launch put at its launch `index` or its first.
    fn put_in(&mut self, region: Region, index: usize) {
        self.region = region;
        self.map = Map::load::<Self>(region.map());
        let (index, launch) = launch_of(&self.map, region, index);
        self.launch_index = index;
        self.launch = launch;
        self.hunter.place(launch);
    }

    /// A world from a seed, the bank kept, at prep or in the scenario `start`.
    pub fn begin(seed: u64, tuning: Tuning, bank: Bank, start: &str) -> World {
        // A hunt and prep take the region, the part of the day and the launch
        // the bank last had picked, a region the reputation has not opened
        // falling back to the shallows; the scenarios run in the shallows at
        // the tuning's part, from the first launch, as M1 to M5 did.
        let (region, daytime, launch_index) = if start == "prep" || start == "hunt" {
            let region = if regions::open(&bank, &tuning.regions, bank.region) {
                bank.region
            } else {
                Region::Shallows
            };
            (region, bank.daytime, bank.launch)
        } else {
            (Region::Shallows, tuning.daytime.start, 0)
        };
        let map = Map::load::<Self>(region.map());
        let (launch_index, launch) = launch_of(&map, region, launch_index);
        let phase = if start == "prep" {
            Phase::Prep
        } else {
            Phase::Hunt
        };
        let wind = Wind::roll(seed, &tuning.wind);
        let mut world = World {
            rng: Rng::new(seed),
            hunter: Hunter::new(launch, &tuning.hunter),
            arms: Arms::new(&tuning.weapons, tuning.revolver.rounds, bank.loadout),
            prep: Prep::new(bank.loadout, daytime, region, launch_index),
            tools: tools::Tools::new(&tuning.tools),
            voices: voices::Voices::new(seed),
            tuning,
            ids: Ids::default(),
            phase,
            phase_at: 0,
            scenario: start.to_string(),
            bank,
            haul: Vec::new(),
            ledger: Vec::new(),
            poached: Vec::new(),
            seized: Vec::new(),
            verdict: None,
            reading: None,
            page: 0,
            jots: Vec::new(),
            lost: 0,
            mourned: false,
            launch,
            launch_index,
            region,
            daytime,
            wind,
            tick: 0,
            map,
            animals: Vec::new(),
            noises: Noises::default(),
            view: Vec2::ZERO,
            camera: Vec2::ZERO,
            arrive_in: 0,
            prev_input: Input::default(),
            bursts: Vec::new(),
            outcomes: Vec::new(),
            looking: None,
            flushes: Vec::new(),
            feel: impact::Feel::default(),
            shot_view: shot_view::ShotView::default(),
        };
        if phase == Phase::Hunt {
            scenarios::build(&mut world, start);
            if start == "hunt" {
                trophies::put_out(&mut world, seed);
            }
        }
        world.view = camera::target(&world, world.hunter.pos());
        world.camera = vec2(world.view.x.round(), world.view.y.round());
        world
    }

    /// The seed of the next world: drawn from this one, and the run's count.
    fn next_seed(&mut self) -> u64 {
        let runs = self.bank.hunts + self.bank.deaths;
        u64::from(self.rng.u32()) | (u64::from(runs) << 32)
    }

    /// A new world from this one, the bank and the tuning kept.
    fn renew(&mut self, start: &str, input: &Input) {
        let seed = self.next_seed();
        let bank = self.bank.clone();
        let mut fresh = World::begin(seed, self.tuning.clone(), bank, start);
        fresh.prev_input = *input;
        *self = fresh;
    }
}

/// Launch `index` of a region in its map, or its first if the map lacks it,
/// and where its landing is.
fn launch_of(map: &Map, region: Region, index: usize) -> (usize, Vec2) {
    let index = if hunt::launch_point(map, region, index).is_some() {
        index
    } else {
        0
    };
    let at = hunt::launch_point(map, region, index).unwrap_or_else(|| {
        let (cw, ch) = map.cell_size();
        vec2(
            (map.width() * cw) as f32 / 2.0,
            (map.height() * ch) as f32 / 2.0,
        )
    });
    (index, at)
}

/// The hunter's plume: in the debug layer always, and in the window too while
/// `show_rings` is set.
fn draw_plume(world: &World, d: &mut DrawList) {
    if world.hunter.dead || world.phase != Phase::Hunt {
        return;
    }
    let plume = scent::plume(
        world.hunter.pos(),
        &world.wind,
        &world.tuning.wind,
        &world.tuning.scent,
    );
    let points = plume.outline();
    let color = Color::hex(0x6f9a4e);
    if world.tuning.show_rings {
        d.stroke(&points, 1.0, color.with_alpha(110))
            .closed()
            .tag("plume", 0);
    }
    d.debug()
        .stroke(&points, 1.0, color)
        .closed()
        .tag("plume", 0);
}

impl World {
    /// One step of the world past the journal, the freeze and the shot view.
    /// `first` is the first of this step's events, for the systems that read
    /// them: earlier than the end where the shot view placed a shot this frame.
    fn run(&mut self, input: &Input, pressed: Input, events: &mut Vec<Event>, first: usize) {
        self.tick += 1;
        self.bursts.retain(|burst| !burst.finished(self.tick));
        self.noises.begin_step(&self.tuning.noise);

        match self.phase {
            Phase::Prep => {
                if prep::step(self, &pressed, events) {
                    if let Some(loadout) = self.prep.loadout() {
                        self.bank.loadout = loadout;
                    }
                    self.bank.daytime = self.prep.part;
                    self.bank.launch = self.prep.launch;
                    self.bank.region = self.prep.region;
                    let loadout = self.bank.loadout;
                    // The hunt has the wind prep showed.
                    let wind = self.wind.clone();
                    self.renew("hunt", input);
                    self.wind = wind;
                    events.push(Event::Launched { loadout });
                    return;
                }
                // Another region picked: its map, and its first launch.
                if self.prep.region != self.region {
                    let region = self.prep.region;
                    self.put_in(region, self.prep.launch);
                    self.prep.launch = self.launch_index;
                }
                self.prev_input = *input;
                return;
            }
            Phase::Home => {
                if pressed.start && hunt::screen_done(self) {
                    self.renew("prep", input);
                    events.push(Event::Prepping);
                    return;
                }
                self.prev_input = *input;
                return;
            }
            Phase::Hunt => {}
        }

        self.wind.step(self.tick, &self.tuning.wind, events);
        daytime::step(self, events);
        if self.hunter.dead {
            hunt::died(self, events);
            self.hunter.dead_for += 1;
            if pressed.start && self.hunter.dead_for > steps(self.tuning.hunt.screen_wait) {
                if self.tuning.start == "prep" {
                    self.renew("prep", input);
                    events.push(Event::Prepping);
                } else {
                    let scenario = self.scenario.clone();
                    self.renew(&scenario, input);
                    events.push(Event::Restarted);
                }
                return;
            }
            // The animals go on about their business round the body.
            animals::step(self, events);
            impact::step(self, first, events);
            voices::step(self, first, events);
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
        let mut pressed = pressed;
        if hunt::interact(self, &pressed, events) {
            pressed.b = false;
        }
        if self.phase != Phase::Hunt {
            self.prev_input = *input;
            return;
        }
        wind::toss(self, &pressed, events);
        weapons::step(self, input, &pressed, events);
        tools::step(self, &pressed, events);
        animals::step(self, events);
        impact::step(self, first, events);
        shot_view::after(self, events);
        if self.hunter.dead {
            hunt::died(self, events);
        }
        scenarios::refill(self, events);
        camera::follow(self);
        cover::step(self, first, events);
        journal::watch(self, first, events);
        voices::step(self, first, events);
        self.prev_input = *input;
    }

    /// The swamp with all that is in it and the light on it, and nothing of
    /// the hunt's readouts: at prep the ground alone. The menu has it behind it.
    pub(crate) fn draw_swamp(&self, d: &mut DrawList) {
        d.clear(self.tuning.bg_color);
        // The camera shakes at a hit, a kill and a hurt (`impact.rs`).
        let camera = self.camera + impact::shake(self);
        d.camera(camera);
        d.tiles(&self.map);
        let (w, h) = Self::CANVAS_SIZE;
        let view = Rect::new(self.camera.x, self.camera.y, w as f32, h as f32);
        canopy::draw(self, view, d);
        hunt::draw_launch(self, d);
        if self.phase == Phase::Prep {
            return;
        }
        terrain::draw_shine(&self.map, view, self.tick, d);
        tags::draw_warden(self, d);
        // Out of full day the world is under the lights (M6), and the noise,
        // the shots, the eyes and the marks are drawn over them, unlit, so the
        // dark hides no warning.
        let lit = daytime::lit(&daytime::light(self));
        if !lit {
            noise::draw(&self.noises, self.tick, &self.tuning.noise, d);
        }
        animals::draw_shadows(self, d);
        hunter::draw_shadow(&self.hunter, d);
        // Under the trees the hunter is drawn under the ring's crowns, and the
        // animals over them, as they always are over the trees.
        let under = canopy::ring(self).is_some();
        if under {
            hunter::draw(&self.hunter, &self.arms, d);
            canopy::draw_ring(self, view, d);
        }
        animals::draw(self, d);
        cover::draw_rustles(self, d);
        trophies::draw_bubbles(self, d);
        tools::draw(self, d);
        spear::draw(self, d);
        if !under {
            hunter::draw(&self.hunter, &self.arms, d);
        }
        cover::draw_flushes(self, d);
        if !lit {
            weapons::draw(&self.arms, self.tick, d);
        }
        for burst in &self.bursts {
            burst.draw(d, self.tick);
        }
        wind::draw_drift(self, d);
        daytime::draw_light(self, d);
        daytime::draw_glow(self, d);
        if lit {
            noise::draw(&self.noises, self.tick, &self.tuning.noise, d);
            weapons::draw(&self.arms, self.tick, d);
            daytime::draw_eyes(self, d);
        }
        animals::draw_marks(self, d);
        shot_view::draw_label(self, d);
        trophies::draw_names(self, d);
        animals::draw_rings(self, d);
        draw_plume(self, d);
    }

    fn draw_world(&self, d: &mut DrawList) {
        self.draw_swamp(d);
        d.camera(Vec2::ZERO);
        if self.phase == Phase::Prep {
            prep::draw(self, d);
            trophies::draw(self, d);
            journal::draw(self, d);
            return;
        }
        impact::draw_edge(self, d);
        if self.phase == Phase::Home {
            hud::draw_home(self, d);
        } else {
            hud::draw(self, d);
            journal::draw_jots(self, d);
            shot_view::draw(self, d);
        }
        journal::draw(self, d);
    }
}

impl Game for World {
    const NAME: &'static str = "backwater";
    const TITLE: &'static str = "Backwater";
    const MENU: MenuLook = menu::LOOK;
    const ICON: Option<&'static [u8]> = Some(include_bytes!("../icon.png"));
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
            name: "bayou.map",
            bytes: include_bytes!("../assets/bayou.map"),
        },
        AssetFile {
            name: "blackwater.map",
            bytes: include_bytes!("../assets/blackwater.map"),
        },
        AssetFile {
            name: "sounds.toml",
            bytes: include_bytes!("../assets/sounds.toml"),
        },
        AssetFile {
            name: "bird_flush.wav",
            bytes: include_bytes!("../assets/bird_flush.wav"),
        },
        AssetFile {
            name: "dawn_swamp_1.wav",
            bytes: include_bytes!("../assets/dawn_swamp_1.wav"),
        },
        AssetFile {
            name: "dawn_swamp_2.wav",
            bytes: include_bytes!("../assets/dawn_swamp_2.wav"),
        },
        AssetFile {
            name: "dawn_swamp_3.wav",
            bytes: include_bytes!("../assets/dawn_swamp_3.wav"),
        },
        AssetFile {
            name: "dawn_swamp_4.wav",
            bytes: include_bytes!("../assets/dawn_swamp_4.wav"),
        },
        AssetFile {
            name: "day_insects_1.wav",
            bytes: include_bytes!("../assets/day_insects_1.wav"),
        },
        AssetFile {
            name: "day_insects_2.wav",
            bytes: include_bytes!("../assets/day_insects_2.wav"),
        },
        AssetFile {
            name: "day_insects_3.wav",
            bytes: include_bytes!("../assets/day_insects_3.wav"),
        },
        AssetFile {
            name: "day_insects_4.wav",
            bytes: include_bytes!("../assets/day_insects_4.wav"),
        },
        AssetFile {
            name: "deer_alarm.wav",
            bytes: include_bytes!("../assets/deer_alarm.wav"),
        },
        AssetFile {
            name: "game_call.wav",
            bytes: include_bytes!("../assets/game_call.wav"),
        },
        AssetFile {
            name: "gator_bellow_1.wav",
            bytes: include_bytes!("../assets/gator_bellow_1.wav"),
        },
        AssetFile {
            name: "gator_bellow_2.wav",
            bytes: include_bytes!("../assets/gator_bellow_2.wav"),
        },
        AssetFile {
            name: "gator_hiss.wav",
            bytes: include_bytes!("../assets/gator_hiss.wav"),
        },
        AssetFile {
            name: "hog_grunt_1.wav",
            bytes: include_bytes!("../assets/hog_grunt_1.wav"),
        },
        AssetFile {
            name: "hog_grunt_2.wav",
            bytes: include_bytes!("../assets/hog_grunt_2.wav"),
        },
        AssetFile {
            name: "hog_grunt_3.wav",
            bytes: include_bytes!("../assets/hog_grunt_3.wav"),
        },
        AssetFile {
            name: "hog_grunt_4.wav",
            bytes: include_bytes!("../assets/hog_grunt_4.wav"),
        },
        AssetFile {
            name: "hog_grunt_5.wav",
            bytes: include_bytes!("../assets/hog_grunt_5.wav"),
        },
        AssetFile {
            name: "hog_grunt_6.wav",
            bytes: include_bytes!("../assets/hog_grunt_6.wav"),
        },
        AssetFile {
            name: "hog_squeal.wav",
            bytes: include_bytes!("../assets/hog_squeal.wav"),
        },
        AssetFile {
            name: "night_frogs_1.wav",
            bytes: include_bytes!("../assets/night_frogs_1.wav"),
        },
        AssetFile {
            name: "night_frogs_2.wav",
            bytes: include_bytes!("../assets/night_frogs_2.wav"),
        },
        AssetFile {
            name: "night_frogs_3.wav",
            bytes: include_bytes!("../assets/night_frogs_3.wav"),
        },
        AssetFile {
            name: "night_frogs_4.wav",
            bytes: include_bytes!("../assets/night_frogs_4.wav"),
        },
        AssetFile {
            name: "night_insects_1.wav",
            bytes: include_bytes!("../assets/night_insects_1.wav"),
        },
        AssetFile {
            name: "night_insects_2.wav",
            bytes: include_bytes!("../assets/night_insects_2.wav"),
        },
        AssetFile {
            name: "night_insects_3.wav",
            bytes: include_bytes!("../assets/night_insects_3.wav"),
        },
        AssetFile {
            name: "night_insects_4.wav",
            bytes: include_bytes!("../assets/night_insects_4.wav"),
        },
        AssetFile {
            name: "snake_hiss.wav",
            bytes: include_bytes!("../assets/snake_hiss.wav"),
        },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let mut bank = Bank::new(&tuning.hunt);
        bank.daytime = tuning.daytime.start;
        let start = tuning.start.clone();
        World::begin(seed, tuning, bank, &start)
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev_input);
        // The open journal, and at prep the open camera or wall (M8), hold
        // the world still: no step passes.
        if trophies::step(self, &pressed, events) || journal::step(self, &pressed, events) {
            self.prev_input = *input;
            return;
        }
        // A hit freeze holds the hunt still a few steps; the input waits, so a
        // button pressed in it counts as pressed after.
        if self.phase == Phase::Hunt && impact::frozen(self) {
            return;
        }
        // The rifle's shot view (`shot_view.rs`): the hunt goes on slowed
        // behind it, the hunter's hands off but for the scope, until the shot
        // is placed and shown.
        if self.phase == Phase::Hunt && shot_view::is_open(self) {
            let hands = shot_view::hands_off(self);
            let first = events.len();
            if shot_view::step(self, input, &pressed, events) {
                self.prev_input = hands;
                let none = hands.newly_pressed(&hands);
                self.run(&hands, none, events, first);
            }
            self.prev_input = *input;
            return;
        }
        let first = events.len();
        self.run(input, pressed, events, first);
    }

    fn draw(&self, d: &mut DrawList) {
        self.draw_world(d);
    }

    fn draw_menu(&self, _seat: u32, menu: &MenuView, d: &mut DrawList) {
        menu::draw(self, menu, d);
    }

    fn draw_cursor(&self, _seat: u32, pointer: Option<(i32, i32)>, d: &mut DrawList) {
        d.camera(Vec2::ZERO);
        hud::draw_cursor(self, pointer, d);
    }

    /// The launcher's time played (the engine's A226) leaves out the hunt's
    /// results and the death screen, which wait for `start` with nothing
    /// played. Prep and the open journal are play.
    fn in_play(&self, _seat: u32) -> bool {
        self.phase != Phase::Home && !self.hunter.dead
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
        if self.hunter.mud > steps(self.tuning.scent.mud_time) {
            return Err(format!("the hunter has {} steps of mud", self.hunter.mud));
        }
        canopy::check(self)?;
        cover::check(self)?;
        hunt::check(self)?;
        regions::check(self)?;
        spear::check(self)?;
        tools::check(self)?;
        daytime::check(self)?;
        tags::check(self)?;
        journal::check(self)?;
        wind::check(self)?;
        trophies::check(self)?;
        impact::check(self)?;
        shot_view::check(self)?;
        animals::check(self)
    }

    fn sound(event: &Event) -> Option<&'static str> {
        match event {
            Event::Shot {
                weapon: Weapon::Rifle,
                ..
            } => Some("rifle"),
            Event::Shot {
                weapon: Weapon::Revolver,
                ..
            } => Some("revolver"),
            Event::Shot { .. } => Some("shotgun"),
            Event::Stepped { gait, ground } => Some(step_sound(*gait, *ground)),
            Event::BoltWorked => Some("bolt"),
            Event::Slashed => Some("slash"),
            Event::Hit { .. } => Some("hit"),
            Event::Thrust => Some("thrust"),
            Event::Loaded { .. } => Some("reload"),
            Event::Hurt { .. } | Event::Died => Some("hurt"),
            Event::Rolled => Some("roll"),
            Event::Splashed { .. } => Some("splash"),
            Event::Seized { .. } => Some("seized"),
            Event::Threw => Some("throw"),
            Event::Speared { .. } => Some("spear_hit"),
            Event::SpearFell { .. } => Some("spear_fall"),
            Event::PulledSpear { .. } => Some("pull"),
            Event::SetTrap { .. } => Some("trap_set"),
            Event::TrapSprung { .. } => Some("trap_snap"),
            Event::Baited { .. } => Some("bait"),
            Event::Called { .. } => Some("game_call"),
            Event::Voice { sound, .. } | Event::Ambient { sound } => Some(sound),
            Event::MuddedUp => Some("mud"),
            Event::Tossed => Some("toss"),
            Event::Took { .. } => Some("take"),
            Event::Launched { .. } => Some("launch"),
            Event::Returned { .. } | Event::TagBought { .. } | Event::CameraBought { .. } => {
                Some("coin")
            }
            Event::Poached { .. } | Event::Warden { .. } => Some("warden"),
            Event::Wrote { .. } => Some("write"),
            Event::JournalOpened { .. }
            | Event::JournalClosed
            | Event::PhotosOpened { .. }
            | Event::WallOpened
            | Event::LookClosed => Some("page"),
            Event::Picked { .. }
            | Event::PutBack { .. }
            | Event::PickedTime { .. }
            | Event::PickedLaunch { .. }
            | Event::PickedRegion { .. } => Some("tick"),
            _ => None,
        }
    }

    fn sound_at(event: &Event) -> Option<(f32, f32)> {
        match *event {
            Event::Shot { x, y, .. }
            | Event::Splashed { x, y }
            | Event::SpearFell { x, y }
            | Event::SetTrap { x, y }
            | Event::Baited { x, y }
            | Event::Called { x, y }
            | Event::Voice { x, y, .. } => Some((x, y)),
            _ => None,
        }
    }

    /// A save after a return home, which banks the haul, after a death, which
    /// counts it (design, "On Clanker Engine": saving at the launch), and after
    /// a tag bought.
    fn saves(event: &Event) -> bool {
        matches!(
            event,
            Event::Returned { .. }
                | Event::Died
                | Event::TagBought { .. }
                | Event::CameraBought { .. }
        )
    }

    /// Three save slots and the engine's title screen (the engine's A147).
    const SLOTS: u32 = 3;

    fn save(&self) -> Option<Save> {
        Some(Save::of(&self.bank))
    }

    /// A slot's line on the title screen: the hunts come home from and the
    /// cash in the bank.
    fn summary(&self) -> Option<String> {
        Some(format!("Hunts {}, ${}", self.bank.hunts, self.bank.cash))
    }

    /// `new`, with the bank put back.
    fn load(seed: u64, tuning: Tuning, save: &Save) -> Result<Self, String> {
        let bank: Bank = save.read()?;
        let [first, second] = bank.loadout;
        if first == second {
            return Err(format!("the saved loadout is the {first:?} twice"));
        }
        let start = tuning.start.clone();
        Ok(World::begin(seed, tuning, bank, &start))
    }

    fn ear(&self, _seat: u32) -> Option<(f32, f32)> {
        let (w, h) = Self::CANVAS_SIZE;
        Some((
            self.camera.x + w as f32 / 2.0,
            self.camera.y + h as f32 / 2.0,
        ))
    }
}
