//! The people in the streets, the names of towns and what is kept between launches.

use engine::prelude::*;
use inkstead::curve::Line;
use inkstead::needs::{Building, Need, Walks};
use inkstead::people::{Errand, People};
use inkstead::roads::{RoadSize, plan};
use inkstead::{Event, Tuning, World};

use crate::roads::flat;

/// A town with a well, a mill and a side road, some minutes old.
pub fn town(seed: u64, seconds: f32) -> World {
    let mut world = World::new(seed, flat());
    let mut events = Vec::new();
    let lane = world.tuning.lane.width;
    for (from, to) in [((0.0, 0.0), (0.0, 1200.0)), ((0.0, 700.0), (900.0, 1000.0))] {
        let plan = plan(&world.town.roads, RoadSize::Lane, lane, vec2(from.0, from.1), vec2(to.0, to.1));
        assert_eq!(plan.refusal, None);
        world.town.lay(&plan, &mut events);
    }
    for (building, at) in [(Building::Well, vec2(150.0, 90.0)), (Building::Mill, vec2(-120.0, 900.0))] {
        let site = world.town.site(building, at, &world.tuning);
        assert_eq!(site.unfit, None, "{building:?}");
        world.town.place(&site, &mut events);
    }
    for _ in 0..(seconds / DT) as u32 {
        world.step(&Input::NONE, &mut events);
    }
    world
}

#[test]
fn the_way_from_door_to_door_is_as_long_as_the_walk() {
    let world = town(1, 30.0);
    let walks = Walks::new(&world.town.roads, &world.tuning);
    let doors: Vec<_> = world.town.houses.iter().filter_map(|house| walks.door(house)).collect();
    assert!(doors.len() > 8);
    let mut longest = 0.0_f32;
    for &from in &doors {
        let far = walks.far(from, 1e9);
        for &to in &doors {
            let way = walks.way(from, to, 1e9).expect("every road meets another");
            let line = Line(way.iter().map(|(at, _)| *at).collect());
            // All of them are lanes, which cost what they are long.
            let cost = walks.between(from, &far, to);
            assert!((line.length() - cost).abs() < 0.5, "{from:?} to {to:?}: {} and {cost}", line.length());
            longest = longest.max(cost);
        }
    }
    assert!(longest > 1300.0, "{longest}");
}

/// They walk on the roads, and to what serves their house.
#[test]
fn people_keep_to_the_roads_and_go_where_they_are_served() {
    let world = town(2, 70.0);
    let out = &world.people.out;
    assert!(out.len() >= 8, "{}", out.len());
    let lines: Vec<(Line, f32)> = world.town.roads.iter().map(|road| (road.line(), road.width / 2.0)).collect();
    for walker in out {
        for at in &walker.way[1..walker.way.len() - 1] {
            assert!(lines.iter().any(|(line, half)| line.off(*at) < *half), "{at:?} is on no road");
        }
        let house = world.town.houses.iter().find(|house| house.id == walker.house).expect("it stands");
        if let Errand::Need(need) = walker.errand {
            let to = world.town.houses.iter().find(|house| house.id == walker.to).expect("it stands");
            assert_eq!(Building::of(to.kind).map(Building::gives), Some(need));
            assert!(house.met.has(need));
        }
        assert!(walker.about(&world.town).len() < 60);
    }
    assert!(out.iter().any(|walker| walker.errand == Errand::Need(Need::Water)));
    assert!(out.iter().any(|walker| walker.errand == Errand::Need(Need::Bread)));
}

/// Nothing goes by them: with nobody in the streets it is the same town.
#[test]
fn a_town_is_the_same_whoever_is_in_its_streets() {
    let (mut one, mut other) = (town(3, 5.0), town(3, 5.0));
    for _ in 0..3000 {
        other.people = People::new(99);
        one.step(&Input::NONE, &mut Vec::new());
        other.step(&Input::NONE, &mut Vec::new());
    }
    assert!(!one.people.out.is_empty() && one.town == other.town);
}

