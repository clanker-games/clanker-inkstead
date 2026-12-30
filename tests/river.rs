//! The river: that it leaves the hamlet alone, that roads go over it and not along it,
//! and what a bridge is good for.

use engine::prelude::*;
use inkstead::build::{Build, Draft, Tool};
use inkstead::curve::{Curve, Line};
use inkstead::needs::Building;
use inkstead::river::{River, WATER};
use inkstead::roads::{self, Plan, Refusal, RoadSize};
use inkstead::site::Unfit;
use inkstead::town::Town;
use inkstead::view::green_edge;
use inkstead::{Tuning, World};

/// A river, and no hills in the way.
fn wet() -> Tuning {
    Tuning { hills: false, ..Tuning::default() }
}

fn town(seed: u64) -> Town {
    Town::hamlet(&mut Rng::new(seed), &wet())
}

fn planned(town: &Town, size: RoadSize, from: Vec2, to: Vec2) -> Plan {
    let width = wet().road(size).width;
    town.over(roads::plan(&town.roads, size, width, from, to))
}

/// Where the river is nearest the middle of the green, and the way out over it.
fn nearest(river: &River) -> (Vec2, Vec2) {
    let (at, _) = river.line().expect("there is one").nearest(Vec2::ZERO);
    (at, at.normalized())
}

#[test]
fn a_river_goes_over_the_green_and_leaves_the_hamlet_alone() {
    for seed in 0..60 {
        let town = town(seed);
        let line = town.river.line().expect("a town has a river");
        for end in [line.from(), line.to()] {
            let past = inkstead::ground::from_middle(end) - green_edge(end);
            assert!((100.0..400.0).contains(&past), "seed {seed}: it ends {past} past the edge");
        }
        assert!(town.houses.iter().all(|house| !town.river.wets(&house.slab())));
        assert!(town.trees.iter().all(|tree| town.river.off(tree.at) > WATER / 2.0));
        // There is room to build on both banks.
        let (at, _) = nearest(&town.river);
        assert!((350.0..1700.0).contains(&at.length()), "seed {seed}: {} away", at.length());
        assert_eq!(town.check(), Ok(()));
    }
}

#[test]
fn a_road_goes_over_the_river_and_not_along_it() {
    let mut slanted = 0;
    for seed in 0..40 {
        let town = town(seed);
        let (at, out) = nearest(&town.river);
        let refusal = |from, to| planned(&town, RoadSize::Lane, from, to).refusal;
        let side = out.perpendicular();
        let far = WATER / 2.0 + 115.0;
        assert_eq!(refusal(at - out * far, at + out * far), None, "seed {seed}: straight over");
        assert_eq!(refusal(at - out * far, at), Some(Refusal::InWater));
        // Square to it, and stopped short of it.
        assert_eq!(refusal(at + out * 700.0, at + out * (WATER / 2.0 + 60.0)), Some(Refusal::InWater));
        let slant = (side * 0.85 + out * 0.53) * 640.0;
        // The river may bend after it, and then it ends by the water too.
        let why = refusal(at - slant, at + slant);
        assert!(why.is_some(), "seed {seed}");
        slanted += u32::from(why == Some(Refusal::AlongWater));
    }
    assert!(slanted > 25, "{slanted} were told of the slant");
}

/// Wherever a road over the river may end, one of any size can go on from there.
#[test]
fn a_road_goes_on_from_a_bridge() {
    let mut tried = 0;
    for seed in 0..20 {
        for size in RoadSize::ALL {
            for past in [112.0, 140.0, 180.0, 230.0] {
                let mut town = town(seed);
                let (at, out) = nearest(&town.river);
                let end = at + out * (WATER / 2.0 + past);
                let plan = planned(&town, size, at - out * 320.0, end);
                if plan.refusal.is_some() {
                    continue;
                }
                tried += 1;
                town.lay(&plan, &mut Vec::new());
                for next in RoadSize::ALL {
                    let to = end + out * 400.0;
                    assert_eq!(planned(&town, next, end, to).refusal, None, "seed {seed}, {past} past, {size:?} {next:?}");
                }
            }
        }
    }
    assert!(tried > 200, "{tried} were tried");
}

