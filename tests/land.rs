//! What is had of the land: fields and their grain, the buildings at the river and at the
//! hills, and what makes a street a better one to live in.

use engine::prelude::*;
use inkstead::build::Tool;
use inkstead::fields::{LEAST, MOST, Patch};
use inkstead::homes::Kind;
use inkstead::needs::{Building, Need, better};
use inkstead::river::WATER;
use inkstead::roads::{Refusal, RoadSize, plan};
use inkstead::site::Unfit;
use inkstead::town::{House, Town};
use inkstead::{Event, Tuning, World};

use crate::roads::{check, flat};

/// Flat land where a mill has the grain of its own field for so many.
fn milled(own: u32) -> Tuning {
    let mut tuning = flat();
    tuning.mill.own = own;
    tuning
}

fn town(tuning: &Tuning) -> (Town, Rng) {
    let mut rng = Rng::new(3);
    let mut town = Town::hamlet(&mut rng, tuning);
    lay(&mut town, vec2(0.0, 0.0), vec2(0.0, 1500.0));
    (town, rng)
}

fn lay(town: &mut Town, from: Vec2, to: Vec2) {
    let plan = town.over(plan(&town.roads, RoadSize::Lane, 104.0, from, to));
    assert_eq!(plan.refusal, None, "{from:?} to {to:?}");
    town.lay(&plan, &mut Vec::new());
}

fn place(town: &mut Town, building: Building, at: Vec2, tuning: &Tuning) -> u32 {
    let site = town.site(building, at, tuning);
    assert_eq!(site.unfit, None, "{building:?} at {at:?}");
    town.place(&site, &mut Vec::new())
}

fn wait(town: &mut Town, tuning: &Tuning, seconds: f32) {
    let mut rng = Rng::new(9);
    for _ in 0..(seconds / DT) as u32 {
        town.step(tuning, &mut rng, &mut Vec::new());
    }
}

fn bread(town: &Town, tuning: &Tuning) -> u32 {
    town.reach(&town.houses, tuning)
        .serves
        .iter()
        .zip(&town.houses)
        .filter(|(_, house)| Building::of(house.kind).is_some_and(Building::is_mill))
        .map(|(serves, _)| serves)
        .sum()
}

#[test]
fn a_field_is_as_large_as_it_is_drawn_and_stands_by_its_road() {
    let tuning = milled(20);
    let (town, _) = town(&tuning);
    let sound = |patch: &Patch| {
        assert_eq!(patch.unfit, None, "{patch:?}");
        let slab = patch.field.slab();
        for road in &town.roads {
            assert!(!road.footing(&town.roads, 0.0).iter().any(|road| road.overlaps(&slab)));
        }
        assert!(town.roads.iter().any(|road| road.line().off(patch.field.gate) < road.width / 2.0));
        assert!(patch.field.front().dot(patch.field.gate - patch.field.at) > 0.0, "its front is to the road");
    };
    // Of a click, by the road and off it.
    for at in [vec2(110.0, 900.0), vec2(-300.0, 900.0)] {
        let patch = town.patch(at, None);
        sound(&patch);
        assert_eq!((patch.field.wide, patch.field.deep), (5, 4));
    }
    // Drawn along the road by 480 and to 358 from it, and the other way along.
    for to in [vec2(410.0, 1380.0), vec2(410.0, 420.0)] {
        let patch = town.patch(vec2(110.0, 900.0), Some(to));
        sound(&patch);
        assert_eq!((patch.field.wide, patch.field.deep), (8, 6));
        // From where it was begun to where the hand is.
        let slab = patch.field.slab().grown(20.0);
        assert!(slab.holds(vec2(110.0, 900.0)) && slab.holds(to), "{slab:?}");
    }
    let small = town.patch(vec2(110.0, 900.0), Some(vec2(111.0, 902.0))).field;
    assert_eq!((small.wide, small.deep), (LEAST, LEAST));
    let large = town.patch(vec2(110.0, 60.0), Some(vec2(2000.0, 1500.0))).field;
    assert_eq!((large.wide, large.deep), (MOST, MOST));
    assert_eq!(town.patch(vec2(900.0, 1300.0), None).unfit, Some(Unfit::NoRoad));
}

