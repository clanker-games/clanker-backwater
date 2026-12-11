//! The screen over the clearing: health, stamina, the weapon in hand and its
//! shells, the reputation and the kills, and the word after a death. Drawn with
//! the camera at zero, in the canvas's own pixels, at text scale 2 so it reads
//! at 640×360 as plain text does at 320×180.

use engine::prelude::*;

use crate::World;
use crate::weapons::Weapon;

const INK: Color = Color::hex(0x1a1c2c);
const CREAM: Color = Color::hex(0xf2efe0);
const RED: Color = Color::hex(0xd4594a);
const YELLOW: Color = Color::hex(0xe8b83f);
const GREY: Color = Color::hex(0x6b6e78);

/// Text with a shadow under it, so it reads over grass and water alike.
fn say(d: &mut DrawList, at: Vec2, text: &str, color: Color, tag: &'static str) {
    d.text_scaled(at + vec2(2.0, 2.0), text.to_string(), 2, INK)
        .tag(tag, 0);
    d.text_scaled(at, text.to_string(), 2, color).tag(tag, 0);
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

    // The weapon and its shells, bottom left.
    let arms = &world.arms;
    let (_, h) = <World as Game>::CANVAS_SIZE;
    let base = h as f32 - 30.0;
    say(d, vec2(12.0, base), arms.held.name(), CREAM, "weapon");
    if arms.held == Weapon::Shotgun {
        let x = 12.0 + arms.held.name().len() as f32 * 16.0 + 8.0;
        for i in 0..tuning.weapons.shells {
            let at = Rect::new(x + i as f32 * 10.0, base, 6.0, 14.0);
            let color = if i < arms.shells { RED } else { GREY };
            d.rect(Rect::new(at.x + 2.0, at.y + 2.0, at.w, at.h), INK)
                .tag("shell", i);
            d.rect(at, color).tag("shell", i);
        }
        if arms.loading.is_some() {
            let x = x + tuning.weapons.shells as f32 * 10.0 + 8.0;
            say(d, vec2(x, base), "LOADING", YELLOW, "loading");
        }
    }

    // The reputation and the kills, top right.
    let (w, _) = <World as Game>::CANVAS_SIZE;
    let rep = format!("REP {}", world.rep);
    let x = w as f32 - 12.0 - rep.len() as f32 * 16.0;
    say(d, vec2(x, 12.0), &rep, YELLOW, "rep");
    let mut y = 34.0;
    for (species, count) in &world.kills {
        let line = format!("{} {}", species.name().to_uppercase(), count);
        let x = w as f32 - 12.0 - line.len() as f32 * 16.0;
        say(d, vec2(x, y), &line, CREAM, "kills");
        y += 20.0;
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
        let second = "ENTER TO TRY AGAIN";
        say(
            d,
            vec2((w - second.len() as f32 * 16.0) / 2.0, h / 2.0 + 6.0),
            second,
            CREAM,
            "dead",
        );
    }
}

/// A crosshair at the pointer.
pub fn draw_cursor(_world: &World, pointer: Option<(i32, i32)>, d: &mut DrawList) {
    let Some((x, y)) = pointer else {
        return;
    };
    let at = vec2(x as f32 + 0.5, y as f32 + 0.5);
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
