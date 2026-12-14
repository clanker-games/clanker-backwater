//! The screen over the clearing: health, stamina, the weapon in hand and its
//! shells or its bolt, the bank and the haul, what `b` would do, the way back to
//! the boat, the species with no tag and the word after a poaching (M5), and
//! the word after a death; and the screen back at the launch, with the Warden's.
//! Drawn with the camera at zero, in the canvas's own pixels, at text scale 2 so
//! it reads at 640×360 as plain text does at 320×180.

use engine::prelude::*;

use crate::World;
use crate::animals::Species;
use crate::hunt::{self, Reach};
use crate::weapons::Weapon;

pub const INK: Color = Color::hex(0x1a1c2c);
pub const CREAM: Color = Color::hex(0xf2efe0);
pub const RED: Color = Color::hex(0xd4594a);
pub const RED_DARK: Color = Color::hex(0xa3343a);
pub const YELLOW: Color = Color::hex(0xe8b83f);
pub const GREY: Color = Color::hex(0x6b6e78);

/// Text with a shadow under it, so it reads over grass and water alike.
pub fn say(d: &mut DrawList, at: Vec2, text: &str, color: Color, tag: &'static str) {
    d.text_scaled(at + vec2(2.0, 2.0), text.to_string(), 2, INK)
        .tag(tag, 0);
    d.text_scaled(at, text.to_string(), 2, color).tag(tag, 0);
}

/// The same at text scale 1, for the lesser lines.
pub fn say_small(d: &mut DrawList, at: Vec2, text: &str, color: Color, tag: &'static str) {
    d.text(at + vec2(1.0, 1.0), text.to_string(), INK)
        .tag(tag, 0);
    d.text(at, text.to_string(), color).tag(tag, 0);
}

/// The x that centers `chars` characters of `width` pixels each on the canvas.
fn centered(chars: usize, width: f32) -> f32 {
    let (w, _) = <World as Game>::CANVAS_SIZE;
    (w as f32 - chars as f32 * width) / 2.0
}

