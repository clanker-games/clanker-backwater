//! Noise: heard = hearing × loudness × (1 − distance ÷ (2 × loudness)), and
//! nothing past twice the loudness (design, "Noise").

mod common;

use backwater::noise::{self, Noise, NoiseKind};
use backwater::yd;
use common::*;
use engine::prelude::*;

fn noise_at(loudness: f32) -> Noise {
    Noise {
        pos: Vec2::ZERO,
        loudness,
        kind: NoiseKind::Shot,
        by_hunter: true,
        by_animal: None,
    }
}

#[test]
fn a_noise_is_heard_less_with_distance_and_not_past_twice_its_loudness() {
    let shot = noise_at(80.0);
    let at = |yards: f32| vec2(yd(yards), 0.0);
    assert_eq!(noise::heard(&shot, at(0.0), 1.0), 80.0);
    assert!((noise::heard(&shot, at(80.0), 1.0) - 40.0).abs() < 0.01);
    assert!((noise::heard(&shot, at(80.0), 1.4) - 56.0).abs() < 0.01);
    assert_eq!(noise::heard(&shot, at(160.0), 1.4), 0.0);
    assert_eq!(noise::heard(&shot, at(300.0), 1.4), 0.0);
}

#[test]
fn a_footstep_is_heard_close_and_a_sneaking_one_hardly_at_all() {
    let walk = noise_at(5.0);
    let sneak = noise_at(2.0);
    let tuning = backwater::Tuning::default();
    let deer = tuning.species.deer.hearing;
    let faint = tuning.noise.faint;
    // A walk is a faint noise to a deer from 7 yards in; a sneak only from 2.
    assert!(noise::heard(&walk, vec2(yd(7.0), 0.0), deer) >= faint);
    assert!(noise::heard(&walk, vec2(yd(8.0), 0.0), deer) < faint);
    assert!(noise::heard(&sneak, vec2(yd(2.5), 0.0), deer) < faint);
}

#[test]
fn a_shot_draws_its_ring_and_a_footstep_its_small_one() {
    let mut world = world("empty");
    let east = world.hunter.pos() + vec2(80.0, 0.0);
    let input = Input {
        mouse_left: true,
        ..face(&world, east)
    };
    step(&mut world, input);
    assert!(
        world
            .noises
            .list
            .iter()
            .any(|n| n.kind == NoiseKind::Shot && n.loudness == 80.0)
    );
    hold(&mut world, Input::NONE, 10);
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("noise").count() >= 1);
}