/// A bent road is on its bridge as long as any of it is over the water, and the pieces
/// of its walls go end to end.
#[test]
fn a_bridge_has_walls_wherever_its_road_is_over_the_water() {
    let mut bent = 0;
    for seed in 0..30 {
        let base = town(seed);
        let (at, out) = nearest(&base.river);
        let side = out.perpendicular();
        for size in RoadSize::ALL {
            for aside in [-300.0, -120.0, 0.0, 120.0, 300.0] {
                let curve = Curve { from: at - out * 420.0, bend: at + side * aside, to: at + out * 420.0 };
                let width = wet().road(size).width;
                let plan = base.over(roads::plan_along(&base.roads, size, width, curve));
                if plan.refusal.is_some() {
                    continue;
                }
                bent += u32::from(aside != 0.0);
                let mut town = base.clone();
                town.lay(&plan, &mut Vec::new());
                let ways = roads::ways(&town.roads);
                let walls = town.river.walls(&ways);
                assert_eq!(walls.len(), 2, "seed {seed} {size:?} {aside}");
                let line = plan.curve.line();
                for k in 0..=(line.length() / 10.0) as u32 {
                    let (on, way) = line.at(k as f32 * 10.0);
                    for edge in [on + way.perpendicular() * (width / 2.0), on - way.perpendicular() * (width / 2.0)] {
                        let far = walls.iter().map(|(_, wall)| Line(wall.clone()).off(edge)).fold(f32::INFINITY, f32::min);
                        let wet = town.river.off(edge) < WATER / 2.0 - 4.0;
                        assert!(!wet || far < 9.0, "seed {seed} {size:?} {aside}: no wall by {edge:?}, {far}");
                    }
                }
                for (_, wall) in &walls {
                    for ends in wall.windows(2) {
                        assert!((50.0..95.0).contains(&ends[0].distance(ends[1])));
                    }
                }
            }
        }
    }
    assert!(bent > 100, "{bent} bent bridges");
}

/// No wall stands on another road, nor before a door.
#[test]
fn a_wall_shuts_no_road_and_no_door() {
    let mut met = 0;
    for seed in 0..20 {
        let tuning = Tuning { house_every: 0.05, needs: false, ..wet() };
        let mut rng = Rng::new(seed);
        let mut town = Town::hamlet(&mut rng, &tuning);
        let (at, out) = nearest(&town.river);
        let side = out.perpendicular();
        let slant = out + side * 0.5;
        for (size, from, to) in [
            (RoadSize::Street, at - slant * 330.0, at + slant * 600.0),
            (RoadSize::Lane, at + out * 270.0 - side * 500.0, at + out * 270.0 + side * 700.0),
            (RoadSize::Path, at + slant * 330.0, at + slant * 330.0 + side * 500.0),
        ] {
            let plan = planned(&town, size, from, to);
            if plan.refusal.is_none() {
                town.lay(&plan, &mut Vec::new());
            }
        }
        for _ in 0..1500 {
            town.step(&tuning, &mut rng, &mut Vec::new());
        }
        let ways = roads::ways(&town.roads);
        for (_, wall) in town.river.walls(&ways) {
            let wall = Line(wall);
            for k in 0..=(wall.length() / 6.0) as u32 {
                let place = wall.at(k as f32 * 6.0).0;
                met += 1;
                assert!(ways.iter().all(|way| way.line.off(place) > way.width / 2.0 - 4.0), "seed {seed}: {place:?}");
            }
            for house in &town.houses {
                let door = house.at + house.front() * (house.slab().half.y + 10.0);
                assert!(wall.off(door) > 25.0, "seed {seed}: {:?} is shut in", house.at);
            }
        }
    }
    assert!(met > 1000, "{met} places on walls");
}

