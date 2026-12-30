//! What is only for the eye: the animals, the boat, the carts, and the pieces of the page.

use engine::prelude::*;
use inkstead::needs::Building;
use inkstead::people::Errand;
use inkstead::roads::{RoadSize, plan};
use inkstead::{Tuning, World};

use crate::needs::free;
use crate::people::town;

/// Every flat piece of the page is there with all of its meshes, and whatever is drawn is
/// a mesh the game has.
#[test]
fn all_that_a_whole_town_draws_is_there() {
    let assets = engine::assets::Assets::of::<World>().expect("the assets load");
    let mut world = town(1, 5.0);
    world.page.painted = 1.0;
    for deed in inkstead::page::Deed::ALL {
        world.page.deeds.push(deed);
        world.page.dry.push(1.0);
    }
    let mut list = DrawList::new();
    world.draw(&mut list);
    let mut names = std::collections::BTreeSet::new();
    for command in list.commands() {
        if let Op::Solid { name, .. } = command.op {
            assert!(assets.mesh(name).is_some(), "no mesh is {name}");
            names.insert(name);
        }
    }
    for (piece, meshes) in inkstead::shapes::PAINTED {
        assert!(meshes.iter().all(|mesh| names.contains(mesh)), "{piece} is not drawn");
    }
}

/// The animals keep to their own ground and off the roads, and go no faster than they walk.
#[test]
fn animals_and_boats_stay_where_they_belong() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 1..=6 {
        let mut tuning = Tuning { hills: false, ..Tuning::default() };
        for building in Building::ALL {
            free(&mut tuning, building);
        }
        let mut world = World::new(seed, tuning);
        let mut rng = Rng::new(seed);
        for (from, to) in [((0.0, 0.0), (0.0, 1300.0)), ((0.0, 0.0), (0.0, -1300.0)), ((0.0, 900.0), (1200.0, 900.0)), ((0.0, -900.0), (-1200.0, -900.0))] {
            let width = world.tuning.lane.width;
            let plan = plan(&world.town.roads, RoadSize::Lane, width, vec2(from.0, from.1), vec2(to.0, to.1));
            let plan = world.town.over(plan);
            if plan.refusal.is_none() {
                world.town.lay(&plan, &mut Vec::new());
            }
        }
        for building in [Building::Orchard, Building::Inn, Building::Market, Building::Smithy, Building::Square, Building::Fishery] {
            let sites = (0..900).map(|_| {
                let at = vec2(rng.range_f32(-1500.0, 1500.0), rng.range_f32(-1500.0, 1500.0));
                world.town.site(building, at, &world.tuning)
            });
            if let Some(site) = sites.into_iter().find(|site| site.unfit.is_none()) {
                world.town.place(&site, &mut Vec::new());
            }
        }
        let mut last: Vec<inkstead::life::Creature> = Vec::new();
        for step in 0..4000 {
            world.town.step(&world.tuning, &mut world.rng, &mut Vec::new());
            let now = inkstead::life::creatures(&world.town);
            for one in &now {
                seen.insert(one.name);
                let at = vec2(one.at.x, one.at.y);
                let on_water = ["swan", "rowboat"].contains(&one.name);
                let wet = world.town.river.off(at) < inkstead::river::WATER / 2.0 - 25.0;
                assert!(on_water == wet || !on_water, "seed {seed}: {one:?} is on land");
                let on_road = world.town.roads.iter().any(|road| road.line().off(at) < road.width / 2.0);
                assert!(!on_road, "seed {seed}: {one:?} is on a road");
            }
            if step > 200 && now.len() == last.len() {
                for (a, b) in last.iter().zip(&now) {
                    let far = vec2(a.at.x - b.at.x, a.at.y - b.at.y).length();
                    assert!(far < 0.9 && a.name == b.name, "seed {seed}: {a:?} to {b:?}");
                }
            }
            last = now;
        }
    }
    for name in ["pig", "goose", "hen", "dog", "horse", "rowboat", "swan"] {
        assert!(seen.contains(name), "{name}: {seen:?}");
    }
}

/// A cart comes from a field of wheat to a mill, and is gone once it is unloaded.
#[test]
fn a_cart_brings_the_grain_to_the_mill() {
    let mut world = town(1, 40.0);
    let gates = [vec2(180.0, 300.0), vec2(-180.0, 300.0), vec2(180.0, 1050.0), vec2(-190.0, 1100.0)];
    let patch = gates.map(|at| world.town.patch(at, None)).into_iter().find(|patch| patch.unfit.is_none());
    let field = world.town.sow(&patch.expect("a field fits"), &mut Vec::new());
    let (mut out, mut unloads, mut over) = (0, 0, 0);
    for _ in 0..60 * 60 * 6 {
        let before = out;
        world.step(&Input::NONE, &mut Vec::new());
        let carts: Vec<_> = world.people.out.iter().filter(|walker| walker.errand == Errand::Cart).collect();
        assert!(carts.len() <= 1, "one from each field");
        for cart in &carts {
            assert!(cart.house == field && world.town.houses.iter().any(|house| house.id == cart.to && house.kind == Building::Mill.kind()));
            unloads += u32::from(cart.stays > 0);
        }
        out = carts.len();
        over += u32::from(before == 1 && out == 0);
    }
    assert!(unloads > 0 && over > 0, "{unloads} and {over}");
}