pub fn draw(world: &World, d: &mut DrawList) {
    let hunter = &world.hunter;
    let tuning = &world.tuning;

    // Health: a square a hit, red while it is there.
    for i in 0..tuning.hunter.health {
        let at = Rect::new(12.0 + i as f32 * 18.0, 12.0, 14.0, 14.0);
        d.rect(Rect::new(at.x + 2.0, at.y + 2.0, at.w, at.h), INK)
            .tag("health", i);
        let color = if i < hunter.health { RED } else { GREY };
        d.rect(at, color).tag("health", i);
    }

    // Stamina: a bar under them.
    let width = 4.0 * 18.0 - 4.0;
    let part = (hunter.stamina / tuning.hunter.stamina).clamp(0.0, 1.0);
    d.rect(Rect::new(14.0, 34.0, width, 6.0), INK)
        .tag("stamina", 0);
    d.rect(Rect::new(12.0, 32.0, width, 6.0), GREY)
        .tag("stamina", 0);
    let fill = (width * part).round();
    if fill >= 1.0 {
        let color = if hunter.stamina < tuning.hunter.roll_cost {
            YELLOW
        } else {
            CREAM
        };
        d.rect(Rect::new(12.0, 32.0, fill, 6.0), color)
            .tag("stamina", 0);
    }

    // Mud on the hunter, and how long it lasts.
    if hunter.mud > 0 {
        let seconds = hunter.mud.div_ceil(60);
        let line = format!("MUDDY {}:{:02}", seconds / 60, seconds % 60);
        say_small(d, vec2(12.0, 46.0), &line, Color::hex(0xa08257), "mud");
    }

    // The part of the day, top center (M6).
    let now = crate::daytime::part(world).name();
    say_small(
        d,
        vec2(centered(now.len(), 8.0), 12.0),
        now,
        CREAM,
        "daytime",
    );

    // The weapon and its shells, bottom left.
    let arms = &world.arms;
    let (_, h) = <World as Game>::CANVAS_SIZE;
    let base = h as f32 - 30.0;
    say(d, vec2(12.0, base), arms.held.name(), CREAM, "weapon");
    if arms.held == Weapon::Rifle && arms.bolt > 0 {
        let x = 12.0 + arms.held.name().len() as f32 * 16.0 + 8.0;
        say(d, vec2(x, base), "BOLT", YELLOW, "bolt");
    }
    let other = if arms.held == arms.loadout[0] {
        (arms.loadout[1], 2)
    } else {
        (arms.loadout[0], 1)
    };
    let line = format!("{} {}", other.1, other.0.name());
    say_small(d, vec2(12.0, base - 14.0), &line, GREY, "other_weapon");
    // The supplies left (M7), over it.
    let tools = &world.tools;
    let line = format!(
        "4 TRAP {}  5 BAIT {}  6 CALL {}",
        tools.traps_left, tools.baits_left, tools.calls_left
    );
    say_small(d, vec2(12.0, base - 28.0), &line, GREY, "tools");
    let held = match arms.held {
        Weapon::Shotgun => Some((tuning.weapons.shells, arms.shells, RED, "shell")),
        Weapon::Revolver => Some((tuning.revolver.rounds, arms.rounds, YELLOW, "round")),
        _ => None,
    };
    if let Some((most, have, color, tag)) = held {
        let x = 12.0 + arms.held.name().len() as f32 * 16.0 + 8.0;
        for i in 0..most {
            let at = Rect::new(x + i as f32 * 10.0, base, 6.0, 14.0);
            let color = if i < have { color } else { GREY };
            d.rect(Rect::new(at.x + 2.0, at.y + 2.0, at.w, at.h), INK)
                .tag(tag, i);
            d.rect(at, color).tag(tag, i);
        }
        if arms.loading.is_some() {
            let x = x + most as f32 * 10.0 + 8.0;
            say(d, vec2(x, base), "LOADING", YELLOW, "loading");
        }
    }
    if arms.held == Weapon::Spear {
        let x = 12.0 + arms.held.name().len() as f32 * 16.0 + 8.0;
        let word = match arms.spear {
            crate::spear::Spear::InHand => String::new(),
            crate::spear::Spear::Flying { .. } => "THROWN".to_string(),
            crate::spear::Spear::In(id) => world.animal(id).map_or(String::new(), |animal| {
                format!("IN THE {}", animal.species.name().to_uppercase())
            }),
            crate::spear::Spear::Ground(_) => "ON THE GROUND".to_string(),
            crate::spear::Spear::Lost => "LOST".to_string(),
        };
        if !word.is_empty() {
            say(d, vec2(x, base), &word, YELLOW, "spear_word");
        }
    }

    // The bank, top right, and the haul carried under it.
    let (w, _) = <World as Game>::CANVAS_SIZE;
    let right = |text: &str| w as f32 - 12.0 - text.len() as f32 * 16.0;
    let rep = format!("REP {}", world.bank.rep);
    say(d, vec2(right(&rep), 12.0), &rep, YELLOW, "rep");
    let cash = format!("${}", world.bank.cash);
    say(d, vec2(right(&cash), 32.0), &cash, CREAM, "cash");
    let untagged = crate::tags::untagged(&world.bank, &tuning.species);
    if !untagged.is_empty() {
        let names: Vec<String> = untagged
            .iter()
            .map(|species| species.name().to_uppercase())
            .collect();
        // Quiet, in the darker red, so it is there to read without shouting
        // over the view (art pass); the poached word stays loud.
        let line = format!("NO TAG {}", names.join(" "));
        let x = w as f32 - 12.0 - line.len() as f32 * 8.0;
        say_small(d, vec2(x, 52.0), &line, RED_DARK, "no_tag");
    }
    if !world.haul.is_empty() {
        let rep: u32 = world.haul.iter().map(|take| take.rep).sum();
        let cash: u32 = world.haul.iter().map(|take| take.cash).sum();
        let line = format!("HAUL +{rep} ${cash}");
        say(d, vec2(right(&line), 66.0), &line, CREAM, "haul");
        let mut y = 86.0;
        for species in Species::ALL {
            let count = world
                .haul
                .iter()
                .filter(|take| take.species == species)
                .count();
            if count == 0 {
                continue;
            }
            let poached = world
                .haul
                .iter()
                .filter(|take| take.species == species && take.poached)
                .count();
            let line = if poached > 0 {
                format!("{} {} NO TAG", species.name().to_uppercase(), count)
            } else {
                format!("{} {}", species.name().to_uppercase(), count)
            };
            let x = w as f32 - 12.0 - line.len() as f32 * 8.0;
            say_small(d, vec2(x, y), &line, CREAM, "haul");
            y += 12.0;
        }
    }

    // What `b` would do, at the bottom.
    let (_, h) = <World as Game>::CANVAS_SIZE;
    let prompt = match hunt::in_reach(world) {
        Reach::Body(index) => Some(format!(
            "{{b}}  TAKE THE {}",
            world.animals[index].species.name().to_uppercase()
        )),
        Reach::Spear => Some("{b}  TAKE THE SPEAR".to_string()),
        Reach::Launch => Some("{b}  HEAD HOME".to_string()),
        Reach::Mud => Some("{b}  MUD UP".to_string()),
        Reach::Nothing => None,
    };
    if let Some(prompt) = prompt {
        say(
            d,
            vec2(centered(buttons::shown_len(&prompt), 16.0), h as f32 - 64.0),
            &prompt,
            YELLOW,
            "prompt",
        );
    }
    draw_way_home(world, d);

    // The word after a kill with no tag, for a moment.
    if let Some((species, tick)) = world.poached.last() {
        let shown = world.tick.saturating_sub(*tick) < crate::steps(tuning.warden.notice_time);
        if shown && !hunter.dead {
            let line = format!(
                "NO {} TAG. THE WARDEN WILL KNOW.",
                species.name().to_uppercase()
            );
            say(
                d,
                vec2(centered(line.len(), 16.0), 100.0),
                &line,
                RED,
                "poached",
            );
        }
    }

    if hunter.dead {
        let (w, h) = (w as f32, h as f32);
        d.rect(Rect::new(0.0, h / 2.0 - 40.0, w, 80.0), INK.with_alpha(170))
            .tag("dead", 0);
        let first = "YOU DIED";
        say(
            d,
            vec2((w - first.len() as f32 * 16.0) / 2.0, h / 2.0 - 26.0),
            first,
            RED,
            "dead",
        );
        let second = if world.tuning.start == "prep" {
            "{start} TO GO BACK"
        } else {
            "{start} TO TRY AGAIN"
        };
        if world.lost > 0 {
            let lost = "THE HAUL IS LOST";
            say(
                d,
                vec2((w - lost.len() as f32 * 16.0) / 2.0, h / 2.0 - 70.0),
                lost,
                CREAM,
                "dead",
            );
        }
        say(
            d,
            vec2(
                (w - buttons::shown_len(second) as f32 * 16.0) / 2.0,
                h / 2.0 + 6.0,
            ),
            second,
            CREAM,
            "dead",
        );
    }
}

