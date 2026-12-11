//! M4's scent: the hunter's plume runs down the wind, or pools round the
//! hunter in a calm; an animal in it builds awareness as long as it stays,
//! faster the nearer, and loses it out of it. Half a nose and it is alert,
//! head up into the wind; a full one and the deer runs, the hog comes up the
//! wind to find the hunter. Mud cuts the scent; water washes it off.

mod common;

use backwater::animals::{Species, State};
use backwater::hunt::{self, Reach};
use backwater::scent::{self, Plume};
use backwater::terrain::Ground;
use backwater::weapons::Weapon;
use backwater::{Event, World, steps, yd};
use common::*;
use engine::prelude::*;

const B: Input = Input {
    b: true,
    ..Input::NONE
};

fn plume_of(world: &World) -> Plume {
    scent::plume(
        world.hunter.pos(),
        &world.wind,
        &world.tuning.wind,
        &world.tuning.scent,
    )
}

fn middle(world: &World, col: u32, row: u32) -> Vec2 {
    world.map.cell_rect(Cell::new(col, row)).center()
}

/// Whether the hunter made a noise this step.
fn hunter_noise(world: &World) -> bool {
    world.noises.list.iter().any(|noise| noise.by_hunter)
}

#[test]
fn the_plume_runs_down_the_wind_widening_and_shortens_as_the_wind_drops() {
    let mut world = world("empty");
    let at = world.hunter.pos();
    let plume = plume_of(&world);
    let west = |yards: f32, side: f32| at + vec2(-yd(yards), yd(side));
    // From the east at full strength: forty yards west.
    assert!(plume.nearness(west(1.0, 0.0)).unwrap() > 0.95);
    let half = plume.nearness(west(20.0, 0.0)).unwrap();
    assert!((half - 0.5).abs() < 0.01, "{half}");
    assert!(plume.nearness(west(39.0, 0.0)).is_some());
    assert!(plume.nearness(west(41.0, 0.0)).is_none());
    assert!(plume.nearness(at + vec2(yd(5.0), 0.0)).is_none(), "upwind");
    assert!(plume.nearness(at + vec2(0.0, yd(8.0))).is_none(), "beside");
    // Four yards wide at the hunter, then 15 degrees each side.
    let edge = 2.0 + 30.0 * engine::trig::tan(15f32.to_radians());
    assert!(plume.nearness(west(30.0, edge - 0.5)).is_some());
    assert!(plume.nearness(west(30.0, -(edge - 0.5))).is_some());
    assert!(plume.nearness(west(30.0, edge + 0.5)).is_none());
    assert!(!plume.outline().is_empty());

    // At half strength it reaches half as far.
    world.wind.strength = 0.5;
    let plume = plume_of(&world);
    assert!(plume.nearness(west(19.0, 0.0)).is_some());
    assert!(plume.nearness(west(21.0, 0.0)).is_none());

    // In a calm it pools twelve yards round the hunter.
    world.wind.strength = 0.0;
    let plume = plume_of(&world);
    assert!(matches!(plume, Plume::Pool { .. }));
    for angle in 0..8 {
        let way = Vec2::from_angle(angle as f32 * std::f32::consts::FRAC_PI_4);
        assert!(plume.nearness(at + way * yd(11.0)).is_some(), "{angle}");
        assert!(plume.nearness(at + way * yd(13.0)).is_none(), "{angle}");
    }
}

#[test]
fn a_deer_downwind_smells_the_still_hunter_goes_nose_up_then_runs() {
    let mut world = world("empty");
    let at = world.hunter.pos();
    let deer = add_held(&mut world, Species::Deer, at + vec2(-yd(37.0), 0.0), true);
    let mut alerted = None;
    let mut fled = None;
    for _ in 0..steps(45.0) {
        let events = step(&mut world, Input::NONE);
        assert!(!hunter_noise(&world), "the hunter made no noise");
        let animal = animal_mut(&mut world, deer);
        if alerted.is_none() && animal.state == State::Alert {
            assert!(animal.sniffing, "alert by its nose");
            // Head into the wind: east, toward the hunter.
            assert!(animal.target.x > animal.pos.x);
            alerted = Some(world.tick);
        }
        if events
            .iter()
            .any(|e| matches!(e, Event::Fled { animal } if *animal == deer))
        {
            fled = Some(world.tick);
            break;
        }
    }
    let alerted = alerted.expect("the deer went nose up") as f32 / 60.0;
    let fled = fled.expect("the deer ran") as f32 / 60.0;
    // At the plume's far end, the nose builds slowly: some 16 s, then 32.
    assert!((12.0..20.0).contains(&alerted), "alert at {alerted} s");
    assert!((26.0..38.0).contains(&fled), "fled at {fled} s");
    // It runs from up the wind, west, away from the hunter.
    hold(&mut world, Input::NONE, steps(1.0));
    let animal = animal_mut(&mut world, deer);
    assert_eq!(animal.state, State::Flee);
    assert!(animal.pos.x < at.x - yd(38.0));
}