/// The grain of a field goes to the first mill built that has room for it, and what that has
/// no room for to the next.
#[test]
fn a_mill_grinds_the_grain_of_the_fields_in_its_reach() {
    let tuning = milled(20);
    let (mut town, _) = town(&tuning);
    place(&mut town, Building::Mill, vec2(-130.0, 300.0), &tuning);
    wait(&mut town, &tuning, 11.0);
    // Nobody lacks bread, so it asks for no grain.
    assert_eq!((bread(&town, &tuning), town.hungry), (20, 0));
    // 8 by 6 squares, at 1.6 a family.
    let patch = town.patch(vec2(110.0, 900.0), Some(vec2(410.0, 1380.0)));
    assert_eq!(patch.field.grain(&tuning), 30);
    let field = town.sow(&patch, &mut Vec::new());
    assert_eq!(bread(&town, &tuning), 50);
    // More than it can grind, until there is another mill.
    let patch = town.patch(vec2(-110.0, 700.0), Some(vec2(-830.0, 1390.0)));
    assert_eq!(patch.unfit, None);
    let grain = patch.field.grain(&tuning);
    assert!(grain > 40, "{grain}");
    town.sow(&patch, &mut Vec::new());
    wait(&mut town, &tuning, 11.0);
    assert_eq!((bread(&town, &tuning), town.hungry), (70, 0));
    place(&mut town, Building::Mill, vec2(130.0, 500.0), &tuning);
    wait(&mut town, &tuning, 11.0);
    assert_eq!(bread(&town, &tuning), (40 + 30 + grain).min(140));
    // Without it, and with it out of reach.
    town.leave(field, &mut Vec::new());
    assert_eq!(bread(&town, &tuning), (40 + grain).min(140));
    let mut near = tuning.clone();
    near.field.reach = 10.0;
    assert_eq!(bread(&town, &near), 40);
}

#[test]
fn nothing_is_built_in_a_field_and_a_road_through_one_takes_it() {
    let tuning = milled(20);
    let (mut town, _) = town(&tuning);
    let patch = town.patch(vec2(110.0, 700.0), Some(vec2(600.0, 1300.0)));
    let id = town.sow(&patch, &mut Vec::new());
    place(&mut town, Building::Well, vec2(-120.0, 300.0), &tuning);
    wait(&mut town, &tuning, 60.0);
    let field = town.fields[0].clone();
    assert!(town.houses.len() > 6);
    for house in &town.houses {
        assert!(!house.slab().grown(-2.0).overlaps(&field.slab()), "{house:?}");
    }
    assert!(town.trees.iter().all(|tree| !field.slab().holds(tree.at)));
    assert_eq!(town.site(Building::Well, field.at - vec2(170.0, 0.0), &tuning).unfit, Some(Unfit::OnField));
    assert_eq!(town.patch(vec2(110.0, 900.0), None).unfit, Some(Unfit::OnField));

    let through = plan(&town.roads, RoadSize::Lane, 104.0, vec2(0.0, 1000.0), vec2(900.0, 1000.0));
    assert_eq!(town.fields_in_the_way(&through), [id]);
    let mut events = Vec::new();
    let mut other = town.clone();
    other.lay(&through, &mut events);
    assert!(other.fields.is_empty() && events.contains(&Event::FieldGone { id }));
    // Without its road nobody comes to it.
    let road = town.roads.iter().find(|road| road.line().off(field.gate) < 60.0).expect("it is by one").id;
    assert_eq!(town.fields_left_by(road), [id]);
    town.take_up(road, &mut events);
    assert!(town.fields.is_empty());
}

/// A river and a road along it, of the first seeds that have them so.
fn by_the_river(tuning: &Tuning) -> impl Iterator<Item = (u64, Town, Vec2, Vec2)> + '_ {
    (0..14).filter_map(|seed| {
        let mut town = Town::hamlet(&mut Rng::new(seed), tuning);
        let river = town.river.line()?.clone();
        let (at, way) = river.at(river.length() / 2.0);
        let out = way.perpendicular();
        let out = if at.dot(out) > 0.0 { out * -1.0 } else { out };
        let road = at + out * 640.0;
        let plan = town.over(plan(&town.roads, RoadSize::Lane, 104.0, road - way * 380.0, road + way * 380.0));
        if plan.refusal.is_some() {
            return None;
        }
        town.lay(&plan, &mut Vec::new());
        Some((seed, town, at, out))
    })
}

