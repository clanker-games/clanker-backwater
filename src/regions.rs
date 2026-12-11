//! The regions (design, "Progression", M7): Cattail Shallows, where every
//! game starts, Cypress Bayou at 500 reputation and Blackwater at 2,000. Each
//! is a map of its own with two or three boat launches, picked at prep with
//! the part of the day and the launch.
//!
//! Cattail Shallows is the clearing of M1 to M6, and who is out there is the
//! part of the day's (`daytime.rs`). The other two say for themselves who is
//! out in each part, and which species are enraged: those whose place is
//! farther than `deep` yards from the launch the hunt set out from. In
//! Blackwater `deep` is 0 and every species is listed, so everything there is
//! enraged. An enraged animal's row is under the `enraged` variant of
//! `tuning.toml`, the one mechanism of `daytime::Variant`: quicker to commit,
//! bolder, open for less time after its move, harder to kill, worth more, and
//! its warning never shorter than `telegraph_min`.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::Species;
use crate::daytime::{Out, Part};
use crate::hunt::{Bank, Launch};
use crate::{World, yd};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Region {
    #[default]
    Shallows,
    Bayou,
    Blackwater,
}

impl Region {
    pub const ALL: [Region; 3] = [Region::Shallows, Region::Bayou, Region::Blackwater];

    pub fn name(self) -> &'static str {
        match self {
            Region::Shallows => "CATTAIL SHALLOWS",
            Region::Bayou => "CYPRESS BAYOU",
            Region::Blackwater => "BLACKWATER",
        }
    }

    /// Its name on prep's button.
    pub fn short(self) -> &'static str {
        match self {
            Region::Shallows => "SHALLOWS",
            Region::Bayou => "BAYOU",
            Region::Blackwater => "BLACKWATER",
        }
    }

    /// The map it is drawn on, in `assets/`.
    pub fn map(self) -> &'static str {
        match self {
            Region::Shallows => "clearing",
            Region::Bayou => "bayou",
            Region::Blackwater => "blackwater",
        }
    }

    pub fn index(self) -> usize {
        match self {
            Region::Shallows => 0,
            Region::Bayou => 1,
            Region::Blackwater => 2,
        }
    }

    /// Its launches, in the order prep lists them. Each names one of the map's
    /// three launch spawns, as the clearing's do (`hunt::LAUNCHES`).
    pub fn launches(self) -> &'static [Launch] {
        match self {
            Region::Shallows => &crate::hunt::LAUNCHES,
            Region::Bayou => &BAYOU,
            Region::Blackwater => &BLACKWATER,
        }
    }
}

const BAYOU: [Launch; 3] = [
    Launch {
        spawn: "launch",
        name: "OLD FERRY",
        angle: 0.0,
    },
    Launch {
        spawn: "launch_north",
        name: "NORTH CUT",
        angle: std::f32::consts::FRAC_PI_2,
    },
    Launch {
        spawn: "launch_south",
        name: "SOUTH CUT",
        angle: -std::f32::consts::FRAC_PI_2,
    },
];

const BLACKWATER: [Launch; 2] = [
    Launch {
        spawn: "launch",
        name: "SUNK LANDING",
        angle: 0.0,
    },
    Launch {
        spawn: "launch_north",
        name: "BLACK SLOUGH",
        angle: std::f32::consts::FRAC_PI_2,
    },
];

/// Who is out in each part of the day, in a region that says so.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartsOut {
    pub dawn: Out,
    pub day: Out,
    pub dusk: Out,
    pub night: Out,
}

impl PartsOut {
    pub fn of(&self, part: Part) -> Out {
        match part {
            Part::Dawn => self.dawn,
            Part::Day => self.day,
            Part::Dusk => self.dusk,
            Part::Night => self.night,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionTuning {
    /// Reputation the bar wants before it tells of the way in.
    pub opens: u32,
    /// The species enraged here, and the yards from the launch past which
    /// they are: 0 is all of them.
    #[serde(default)]
    pub enraged: Vec<Species>,
    #[serde(default)]
    pub deep: f32,
    /// Who is out in each part; left out, the part of the day's own counts.
    #[serde(default)]
    pub out: Option<PartsOut>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionsTuning {
    pub shallows: RegionTuning,
    pub bayou: RegionTuning,
    pub blackwater: RegionTuning,
}

impl RegionsTuning {
    pub fn of(&self, region: Region) -> &RegionTuning {
        match region {
            Region::Shallows => &self.shallows,
            Region::Bayou => &self.bayou,
            Region::Blackwater => &self.blackwater,
        }
    }
}

/// Whether the bank's reputation has opened a region.
pub fn open(bank: &Bank, tuning: &RegionsTuning, region: Region) -> bool {
    bank.rep >= tuning.of(region).opens
}

/// Who the region has out in a part, if it says.
pub fn out(world: &World, part: Part) -> Option<Out> {
    world
        .tuning
        .regions
        .of(world.region)
        .out
        .as_ref()
        .map(|out| out.of(part))
}

/// Whether an animal of a species put at `at` is enraged: in a hunt, a species
/// the region lists, farther than its `deep` from the launch.
pub fn enraged(world: &World, species: Species, at: Vec2) -> bool {
    if world.scenario != "hunt" {
        return false;
    }
    let here = world.tuning.regions.of(world.region);
    here.enraged.contains(&species) && at.distance(world.launch) >= yd(here.deep)
}

/// What must never be true of the regions.
pub fn check(world: &World) -> Result<(), String> {
    if world.region != Region::Shallows
        && world.phase != crate::hunt::Phase::Prep
        && !open(&world.bank, &world.tuning.regions, world.region)
    {
        return Err(format!(
            "a hunt in {} with {} reputation, under its {}",
            world.region.name(),
            world.bank.rep,
            world.tuning.regions.of(world.region).opens
        ));
    }
    if world.launch_index >= world.region.launches().len() {
        return Err(format!(
            "launch {} of {}, which has {}",
            world.launch_index,
            world.region.name(),
            world.region.launches().len()
        ));
    }
    Ok(())
}
