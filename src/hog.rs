//! What is the hog's own: an omnivore, and the first real fight. It goes on
//! alert at what it notices, goes to look at what it hears, and at the hunter
//! inside its `react` ring it squares up: it faces the hunter, lowers its head,
//! raises its bristles and paws for its `telegraph`. Then it charges in a
//! straight line at where the hunter stood, on past by `overshoot`, and is open
//! for its `recover` after; a charge into the thick woods or the deep water stuns it
//! for longer, and under the trees' edge, the canopy, it runs on. Mud slows its charge as it slows the hunter. A roll through the charge in its safe part takes no harm.
//!
//! | Stimulus | The hog, `aggression` 0.5 or more |
//! |---|---|
//! | Inside `react` or `attack` | Squares up, then charges |
//! | A loud noise, a shot | Comes to look, at a run |
//! | A clear noise | Comes to look |
//! | A full nose of scent | Walks up the wind to find the hunter |
//! | Inside `aware` | Alert, then comes to look at the hunter |
//! | Half a nose of scent | Alert, its nose up into the wind |
//! | A faint noise | Alert, facing it |
//!
//! Under 0.5 of `aggression` it runs where it would come.
//!
//! Ol' Tusker (M8, `trophies.rs`) feints the start of his first charge: it
//! pulls up after his `feint` yards, at most half way to the hunter, and he
//! squares up again for the whole of his warning before the charge that
//! comes.

use engine::prelude::*;

use crate::animals::{self, Animal, Ctx, DUST, Sensed, SpeciesTuning, State, Why};
use crate::hunter::RADIUS;
use crate::{Event, steps, yd};

pub fn think(
    animal: &mut Animal,
    s: &Sensed,
    row: &SpeciesTuning,
    ctx: &mut Ctx,
    events: &mut Vec<Event>,
) {
    animal.timer += 1;
    let bold = row.aggression >= 0.5;
    match animal.state {
        State::SquareUp => return square_up(animal, s, row, ctx, events),
        State::Charge => return charge(animal, row, ctx, events),
        State::Recover => {
            if animal.timer >= animal.until {
                animal.stunned = false;
                if !s.hunter {
                    calm(animal, ctx, events);
                } else if s.react && bold {
                    animal.target = s.hunter_pos;
                    animal.because(Why::Sight, s);
                    animal.begin(State::SquareUp, events);
                } else if s.aware {
                    animal.target = s.hunter_pos;
                    animal.because(Why::Sight, s);
                    animal.begin(State::Alert, events);
                } else {
                    animal.begin(State::Investigate, events);
                }
            }
            return;
        }
        State::Flee => {
            animals::flee_step(animal, row, ctx);
            if !animal.leaving && animal.timer >= steps(row.flee_time) {
                calm(animal, ctx, events);
            }
            return;
        }
        _ => {}
    }

    let noise = ctx.noise;
    if s.attack || s.react {
        animal.meet(ctx.hunter);
        animal.because(Why::Sight, s);
        if bold {
            animal.target = s.hunter_pos;
            animal.begin(State::SquareUp, events);
        } else {
            animals::flee_from(animal, s.hunter_pos, false, events);
        }
    } else if s.noise >= noise.clear {
        if s.noise_by_hunter {
            animal.meet(ctx.hunter);
        }
        let loud = s.noise >= noise.loud;
        animal.because(Why::Noise, s);
        if bold {
            animal.target = s.noise_pos;
            animal.hurried = animal.hurried || loud;
            animal.begin(State::Investigate, events);
            animal.timer = 0;
        } else {
            animals::flee_from(animal, s.noise_pos, loud, events);
        }
    } else if s.scent >= ctx.scent.react
        && !(animal.state == State::Investigate && !animal.sniffing)
    {
        // A full nose: up the wind to find what it smells, or away if timid.
        animal.meet(ctx.hunter);
        if animal.state != State::Investigate {
            animal.because(Why::Scent, s);
        }
        if bold {
            animal.target = s.scent_from;
            if animal.state != State::Investigate {
                animal.hurried = false;
                animal.begin(State::Investigate, events);
            }
            animal.sniffing = true;
            animal.timer = 0;
        } else {
            animal.nose = ctx.scent.alert;
            animals::flee_from(animal, s.scent_from, false, events);
        }
    } else if s.aware {
        animal.meet(ctx.hunter);
        animal.target = s.hunter_pos;
        animal.sniffing = false;
        match animal.state {
            State::Investigate => {}
            State::Alert => {
                animal.face(animal.target, row.turn);
                if animal.timer >= steps(row.alert_time) {
                    animal.hurried = false;
                    animal.begin(State::Investigate, events);
                }
            }
            _ => {
                animal.because(Why::Sight, s);
                animal.begin(State::Alert, events);
            }
        }
    } else if s.scent >= ctx.scent.alert && matches!(animal.state, State::Graze | State::Alert) {
        // Half a nose: still, nose up into the wind.
        animal.meet(ctx.hunter);
        animal.target = s.scent_from;
        if animal.state != State::Alert {
            animal.because(Why::Scent, s);
        }
        animal.begin(State::Alert, events);
        animal.sniffing = true;
        animal.timer = 0;
        animal.face(animal.target, row.turn);
    } else if s.noise >= noise.faint && animal.state == State::Graze {
        if s.noise_by_hunter {
            animal.meet(ctx.hunter);
        }
        animal.target = s.noise_pos;
        animal.because(Why::Noise, s);
        animal.begin(State::Alert, events);
    } else if animal.state == State::Alert {
        animal.face(animal.target, row.turn);
        if animal.timer >= steps(row.calm) {
            calm(animal, ctx, events);
        }
    } else if animal.state == State::Graze {
        crate::deer::graze(animal, row, ctx);
    }

    if animal.state == State::Investigate {
        // Following its nose, it keeps on up the wind while it still smells.
        if animal.sniffing && s.scent >= ctx.scent.alert {
            animal.target = s.scent_from;
            animal.timer = 0;
        }
        let to = animal.target - animal.pos;
        let speed = if animal.hurried { row.run } else { row.trot };
        let blocked = to.length() < yd(2.0) || animals::go(animal, to, speed, row.turn, ctx, true);
        if blocked || animal.timer >= steps(row.investigate_time) {
            animal.hurried = false;
            animal.begin(State::Alert, events);
        }
    }
}