#[test]
fn a_watermill_stands_at_the_river_with_a_way_to_a_road() {
    let mut tuning = Tuning { hills: false, ..Tuning::default() };
    (tuning.watermill.first, tuning.fishery.first) = (0, 0);
    let mut tried = 0;
    for (seed, mut town, at, out) in by_the_river(&tuning) {
        for building in [Building::Watermill, Building::Fishery] {
            let site = town.site(building, at + out * 220.0, &tuning);
            if site.unfit.is_some() {
                assert!(matches!(site.unfit, Some(Unfit::Taken | Unfit::OnARoad | Unfit::NoWay | Unfit::InWater)), "{seed}: {:?}", site.unfit);
                continue;
            }
            tried += 1;
            let river = &town.river;
            let half = site.house.slab().half;
            // Its back is over the edge of the water, and the rest of it on land.
            assert!(river.off(site.house.at) < WATER / 2.0 + half.y + 45.0, "{seed}");
            assert!(!river.wets(&site.house.dry()), "{seed}");
            let track = site.house.track().expect("it has a way");
            assert!(!river.wets(&track) && track.half.x * 2.0 < 620.0);
            assert!(site.house.front().dot(out) > 0.95);
            let id = town.place(&site, &mut Vec::new());
            // Nothing comes to stand in its way.
            let around = (0..12).map(|k| Vec2::from_angle(k as f32 * 0.52) * 220.0);
            let well = around.map(|at| town.site(Building::Well, at, &tuning)).find(|site| site.unfit.is_none());
            town.place(&well.expect("there is room for one"), &mut Vec::new());
            wait(&mut town, &tuning, 40.0);
            assert!(town.houses.iter().any(|house| house.id == id), "{seed}: it was cut off");
            assert!(town.houses.iter().all(|house| house.id == id || !house.slab().grown(-4.0).overlaps(&track)));
            check(&town, "by the river");
            town.take_down(id, &mut Vec::new());
            break;
        }
    }
    assert!(tried > 4, "{tried}");
    let (_, town, _, _) = by_the_river(&tuning).next().expect("one of them");
    assert_eq!(town.site(Building::Fishery, vec2(0.0, 0.0), &tuning).unfit, Some(Unfit::NotAtRiver));
}

#[test]
fn hills_are_clear_of_the_hamlet_and_of_the_river_and_roads_go_round_them() {
    let mut tuning = Tuning::default();
    tuning.quarry.first = 0;
    let mut quarries = 0;
    for seed in 0..40 {
        let mut town = Town::hamlet(&mut Rng::new(seed), &tuning);
        let hills = town.hills.0.clone();
        assert!((4..=20).contains(&hills.len()), "{seed}: {}", hills.len());
        for hill in &hills {
            assert!(hill.at.length() > 900.0 + hill.reach());
            assert!(town.river.off(hill.at) > WATER / 2.0 + hill.reach());
            assert!(town.trees.iter().all(|tree| tree.at.distance(hill.at) > hill.reach()));
        }
        let hill = &hills[0];
        let way = hill.at.normalized();
        let through = plan(&town.roads, RoadSize::Lane, 104.0, hill.at - way * 500.0, hill.at + way * 300.0);
        let refusal = town.over(through).refusal;
        assert!(refusal.is_some(), "{seed}");
        assert_eq!(town.hills.refuses(&plan(&[], RoadSize::Lane, 104.0, hill.at, hill.at + vec2(400.0, 0.0))), Some(Refusal::OnHill));
        assert_eq!(town.hills.refuses(&plan(&[], RoadSize::Lane, 104.0, vec2(0.0, 0.0), vec2(300.0, 0.0))), None);

        // A road to a little before it, and a quarry in its foot.
        let end = hill.at - way * (hill.reach() + 420.0);
        let road = plan(&town.roads, RoadSize::Lane, 104.0, end - way.perpendicular() * 300.0, end + way.perpendicular() * 300.0);
        let road = town.over(road);
        if road.refusal.is_some() {
            continue;
        }
        town.lay(&road, &mut Vec::new());
        let site = town.site(Building::Quarry, hill.at - way * hill.reach(), &tuning);
        if site.unfit.is_none() {
            quarries += 1;
            assert!(town.hills.off(site.house.at) < 100.0);
            town.place(&site, &mut Vec::new());
            wait(&mut town, &tuning, 1.0);
        }
        town.check().expect("all of it is well");
    }
    assert!(quarries > 8, "{quarries}");
}