/// While the boat is off the screen, an arrow at the screen's edge toward it.
fn draw_way_home(world: &World, d: &mut DrawList) {
    let (w, h) = <World as Game>::CANVAS_SIZE;
    let (w, h) = (w as f32, h as f32);
    let on = world.launch - world.camera;
    let inset = 24.0;
    if Rect::new(0.0, 0.0, w, h).contains(on) {
        return;
    }
    let middle = vec2(w / 2.0, h / 2.0);
    let dir = (on - middle).normalized();
    // Where the line from the middle to the boat leaves the inset screen.
    let sx = if dir.x.abs() > 0.001 {
        (w / 2.0 - inset) / dir.x.abs()
    } else {
        f32::MAX
    };
    let sy = if dir.y.abs() > 0.001 {
        (h / 2.0 - inset) / dir.y.abs()
    } else {
        f32::MAX
    };
    let at = middle + dir * sx.min(sy);
    let side = dir.perpendicular();
    let tip = at + dir * 8.0;
    let points = [
        tip,
        at - dir * 4.0 + side * 6.0,
        at - dir * 4.0 - side * 6.0,
    ];
    let shadow: Vec<Vec2> = points.iter().map(|p| *p + vec2(1.0, 1.0)).collect();
    d.polygon(&shadow, INK).tag("way_home", 0);
    d.polygon(&points, CREAM).tag("way_home", 0);
    let text = "BOAT";
    let text_at = at - dir * 18.0 - vec2(text.len() as f32 * 4.0, 4.0);
    say_small(d, text_at, text, CREAM, "way_home");
}