#[test]
fn nobody_walks_where_a_road_was() {
    let mut world = town(4, 60.0);
    let mill = world.town.houses.iter().find(|house| Building::of(house.kind) == Some(Building::Mill)).expect("placed").id;
    let side = world.town.roads.iter().find(|road| road.to.x > 500.0 && road.to.y > 500.0).expect("laid").id;
    let mut events = Vec::new();
    world.town.take_down(mill, &mut events);
    world.town.take_up(side, &mut events);
    world.people.mend_for(&world.town, &events);
    let lines: Vec<(Line, f32)> = world.town.roads.iter().map(|road| (road.line(), road.width / 2.0)).collect();
    for walker in &world.people.out {
        assert!(walker.back || walker.to != mill, "on to a mill that is gone");
        for at in &walker.way[1..walker.way.len() - 1] {
            assert!(lines.iter().any(|(line, half)| line.off(*at) < *half + 30.0), "{at:?}");
        }
    }
}

/// Whoever is on the road to something that is taken away turns about and goes home, also to
/// a building off the road and to a field, and nobody in one step.
#[test]
fn who_goes_to_what_is_gone_goes_home() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 1..=6 {
        let mut tuning = Tuning { hills: false, ..Tuning::default() };
        crate::needs::free(&mut tuning, Building::Fishery);
        crate::needs::free(&mut tuning, Building::Watermill);
        let mut world = World::new(seed, tuning);
        let mut events = Vec::new();
        let mut rng = Rng::new(seed);
        for to in [vec2(0.0, 1300.0), vec2(0.0, -1300.0), vec2(1300.0, 0.0), vec2(-1300.0, 0.0)] {
            let plan = plan(&world.town.roads, RoadSize::Lane, world.tuning.lane.width, Vec2::ZERO, to);
            let plan = world.town.over(plan);
            if plan.refusal.is_none() {
                world.town.lay(&plan, &mut events);
            }
        }
        for building in [Building::Well, Building::Fishery, Building::Watermill, Building::Well] {
            for _ in 0..900 {
                let at = vec2(rng.range_f32(-1500.0, 1500.0), rng.range_f32(-1500.0, 1500.0));
                let site = world.town.site(building, at, &world.tuning);
                if site.unfit.is_none() {
                    world.town.place(&site, &mut events);
                    break;
                }
            }
        }
        for _ in 0..4500 {
            world.step(&Input::NONE, &mut events);
        }
        for house in world.town.houses.clone().into_iter().filter(|house| house.gate.is_some()) {
            let mut world = world.clone();
            let on_the_way = |world: &World| -> Vec<(u32, f32)> {
                let out = world.people.out.iter().filter(|walker| walker.to == house.id && walker.errand != Errand::Cart);
                out.filter(|walker| walker.stays == 0 && walker.gone + 5.0 < walker.long).map(|walker| (walker.id, walker.at().1)).collect()
            };
            let before = on_the_way(&world);
            let mut events = Vec::new();
            world.town.take_down(house.id, &mut events);
            world.people.mend_for(&world.town, &events);
            for (id, faced) in before {
                let walker = world.people.out.iter().find(|walker| walker.id == id).expect("still in the street");
                let turned = (walker.at().1 - faced + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                assert!(walker.back && turned.abs() < 0.6 && !walker.is_in(&world.town), "{turned}");
                seen.insert(Building::of(house.kind).map(Building::title));
            }
        }
    }
    assert!(seen.contains(&Some("Fishery")), "{seen:?}");
}

#[test]
fn a_town_is_kept_and_loads_as_it_was() {
    let world = town(5, 60.0);
    let save = world.save().expect("at any moment");
    let again = World::load(77, Tuning::default(), &save).expect("it loads");
    assert_eq!((&again.town, &again.name, &again.view), (&world.town, &world.name, &world.view));
    let line = world.summary().expect("a line of it");
    assert!(line.starts_with(&world.name) && line.len() < 40, "{line}");
    // Once a minute by itself.
    let mut events = Vec::new();
    let mut world = World::new(5, flat());
    for _ in 0..7300 {
        world.step(&Input::NONE, &mut events);
    }
    assert_eq!(events.iter().filter(|event| **event == Event::Kept).count(), 2);
}

#[test]
fn towns_have_names_of_their_own() {
    let names: std::collections::BTreeSet<String> = (0..200).map(inkstead::save::name_of).collect();
    assert!(names.len() > 120, "{}", names.len());
    assert!(names.iter().all(|name| (4..=14).contains(&name.len())), "{names:?}");
}