/// Back to rooting about.
fn calm(animal: &mut Animal, ctx: &mut Ctx, events: &mut Vec<Event>) {
    animal.hurried = false;
    animal.leaving = false;
    animal.begin(State::Graze, events);
    animal.head_down = true;
    animal.head_in = steps(ctx.rng.range_f32(1.0, 3.0));
}

/// The warning: it turns to the hunter through the first half of it, then holds
/// its line, pawing, until its `telegraph` is shown. Then the charge.
fn square_up(
    animal: &mut Animal,
    s: &Sensed,
    row: &SpeciesTuning,
    ctx: &mut Ctx,
    events: &mut Vec<Event>,
) {
    animal.shown = animal.timer;
    let telegraph = steps(row.telegraph);
    if s.hunter && animal.timer * 2 <= telegraph {
        animal.target = s.hunter_pos;
        animal.face(animal.target, row.turn * 3.0);
    }
    if animal.timer % 8 == 1 {
        let feet = animal.pos - animal.facing() * yd(1.0);
        ctx.bursts
            .push(Burst::new(DUST, feet, ctx.tick, animal.id + animal.timer));
    }
    if animal.timer >= telegraph {
        if !s.hunter {
            calm(animal, ctx, events);
            return;
        }
        let to = animal.target - animal.pos;
        animal.charge_dir = if to.length() > 0.5 {
            to.normalized()
        } else {
            animal.facing()
        };
        animal.heading = animal.charge_dir.angle();
        animal.charge_left = to.length() + yd(row.overshoot);
        // Ol' Tusker's first charge is a feint (M8): he pulls up short, at
        // most half way, and squares up again.
        if row.feint > 0.0 && !animal.feinted {
            animal.feinted = true;
            animal.feinting = true;
            animal.charge_left = yd(row.feint).min(to.length() * 0.5);
        }
        animal.begin(State::Charge, events);
    }
}

/// The charge, in a straight line. It ends on the hunter, past where the hunter
/// stood, or against something solid, which stuns it.
fn charge(animal: &mut Animal, row: &SpeciesTuning, ctx: &mut Ctx, events: &mut Vec<Event>) {
    let step = yd(row.charge) * ctx.terrain.speed_at(ctx.map, animal.pos) * DT;
    let next = animal.pos + animal.charge_dir * step;
    // The thick woods stop it; under the trees' edge it runs on.
    let canopy = crate::canopy::canopy_at(ctx.map, &ctx.terrain.canopy, next);
    if !animals::passable(ctx, next, false, false) && !canopy {
        recover(animal, row, true, ctx, events);
        return;
    }
    animal.pos = next;
    animal.charge_left -= step;
    let reach = yd(row.radius + RADIUS);
    if !ctx.hunter.dead && animal.pos.distance(ctx.hunter.pos()) <= reach {
        let hit = ctx
            .hunter
            .take_hit(animal.charge_dir, ctx.hunter_tuning, events);
        if hit {
            recover(animal, row, false, ctx, events);
            return;
        }
    }
    if animal.charge_left <= 0.0 {
        if animal.feinting {
            animal.feinting = false;
            if !ctx.hunter.dead {
                animal.target = ctx.hunter.pos();
            }
            animal.begin(State::SquareUp, events);
            return;
        }
        recover(animal, row, false, ctx, events);
    }
}

fn recover(
    animal: &mut Animal,
    row: &SpeciesTuning,
    stunned: bool,
    ctx: &mut Ctx,
    events: &mut Vec<Event>,
) {
    animal.stunned = stunned;
    animal.feinting = false;
    animal.begin(State::Recover, events);
    animal.until = steps(if stunned { row.stun } else { row.recover });
    if stunned {
        ctx.bursts.push(Burst::new(
            DUST,
            animal.pos + animal.facing() * yd(2.0),
            ctx.tick,
            animal.id,
        ));
    }
}