/// Two roads do not meet on a bridge.
#[test]
fn no_road_meets_another_over_the_water() {
    let mut town = town(3);
    let (at, out) = nearest(&town.river);
    let plan = planned(&town, RoadSize::Lane, at - out * 400.0, at + out * 400.0);
    assert_eq!(plan.refusal, None);
    town.lay(&plan, &mut Vec::new());
    let cross = Vec2::from_angle(out.angle() + 0.8) * 260.0;
    assert!(planned(&town, RoadSize::Path, at - cross, at + cross).refusal.is_some());
    assert!(planned(&town, RoadSize::Path, at + out.perpendicular() * 300.0 + out * 200.0, at).refusal.is_some());
}

/// Two streets that go over from one place on the bank would run into one another.
#[test]
fn two_bridges_from_one_place_do_not_run_into_one_another() {
    let (mut close, mut apart) = (0, 0);
    for seed in 0..40 {
        let base = town(seed);
        let (at, out) = nearest(&base.river);
        for (size, count) in [(RoadSize::Street, &mut close), (RoadSize::Path, &mut apart)] {
            let mut town = base.clone();
            let from = at - out * 230.0;
            let to = |turn: f32| from + Vec2::from_angle(out.angle() + turn) * 560.0;
            let first = planned(&town, size, from, to(-0.44));
            if first.refusal.is_some() {
                continue;
            }
            town.lay(&first, &mut Vec::new());
            match (size, planned(&town, size, from, to(0.44)).refusal) {
                (RoadSize::Street, Some(Refusal::Close)) | (RoadSize::Path, None) => *count += 1,
                _ => {}
            }
        }
    }
    assert!(close > 20 && apart > 20, "{close} streets were refused and {apart} paths laid");
}

#[test]
fn a_bridge_serves_the_far_bank_which_empties_without_it() {
    let mut tried = 0;
    for seed in 0..8 {
        let tuning = Tuning { house_every: 0.1, ..wet() };
        let mut rng = Rng::new(seed);
        let mut town = Town::hamlet(&mut rng, &tuning);
        let mut events = Vec::new();
        let (at, out) = nearest(&town.river);
        // A street from the hamlet's lane over the river, and a lane on the far bank.
        let lane = town.roads[0].line();
        let from = lane.nearest(at - out * 500.0).0;
        let plan = planned(&town, RoadSize::Street, from, at + out * 520.0);
        if plan.refusal.is_some() {
            continue;
        }
        town.lay(&plan, &mut events);
        let wet = town.site(Building::Well, at + out.perpendicular() * 160.0, &tuning);
        assert_eq!(wet.unfit, Some(Unfit::InWater), "seed {seed}");
        // The well is on the hamlet's bank, and its water goes over the bridge.
        let dry = (0..12).map(|k| at - out * (260.0 + 20.0 * k as f32) + out.perpendicular() * 160.0);
        let mut sites = dry.map(|place| town.site(Building::Well, place, &tuning));
        let Some(site) = sites.find(|site| site.unfit.is_none()) else { continue };
        town.place(&site, &mut events);
        for _ in 0..1800 {
            town.step(&tuning, &mut rng, &mut events);
        }
        assert_eq!(town.check(), Ok(()), "seed {seed}");
        let over = |place: Vec2| (place - at).dot(out) > WATER / 2.0;
        let far = town.houses.iter().filter(|house| over(house.at) && house.families > 0).count();
        assert!(far > 0, "seed {seed}: nobody lives over the bridge");
        tried += 1;

        let bridges: Vec<u32> = (roads::ways(&town.roads).iter())
            .filter(|road| !town.river.bridges(&road.line, road.width).is_empty())
            .map(|road| road.id)
            .collect();
        assert_eq!(bridges.len(), 1, "seed {seed}");
        town.take_up(bridges[0], &mut events);
        for _ in 0..60 * 150 {
            town.step(&tuning, &mut rng, &mut events);
        }
        let far = town.houses.iter().filter(|house| over(house.at) && house.families > 0).count();
        assert_eq!(far, 0, "seed {seed}: they live there with no water");
    }
    assert!(tried >= 5, "only {tried} towns were tried");
}