#[test]
fn a_deer_upwind_never_smells_the_hunter() {
    let mut world = world("empty");
    let at = world.hunter.pos();
    let deer = add_held(&mut world, Species::Deer, at + vec2(yd(20.0), 0.0), true);
    hold(&mut world, Input::NONE, steps(30.0));
    let animal = animal_mut(&mut world, deer);
    assert_eq!(animal.nose, 0.0);
    assert_eq!(animal.state, State::Graze);
}

#[test]
fn a_moment_in_the_plume_is_got_away_with_but_staying_in_it_is_not() {
    let mut world = world("empty");
    let at = world.hunter.pos();
    let deer = add_held(&mut world, Species::Deer, at + vec2(-yd(20.0), 0.0), true);
    // Three seconds with the wind on the deer, then it turns away.
    hold(&mut world, Input::NONE, steps(3.0));
    let caught = animal_mut(&mut world, deer).nose;
    assert!(caught > 0.1 && caught < 0.3, "{caught}");
    world.wind.from = 270.0;
    hold(&mut world, Input::NONE, steps(5.0));
    let animal = animal_mut(&mut world, deer);
    assert_eq!(animal.nose, 0.0, "it drains away");
    assert_eq!(animal.state, State::Graze);

    // Back on it, and the hunter stays.
    world.wind.from = 90.0;
    let events = hold(&mut world, Input::NONE, steps(20.0));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Fled { animal } if *animal == deer)),
        "it ran"
    );
}

#[test]
fn in_a_calm_the_scent_pools_and_a_deer_beside_the_hunter_smells_it() {
    let mut world = world_with("empty", |tuning| tuning.wind.strength = 0.0);
    let at = world.hunter.pos();
    // North, where any wind would not carry it.
    let deer = add_held(&mut world, Species::Deer, at + vec2(0.0, -yd(10.0)), true);
    let events = hold(&mut world, Input::NONE, steps(25.0));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Alerted { animal } if *animal == deer)),
        "{events:?}"
    );
}

#[test]
fn mud_up_on_the_mud_with_b_and_the_deer_smells_a_third_as_much() {
    let mut world = world("empty");
    let mud = middle(&world, 33, 32);
    assert_eq!(Ground::at(&world.map, mud), Ground::Mud);
    put_hunter(&mut world, mud);
    assert_eq!(world.arms.held, Weapon::Shotgun);
    assert_eq!(world.arms.shells, world.tuning.weapons.shells);
    assert!(matches!(hunt::in_reach(&world), Reach::Mud));
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("prompt").count() > 0, "the prompt");

    let events = step(&mut world, B);
    assert!(events.contains(&Event::MuddedUp), "{events:?}");
    assert_eq!(world.hunter.mud, steps(world.tuning.scent.mud_time));
    let noise = world
        .noises
        .list
        .iter()
        .find(|noise| noise.by_hunter)
        .expect("the noise of it");
    assert_eq!(noise.loudness, world.tuning.scent.mud_noise);
    assert_eq!(world.hunter.scent(&world.tuning.scent), 0.3);
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("mud").count() > 0, "muddy, and the HUD says so");

    // A deer twenty yards downwind gains a third as much in ten seconds.
    let muddy = |mud: bool| {
        let mut world = common::world("empty");
        let at = world.hunter.pos();
        let deer = add_held(&mut world, Species::Deer, at + vec2(-yd(20.0), 0.0), true);
        if mud {
            world.hunter.mud = steps(60.0);
        }
        hold(&mut world, Input::NONE, steps(4.0));
        animal_mut(&mut world, deer).nose
    };
    let (clean, mud) = (muddy(false), muddy(true));
    assert!(
        (mud / clean - 0.3).abs() < 0.02,
        "{mud} muddy, {clean} clean"
    );
}

#[test]
fn a_shotgun_short_of_shells_loads_on_the_mud_instead() {
    let mut world = world("empty");
    let mud = middle(&world, 33, 32);
    put_hunter(&mut world, mud);
    world.arms.shells -= 1;
    let events = step(&mut world, B);
    assert!(!events.contains(&Event::MuddedUp), "{events:?}");
    assert_eq!(world.hunter.mud, 0);
}

