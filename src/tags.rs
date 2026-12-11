//! Tags and the Warden (design, "Progression", M5).
//!
//! A species needs its tag before it may be killed. A tag is bought once, at
//! prep, with cash from the hauls; some want reputation first, the Warden's
//! trust. The rabbit and the deer come with the license: a row whose `tag` is 0
//! is free. Killing an animal with no tag is poaching. The Warden is a man at
//! the launch, not someone met in the swamp: at the return he takes the whole
//! haul of a hunt that poached, lawful kills too. The first offenses of a save,
//! `warnings` of them, are warnings, and then he takes only the bodies poached.
//! After that, accidents count: a shot that spreads into a hog behind a deer is
//! poaching all the same. A death means no meeting with him. The journal is
//! never taken.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::{Species, SpeciesTable};
use crate::hunt::{Bank, Take};
use crate::{Event, World};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WardenTuning {
    /// Offenses of a save that are only warnings, before he takes whole hauls.
    pub warnings: u32,
    /// Seconds the word after a kill with no tag stays on the screen.
    pub notice_time: f32,
}

/// Whether the hunter may kill a species: it came with the license, or its
/// tag was bought.
pub fn tagged(bank: &Bank, table: &SpeciesTable, species: Species) -> bool {
    table.of(species).tag == 0 || bank.tags.contains(&species)
}

/// The species whose tags are sold, in the species' order.
pub fn for_sale(table: &SpeciesTable) -> Vec<Species> {
    Species::ALL
        .into_iter()
        .filter(|species| table.of(*species).tag > 0)
        .collect()
}

/// Species the hunter may not kill yet.
pub fn untagged(bank: &Bank, table: &SpeciesTable) -> Vec<Species> {
    Species::ALL
        .into_iter()
        .filter(|species| !tagged(bank, table, *species))
        .collect()
}

/// What prep offers for a species' tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// It came with the license.
    Licensed,
    /// Bought already.
    Owned,
    /// To be had for this much.
    Buy(u32),
    /// Short of cash: the price.
    Short(u32),
    /// The Warden wants this much reputation first.
    NeedRep(u32),
}

pub fn offer(bank: &Bank, table: &SpeciesTable, species: Species) -> Offer {
    let row = table.of(species);
    if row.tag == 0 {
        Offer::Licensed
    } else if bank.tags.contains(&species) {
        Offer::Owned
    } else if bank.rep < row.tag_rep {
        Offer::NeedRep(row.tag_rep)
    } else if bank.cash < row.tag {
        Offer::Short(row.tag)
    } else {
        Offer::Buy(row.tag)
    }
}

/// A tag bought, if it is to be had: true if it was.
pub fn buy(world: &mut World, species: Species, events: &mut Vec<Event>) -> bool {
    let Offer::Buy(cost) = offer(&world.bank, &world.tuning.species, species) else {
        return false;
    };
    let bank = &mut world.bank;
    bank.cash -= cost;
    bank.tags.push(species);
    bank.tags.sort();
    events.push(Event::TagBought { species, cost });
    true
}

/// A kill with no tag: noted for the Warden, and said on the screen.
pub fn poached(world: &mut World, animal: u32, species: Species, events: &mut Vec<Event>) {
    world.poached.push((species, world.tick));
    events.push(Event::Poached { animal, species });
}

/// What the Warden said at the launch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// A warning: only the bodies poached taken.
    Warned { poached: u32 },
    /// The whole haul taken.
    Seized { poached: u32 },
}

/// The Warden at the return: the haul split into what is sold and what he
/// takes, and his word, if the hunt poached. Counts the offense in the bank.
pub fn judge(
    bank: &mut Bank,
    tuning: &WardenTuning,
    haul: Vec<Take>,
    poached: u32,
) -> (Vec<Take>, Vec<Take>, Option<Verdict>) {
    if poached == 0 {
        return (haul, Vec::new(), None);
    }
    if bank.warnings < tuning.warnings {
        bank.warnings += 1;
        let (seized, kept): (Vec<Take>, Vec<Take>) =
            haul.into_iter().partition(|take| take.poached);
        return (kept, seized, Some(Verdict::Warned { poached }));
    }
    bank.seizures += 1;
    (Vec::new(), haul, Some(Verdict::Seized { poached }))
}

/// Where the Warden stands: on the landing, beside the post.
pub fn warden_at(world: &World) -> Vec2 {
    world.launch + vec2(10.0, -14.0)
}

/// The Warden: a man in khaki and a flat hat, at the landing, facing the
/// clearing.
pub fn draw_warden(world: &World, d: &mut DrawList) {
    let at = warden_at(world);
    d.ellipse(at + vec2(2.0, 3.0), 7.0, 5.0, Color::BLACK)
        .blend(Blend::Darker)
        .tag("warden", 0);
    // Shoulders, arms at the sides, and the hat's brim and crown over the head.
    d.ellipse(at, 7.0, 5.0, Color::hex(0x7d6449))
        .tag("warden", 0);
    d.circle(at + vec2(0.0, 0.0), 5.0, Color::hex(0x5e4a3c))
        .tag("warden", 0);
    d.circle(at + vec2(0.0, -0.5), 3.0, Color::hex(0xa08257))
        .tag("warden", 0);
    // The badge, on the chest toward the clearing.
    d.rect(
        Rect::new(at.x + 3.0, at.y + 1.0, 2.0, 2.0),
        Color::hex(0xe8b83f),
    )
    .tag("warden", 0);
}

/// What must never be true of the tags.
pub fn check(world: &World) -> Result<(), String> {
    let tags = &world.bank.tags;
    for (i, species) in tags.iter().enumerate() {
        if tags[i + 1..].contains(species) {
            return Err(format!("the {} tag is held twice", species.name()));
        }
    }
    Ok(())
}