/// A bridge has its sides, and a road that crosses nothing has none.
#[test]
fn a_bridge_is_drawn_where_a_road_goes_over() {
    let mut world = World::new(5, wet());
    let sides = |world: &World| {
        let mut list = DrawList::new();
        world.draw(&mut list);
        list.tagged("bridge").count()
    };
    assert_eq!(sides(&world), 0);
    let (at, out) = nearest(&world.town.river);
    let plan = planned(&world.town, RoadSize::Lane, at - out * 350.0, at + out * 350.0);
    assert_eq!(plan.refusal, None);
    world.town.lay(&plan, &mut Vec::new());
    let count = sides(&world);
    assert!(count >= 6 && count % 2 == 0, "{count}");
    engine::parts::check_gpu::<World>(&{
        let mut list = DrawList::new();
        world.draw(&mut list);
        list
    })
    .expect("the GPU draws it");
}

/// Nothing the player places is shut in by the wall of a bridge, and there is room by
/// the road before it.
#[test]
fn no_building_is_placed_behind_a_wall() {
    let tuning = wet();
    let (mut shut, mut fit) = (0, 0);
    for seed in 0..12 {
        let mut town = town(seed);
        let (at, out) = nearest(&town.river);
        let slant = out + out.perpendicular() * 0.5;
        let plan = planned(&town, RoadSize::Street, at - slant * 300.0, at + slant * 700.0);
        if plan.refusal.is_some() {
            continue;
        }
        town.lay(&plan, &mut Vec::new());
        let walls = town.river.walls(&roads::ways(&town.roads));
        for building in [Building::Well, Building::Market] {
            for k in 0..70 {
                for side in [-1.0, 1.0] {
                    let place = at + slant * (10.0 * k as f32) + slant.normalized().perpendicular() * (side * 170.0);
                    let site = town.site(building, place, &tuning);
                    shut += u32::from(site.unfit == Some(Unfit::ByBridge));
                    if site.unfit.is_none() {
                        fit += 1;
                        let front = site.house.at + site.house.front() * (site.house.slab().half.y + 10.0);
                        let off = walls.iter().map(|(_, wall)| Line(wall.clone()).off(front)).fold(f32::INFINITY, f32::min);
                        assert!(off > 15.0, "seed {seed}: {building:?} at {:?} is {off} from a wall", site.house.at);
                    }
                }
            }
        }
    }
    assert!(shut > 50 && fit > 300, "{shut} by a wall, {fit} fit");
}

/// With curves on, an end by the river is told at once, whatever else is wrong with the
/// straight line to it.
#[test]
fn a_curved_road_is_not_given_an_end_in_the_river() {
    let mut told = 0;
    for seed in 0..30 {
        let mut world = World::new(seed, wet());
        let (at, out) = nearest(&world.town.river);
        let first = planned(&world.town, RoadSize::Lane, at - out * 330.0, at + out * 330.0);
        if first.refusal.is_some() {
            continue;
        }
        world.town.lay(&first, &mut Vec::new());
        // Across the first at a sharp corner, to the bank.
        let (from, to) = (at + out * 420.0 + out.perpendicular() * 60.0, at + out * 130.0 - out.perpendicular() * 50.0);
        world.build = Build {
            tool: Some(Tool::Road(RoadSize::Lane)),
            draft: Some(Draft { from, pressed: (0, 0), ground: from, dragged: true, by_clicks: false, end: None }),
            curved: true,
            hover: Some(to),
            ..Build::default()
        };
        let straight = roads::plan(&world.town.roads, RoadSize::Lane, 104.0, from, to).refusal;
        if straight.is_none() {
            continue;
        }
        let plan = world.build.plan(&world.town, &world.tuning).expect("it is drawn");
        if world.town.river.off(plan.curve.to) < WATER / 2.0 + 100.0 {
            assert_eq!(plan.refusal, Some(Refusal::InWater), "seed {seed}, over {straight:?}");
            told += 1;
        }
    }
    assert!(told > 10, "{told} were told");
}