/// By one kind of comfort there is room for a family more, by two for two, and by two of
/// one kind no more than by one.
#[test]
fn a_better_street_has_room_for_more() {
    assert_eq!([0, 1, 2, 3, 5].map(better), [0, 1, 2, 2, 3]);
    let mut tuning = flat();
    tuning.well.serves = 200;
    for numbers in [&mut tuning.cross, &mut tuning.garden, &mut tuning.inn] {
        (numbers.first, numbers.every, numbers.reach) = (0, 0, 1300.0);
    }
    let (mut town, _) = town(&tuning);
    place(&mut town, Building::Well, vec2(130.0, 200.0), &tuning);
    place(&mut town, Building::Mill, vec2(-130.0, 700.0), &tuning);
    place(&mut town, Building::Market, vec2(130.0, 800.0), &tuning);
    place(&mut town, Building::Well, vec2(-130.0, 1000.0), &tuning);
    wait(&mut town, &tuning, 100.0);
    let room = |town: &Town| -> u32 { town.houses.iter().map(House::room).sum() };

    let site = town.site(Building::Garden, vec2(-150.0, 1350.0), &tuning);
    assert_eq!(site.unfit, None);
    let gain = town.gain(&site, &tuning);
    assert!(gain.count > 0 && gain.count as usize == gain.houses.len(), "{gain:?}");
    town.place(&site, &mut Vec::new());
    let ids: Vec<u32> = town.houses.iter().map(|house| house.id).collect();
    wait(&mut town, &tuning, 10.0);
    let better: Vec<&House> = town.houses.iter().filter(|house| house.comforts > 0 && ids.contains(&house.id)).collect();
    assert!(better.len() >= gain.houses.len(), "{} and {}", better.len(), gain.houses.len());
    assert!(better.iter().all(|house| house.room() == house.kind.room() + 1 && house.met.has(Need::Comfort)));

    place(&mut town, Building::Cross, vec2(130.0, 1150.0), &tuning);
    let along = (0..24).map(|k| town.site(Building::Inn, vec2(if k % 2 == 0 { 130.0 } else { -130.0 }, 1350.0 - 25.0 * k as f32), &tuning));
    let inn = along.into_iter().find(|site| site.unfit.is_none()).expect("there is room for one");
    town.place(&inn, &mut Vec::new());
    wait(&mut town, &tuning, 120.0);
    let best: Vec<_> = town.houses.iter().map(|house| (house.comforts, house.families, house.kind.room(), house.held)).collect();
    assert!(best.iter().any(|&(comforts, families, room, _)| comforts == 3 && families == room + 2), "{best:?}");
    // More than the same houses had room for by themselves, and there are families in it.
    let (sum, plain) = (best.iter().map(|house| house.1).sum::<u32>(), best.iter().map(|house| house.2).sum::<u32>());
    assert!(room(&town) >= plain + 4 && sum >= plain + 4, "{best:?}");
    // And when it is taken down again they stay, crowded, or with `leaving` go.
    let before = town.count().families;
    let gone: Vec<u32> = (town.houses.iter())
        .filter(|house| matches!(house.kind, Kind::Garden | Kind::Cross | Kind::Inn))
        .map(|house| house.id)
        .collect();
    for id in gone {
        town.take_down(id, &mut Vec::new());
    }
    wait(&mut town, &tuning, 60.0);
    assert!(town.count().families >= before);
    let tuning = Tuning { leaving: true, ..tuning };
    wait(&mut town, &tuning, 200.0);
    town.check().expect("all of it is well");
    assert!(town.houses.iter().all(|house| house.families <= house.kind.room()));
}

/// Drawn with the mouse, as a player would.
#[test]
fn a_field_is_dragged_out_and_given_up() {
    let mut world = World::new(1, milled(20));
    world.tuning.river = false;
    world.town = Town::hamlet(&mut Rng::new(1), &world.tuning.clone());
    let mut events = Vec::new();
    world.build.tool = Some(Tool::Field);
    let input = |x: i32, y: i32, down: bool| Input { pointer: Some((x, y)), mouse_left: down, ..Input::NONE };
    // Where on the canvas the ground is by the hamlet's road.
    let camera = world.view.camera(&world.tuning);
    let on = |at: Vec2| {
        let at = camera.project(at.at_height(0.0), inkstead::CANVAS).expect("before the camera");
        (at.x as i32, at.y as i32)
    };
    let road = &world.town.roads[0];
    let line = road.line();
    let (at, way) = line.at(line.length() * 0.5);
    let from = at + way.perpendicular() * 110.0;
    let (a, b) = (on(from), on(from + way.perpendicular() * 250.0 + way * 250.0));
    world.step(&input(a.0, a.1, false), &mut events);
    world.step(&input(a.0, a.1, true), &mut events);
    assert!(world.build.corner.is_some() && world.town.fields.is_empty());
    for k in 1..=10 {
        world.step(&input(a.0 + (b.0 - a.0) * k / 10, a.1 + (b.1 - a.1) * k / 10, true), &mut events);
    }
    world.step(&input(b.0, b.1, false), &mut events);
    assert_eq!(world.town.fields.len(), 1, "{events:?}");
    assert!(events.iter().any(|event| matches!(event, Event::FieldSown { .. })));
    // It is given up by what takes roads up.
    let middle = on(world.town.fields[0].at);
    world.build.tool = Some(Tool::TakeUp);
    world.step(&input(middle.0, middle.1, false), &mut events);
    world.step(&input(middle.0, middle.1, true), &mut events);
    assert!(world.town.fields.is_empty(), "{:?}", world.build);
}