#[test]
fn mud_wears_off_and_water_washes_it_off() {
    let mut world = world_with("empty", |tuning| tuning.scent.mud_time = 2.0);
    let place = middle(&world, 33, 32);
    put_hunter(&mut world, place);
    step(&mut world, B);
    assert!(world.hunter.mud > 0);
    hold(&mut world, Input::NONE, steps(2.0));
    assert_eq!(world.hunter.mud, 0);
    assert_eq!(world.hunter.scent(&world.tuning.scent), 1.0);

    let mut world = common::world("empty");
    let place = middle(&world, 33, 32);
    put_hunter(&mut world, place);
    step(&mut world, B);
    assert!(world.hunter.mud > 0);
    let shallows = middle(&world, 40, 22);
    assert_eq!(Ground::at(&world.map, shallows), Ground::Shallows);
    put_hunter(&mut world, shallows);
    step(&mut world, Input::NONE);
    assert_eq!(world.hunter.mud, 0, "washed off");
}

#[test]
fn a_hog_downwind_follows_its_nose_up_the_wind_to_the_hunter() {
    let mut world = world("empty");
    let at = world.hunter.pos();
    let hog = add_held(&mut world, Species::Hog, at + vec2(-yd(38.0), 0.0), true);
    let mut followed = false;
    let mut closest = f32::MAX;
    for _ in 0..steps(70.0) {
        step(&mut world, Input::NONE);
        assert!(!hunter_noise(&world), "the hunter made no noise");
        let animal = animal_mut(&mut world, hog);
        if animal.state == State::Investigate && animal.sniffing {
            followed = true;
        }
        closest = closest.min(animal.pos.distance(at) / yd(1.0));
        if closest < 15.0 {
            break;
        }
    }
    assert!(followed, "it came up the wind by its nose");
    assert!(closest < 15.0, "it came within {closest} yd");
}

#[test]
fn the_gator_has_no_nose() {
    let mut world = world_with("gator", |tuning| tuning.wind.from = 270.0);
    hold(&mut world, Input::NONE, steps(5.0));
    let gator = first(&world, Species::Gator);
    assert!(gator.pos.distance(world.hunter.pos()) < yd(40.0));
    assert_eq!(gator.nose, 0.0);
}

#[test]
fn the_scent_scenario_puts_a_deer_and_a_hog_downwind() {
    let world = world("scent");
    let at = world.hunter.pos();
    let plume = plume_of(&world);
    for species in [Species::Deer, Species::Hog] {
        let animal = first(&world, species);
        assert!(plume.nearness(animal.pos).is_some(), "{species:?}");
        assert!(animal.pos.distance(at) > yd(25.0), "{species:?}");
    }
}

/// The deer's wander goals, as fractions that go up the wind.
fn upwind_share(strength: f32) -> (usize, f32) {
    let mut world = world_with("empty", |tuning| tuning.wind.strength = strength);
    // The hunter far to the west, the deer upwind of it and far off.
    let place = middle(&world, 6, 12);
    put_hunter(&mut world, place);
    let mut ids = Vec::new();
    for (col, row) in [(42, 10), (46, 12), (50, 14), (44, 16), (48, 18), (52, 11)] {
        let at = middle(&world, col, row);
        let index = backwater::scenarios::add(&mut world, Species::Deer, at);
        ids.push(world.animals[index].id);
    }
    let mut goals = Vec::new();
    let mut last = vec![None; ids.len()];
    for _ in 0..steps(90.0) {
        step(&mut world, Input::NONE);
        for (i, id) in ids.iter().enumerate() {
            let animal = animal_mut(&mut world, *id);
            if let Some(goal) = animal.goal
                && animal.goal != last[i]
            {
                goals.push(goal - animal.pos);
            }
            last[i] = animal.goal;
        }
    }
    let up = world.wind.blow() * -1.0;
    let into = goals.iter().filter(|to| to.dot(up) > 0.0).count();
    (goals.len(), into as f32 / goals.len().max(1) as f32)
}

#[test]
fn a_grazing_deer_wanders_into_the_wind_and_anywhere_in_a_calm() {
    let (count, share) = upwind_share(1.0);
    assert!(count >= 20, "{count} goals");
    assert!(share > 0.9, "{share} of {count} upwind");
    let (count, share) = upwind_share(0.0);
    assert!(count >= 20, "{count} goals");
    assert!(
        (0.25..0.75).contains(&share),
        "{share} of {count} upwind in a calm"
    );
}