/// Back at the launch: what the haul brought, and the bank.
pub fn draw_home(world: &World, d: &mut DrawList) {
    let (w, h) = <World as Game>::CANVAS_SIZE;
    let (w, h) = (w as f32, h as f32);
    d.rect(Rect::new(0.0, 0.0, w, h), INK.with_alpha(210))
        .tag("home", 0);
    let title = "BACK AT THE LAUNCH";
    say(
        d,
        vec2(centered(title.len(), 16.0), 28.0),
        title,
        CREAM,
        "home",
    );
    if let Some(verdict) = &world.verdict {
        let line = match verdict {
            crate::tags::Verdict::Warned { .. } => {
                "THE WARDEN WAS WAITING. A WARNING THIS ONCE: HE TOOK WHAT YOU POACHED."
            }
            crate::tags::Verdict::Seized { .. } => {
                "THE WARDEN WAS WAITING. YOU POACHED, AND HE TOOK THE WHOLE HAUL."
            }
        };
        say_small(
            d,
            vec2(centered(line.len(), 8.0), 52.0),
            line,
            RED,
            "warden",
        );
    }
    let mut y = 70.0;
    if world.ledger.is_empty() && world.seized.is_empty() {
        let line = "NOTHING CARRIED HOME THIS TIME";
        say_small(d, vec2(centered(line.len(), 8.0), y), line, GREY, "ledger");
        y += 16.0;
    }
    let shown = 10;
    for take in world.ledger.iter().take(shown) {
        let name = take.trophy.map_or_else(
            || take.species.name().to_uppercase(),
            |t| t.name().to_string(),
        );
        let line = format!(
            "{:<10} {:<8} {:<6} +{:>4} REP  ${:>4}",
            name,
            take.weapon.name(),
            if take.clean { "CLEAN" } else { "" },
            take.rep,
            take.cash
        );
        say_small(
            d,
            vec2(centered(line.len(), 8.0), y),
            &line,
            CREAM,
            "ledger",
        );
        y += 14.0;
    }
    let room = shown.saturating_sub(world.ledger.len().min(shown));
    for take in world.seized.iter().take(room) {
        let line = format!(
            "{:<6} {:<8} {:<6} TAKEN BY THE WARDEN",
            take.species.name().to_uppercase(),
            take.weapon.name(),
            if take.poached { "NO TAG" } else { "" },
        );
        say_small(d, vec2(centered(line.len(), 8.0), y), &line, GREY, "seized");
        y += 14.0;
    }
    let listed = world.ledger.len() + world.seized.len();
    if listed > shown {
        let line = format!("AND {} MORE", listed - shown);
        say_small(
            d,
            vec2(centered(line.len(), 8.0), y),
            &line,
            CREAM,
            "ledger",
        );
        y += 14.0;
    }
    let rep: u32 = world.ledger.iter().map(|take| take.rep).sum();
    let cash: u32 = world.ledger.iter().map(|take| take.cash).sum();
    let line = format!("THIS HUNT  +{rep} REP  +${cash}");
    say(
        d,
        vec2(centered(line.len(), 16.0), y + 14.0),
        &line,
        YELLOW,
        "home",
    );
    let bank = format!("REP {}   CASH ${}", world.bank.rep, world.bank.cash);
    say(
        d,
        vec2(centered(bank.len(), 16.0), h - 90.0),
        &bank,
        CREAM,
        "bank",
    );
    let go = "{start} FOR THE NEXT HUNT";
    let color = if hunt::screen_done(world) {
        YELLOW
    } else {
        GREY
    };
    say(
        d,
        vec2(centered(buttons::shown_len(go), 16.0), h - 50.0),
        go,
        color,
        "home",
    );
}

/// A crosshair at the pointer, and the scope's ring while it is up.
pub fn draw_cursor(world: &World, pointer: Option<(i32, i32)>, d: &mut DrawList) {
    let Some((x, y)) = pointer else {
        return;
    };
    let at = vec2(x as f32 + 0.5, y as f32 + 0.5);
    crate::rifle::draw_scope(world, at, d);
    for (color, off) in [(INK, vec2(1.0, 1.0)), (CREAM, Vec2::ZERO)] {
        let at = at + off;
        d.line(at - vec2(7.0, 0.0), at - vec2(3.0, 0.0), color)
            .tag("cursor", 0);
        d.line(at + vec2(3.0, 0.0), at + vec2(7.0, 0.0), color)
            .tag("cursor", 0);
        d.line(at - vec2(0.0, 7.0), at - vec2(0.0, 3.0), color)
            .tag("cursor", 0);
        d.line(at + vec2(0.0, 3.0), at + vec2(0.0, 7.0), color)
            .tag("cursor", 0);
    }
}
