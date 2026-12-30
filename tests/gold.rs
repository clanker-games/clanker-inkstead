//! Gold: what families pay and what things cost, what comes back, that nobody is ever stuck
//! for the want of it, and that nobody who has come leaves.

use engine::prelude::*;
use inkstead::build::Tool;
use inkstead::homes::Kind;
use inkstead::needs::{Building, Met, Need, Rank};
use inkstead::purse::{Purse, UNDO, pays};
use inkstead::roads::{Refusal, RoadSize, plan};
use inkstead::site::Unfit;
use inkstead::town::{House, Town, Wanting};
use inkstead::{CANVAS, Event, Tuning, World, ledger, menu};

use crate::needs::free;
use crate::roads::flat;

/// Flat land where things cost gold, all of them earned.
fn dear() -> Tuning {
    let mut tuning = Tuning { money: true, ..flat() };
    for building in Building::ALL {
        free(&mut tuning, building);
    }
    tuning
}

fn hamlet(tuning: &Tuning, gold: u32) -> (Town, Rng) {
    let mut rng = Rng::new(3);
    let mut town = Town::hamlet(&mut rng, tuning);
    town.purse.gold = gold;
    (town, rng)
}

fn wait(town: &mut Town, rng: &mut Rng, tuning: &Tuning, seconds: f32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..(seconds / DT) as u32 {
        town.step(tuning, rng, &mut events);
    }
    events
}

fn place(town: &mut Town, building: Building, at: Vec2, tuning: &Tuning) -> u32 {
    let site = town.site(building, at, tuning);
    assert_eq!(site.unfit, None, "{building:?} at {at:?}");
    town.place(&site, &mut Vec::new())
}

fn lay(town: &mut Town, size: RoadSize, from: Vec2, to: Vec2, tuning: &Tuning) -> u32 {
    let plan = town.over(plan(&town.roads, size, tuning.road(size).width, from, to).priced(tuning));
    assert_eq!(plan.refusal, None);
    town.lay(&plan, &mut Vec::new());
    plan.price()
}

#[test]
fn a_family_pays_more_for_each_thing_it_has() {
    let gold = Tuning::default().gold;
    let of = |have: usize, comforts| {
        let has = |k| have > k;
        pays(3, Met { water: has(0), bread: has(1), work: has(2), chapel: false, comfort: comforts > 0 }, comforts, &gold)
    };
    let all = [of(0, 0), of(1, 0), of(2, 0), of(3, 0), of(3, 1), of(3, 2), of(3, 4)];
    assert!(all.is_sorted_by(|a, b| a < b), "{all:?}");
    assert_eq!(all[0], 3 * (gold.family * 100.0) as u32);
}

/// What the page says comes in in a minute is what does.
#[test]
fn what_is_told_comes_in() {
    let tuning = dear();
    let (mut town, mut rng) = hamlet(&tuning, 0);
    place(&mut town, Building::Well, vec2(-150.0, 90.0), &tuning);
    place(&mut town, Building::Mill, vec2(700.0, 60.0), &tuning);
    wait(&mut town, &mut rng, &tuning, 120.0);
    let (before, rate) = (town.purse.gold, town.purse.rate);
    assert!(rate > 1000, "{rate}");
    wait(&mut town, &mut rng, &tuning, 60.0);
    let came = town.purse.gold - before;
    // It may have grown a little.
    assert!((rate / 100 - 1..=town.purse.rate / 100 + 1).contains(&came), "{came} for {rate}");
    let of_houses: u32 = town.houses.iter().map(|house| pays(house.families, house.met, house.comforts, &tuning.gold)).sum();
    assert_eq!(of_houses, town.purse.rate);
}

/// A slip of the hand costs nothing, and later half is lost.
#[test]
fn what_is_taken_away_gives_gold_back() {
    let tuning = dear();
    let (mut town, mut rng) = hamlet(&tuning, 1000);
    let price = town.price(Building::Mill, &tuning);
    let mill = place(&mut town, Building::Mill, vec2(700.0, 60.0), &tuning);
    let road = lay(&mut town, RoadSize::Street, vec2(0.0, 0.0), vec2(0.0, 800.0), &tuning);
    let patch = town.patch(vec2(110.0, 400.0), None).priced(&tuning);
    let field = town.sow(&patch, &mut Vec::new());
    assert!(price > 0 && road > 0 && patch.price > 0);
    assert_eq!(town.purse.gold, 1000 - price - road - patch.price);
    let laid = town.roads.iter().find(|road| road.size == RoadSize::Street).expect("laid").id;
    let undone = |town: &Town| {
        let mut town = town.clone();
        town.take_down(mill, &mut Vec::new());
        town.leave(field, &mut Vec::new());
        assert_eq!(town.back_for_road(laid), town.roads.iter().find(|road| road.id == laid).expect("it is").back(town.clock));
        town.take_up(laid, &mut Vec::new());
        town.purse.gold
    };
    assert_eq!(undone(&town), 1000);
    // With the road goes the field by it.
    let back = town.back_for_road(laid);
    let mut other = town.clone();
    other.take_up(laid, &mut Vec::new());
    assert_eq!((other.purse.gold, other.fields.len()), (town.purse.gold + back, 0));

    wait(&mut town, &mut rng, &tuning, UNDO as f32 * DT + 1.0);
    town.purse.gold = 0;
    assert_eq!(undone(&town), price / 2 + road / 2 + patch.price / 2);
}

/// However a road is cut, laid on and taken up again, nobody grows rich by it, and the lane
/// that was there gives nothing.
#[test]
fn no_gold_is_made_of_roads() {
    let tuning = dear();
    let (mut town, _) = hamlet(&tuning, 5000);
    let mut rng = Rng::new(9);
    for round in 0..400 {
        if rng.chance(0.55) || town.roads.is_empty() {
            let place = |rng: &mut Rng| vec2(rng.range_f32(-1800.0, 1800.0), rng.range_f32(-1800.0, 1800.0));
            let (from, to) = (place(&mut rng), place(&mut rng));
            let size = RoadSize::ALL[rng.index(3)];
            let plan = plan(&town.roads, size, tuning.road(size).width, from, to).priced(&tuning);
            if plan.refusal.is_none() && town.purse.has(plan.price()) {
                town.lay(&plan, &mut Vec::new());
            }
        } else {
            let id = town.roads[rng.index(town.roads.len())].id;
            town.take_up(id, &mut Vec::new());
        }
        let worth: u32 = town.roads.iter().map(|road| road.back(town.clock)).sum();
        // Each is rounded to a whole piece.
        assert!(town.purse.gold + worth <= 5000 + round / 2 + 2, "{round}: {} and {worth}", town.purse.gold);
    }
    let ids: Vec<u32> = town.roads.iter().map(|road| road.id).collect();
    ids.into_iter().for_each(|id| town.take_up(id, &mut Vec::new()));
    assert!(town.purse.gold <= 5000 + 40, "{}", town.purse.gold);
}

/// The second of a thing costs more than the first, the first well nothing.
#[test]
fn each_further_one_costs_more() {
    let tuning = Tuning::default();
    let (mut town, _) = hamlet(&tuning, 0);
    for building in Building::ALL {
        let mut last = town.price(building, &tuning);
        assert_eq!(last == 0, building == Building::Well);
        for k in 1..6 {
            town.houses.push(inkstead::town::House::new(1000 + k, building.kind(), Vec2::ZERO));
            let price = town.price(building, &tuning);
            assert!(price > last, "{building:?}: {price} after {last}");
            last = price;
        }
    }
    let free = Tuning { money: false, ..tuning };
    assert!(Building::ALL.into_iter().all(|building| town.price(building, &free) == 0));
}

/// A town with nothing left, not a house nor a road, and no gold, can still be begun again.
#[test]
fn nobody_is_ever_stuck() {
    let tuning = Tuning { money: true, river: false, hills: false, ..Tuning::default() };
    let (mut town, mut rng) = hamlet(&tuning, 0);
    let ids: Vec<u32> = town.roads.iter().map(|road| road.id).collect();
    ids.into_iter().for_each(|id| town.take_up(id, &mut Vec::new()));
    assert!(town.houses.is_empty() && town.purse.gold == 0);
    wait(&mut town, &mut rng, &tuning, 1.0);
    town.rank = Rank::Town;
    assert_eq!(lay(&mut town, RoadSize::Path, vec2(-600.0, 0.0), vec2(600.0, 0.0), &tuning), 0);
    let well = town.site(Building::Well, vec2(0.0, 90.0), &tuning);
    assert_eq!((well.unfit, well.price), (None, 0));
    town.place(&well, &mut Vec::new());
    // What was a town wants bread and work before anybody comes.
    for (building, at) in [(Building::Mill, vec2(-300.0, 90.0)), (Building::Market, vec2(400.0, -90.0))] {
        let price = town.price(building, &tuning);
        let seconds = town.purse.wait(price);
        assert!(seconds < 20 * 60, "{seconds}");
        wait(&mut town, &mut rng, &tuning, seconds as f32 + 1.0);
        assert!(town.purse.has(price), "{:?} for {price}", town.purse);
        place(&mut town, building, at, &tuning);
    }
    wait(&mut town, &mut rng, &tuning, 60.0);
    assert!(town.count().families > 4, "{:?}", town.count());
}

/// All that a town lives by is taken from it, and nobody goes: they pay less, no more come,
/// and it goes on where it was once it is given back.
#[test]
fn whoever_has_come_stays() {
    let tuning = Tuning { village_at: 20, ..dear() };
    let (mut town, mut rng) = hamlet(&tuning, 100_000);
    lay(&mut town, RoadSize::Street, vec2(0.0, 0.0), vec2(0.0, 1300.0), &tuning);
    let all = [
        (Building::Well, vec2(300.0, 90.0)),
        (Building::Well, vec2(200.0, 700.0)),
        (Building::Mill, vec2(200.0, 1100.0)),
        (Building::Market, vec2(300.0, -90.0)),
        (Building::Garden, vec2(-200.0, 700.0)),
    ];
    let ids: Vec<u32> = all.iter().map(|&(building, at)| place(&mut town, building, at, &tuning)).collect();
    wait(&mut town, &mut rng, &tuning, 200.0);
    let (families, rate) = (town.count().families, town.purse.rate);
    assert!(families > 24 && town.rank == Rank::Village, "{families}");
    for id in ids {
        town.take_down(id, &mut Vec::new());
        let events = wait(&mut town, &mut rng, &tuning, 100.0);
        let gone = |event: &&Event| matches!(event, Event::FamilyLeft { .. });
        assert_eq!(events.iter().filter(gone).count(), 0);
        assert!(town.count().families >= families);
        town.check().expect("all is well");
    }
    let left = town.count().families;
    assert!(town.purse.rate * 3 < rate, "{} of {rate}", town.purse.rate);
    let events = wait(&mut town, &mut rng, &tuning, 200.0);
    assert!(!events.iter().any(|event| matches!(event, Event::FamilyCame { .. })), "none comes without water");
    assert_eq!(town.count().families, left);
    for (building, at) in all {
        place(&mut town, building, at, &tuning);
    }
    wait(&mut town, &mut rng, &tuning, 100.0);
    assert!(town.purse.rate >= rate, "{} after {rate}", town.purse.rate);
}

/// A third floor is for a house by a chapel, in a street with some comfort.
#[test]
fn a_tall_house_wants_a_better_street() {
    let mut tuning = dear();
    tuning.guildhall.first = 1000;
    let (mut town, mut rng) = hamlet(&tuning, 100_000);
    lay(&mut town, RoadSize::Street, vec2(0.0, 0.0), vec2(0.0, 1300.0), &tuning);
    for (building, at) in [
        (Building::Well, vec2(300.0, 90.0)),
        (Building::Well, vec2(200.0, 700.0)),
        (Building::Mill, vec2(200.0, 1100.0)),
        (Building::Market, vec2(300.0, -90.0)),
        (Building::Chapel, vec2(-200.0, 700.0)),
    ] {
        place(&mut town, building, at, &tuning);
    }
    let tall = |town: &Town| town.houses.iter().filter(|house| matches!(house.kind, Kind::Home(home) if home.floors > 2)).count();
    wait(&mut town, &mut rng, &tuning, 300.0);
    assert_eq!(tall(&town), 0);
    let said = town.advice(&tuning).map_or(String::new(), |(words, _)| words);
    assert!(said.contains("stone cross, and houses by it grow taller"), "{said}");
    place(&mut town, Building::Garden, vec2(-200.0, 300.0), &tuning);
    wait(&mut town, &mut rng, &tuning, 200.0);
    assert!(tall(&town) > 0);
}

/// A street of full houses with all they need but a chapel, with the ground for more about it.
fn street(tuning: &Tuning) -> (Town, Rng) {
    let (mut town, mut rng) = hamlet(tuning, 100_000);
    lay(&mut town, RoadSize::Street, vec2(0.0, 0.0), vec2(0.0, 1300.0), tuning);
    for (building, at) in [
        (Building::Well, vec2(300.0, 90.0)),
        (Building::Well, vec2(200.0, 700.0)),
        (Building::Mill, vec2(200.0, 1100.0)),
        (Building::Market, vec2(300.0, -90.0)),
    ] {
        place(&mut town, building, at, tuning);
    }
    wait(&mut town, &mut rng, tuning, 200.0);
    (town, rng)
}

fn floors(town: &Town, least: impl Fn(&House) -> bool) -> u32 {
    let of = |house: &House| if let Kind::Home(home) = house.kind { home.floors as u32 } else { 0 };
    town.houses.iter().filter(|house| least(house)).map(of).sum()
}

/// What made room for its last family went, and that family stays: the house grows all the same.
#[test]
fn a_crowded_house_grows() {
    let tuning = dear();
    let (mut town, mut rng) = street(&tuning);
    let garden = place(&mut town, Building::Garden, vec2(-200.0, 300.0), &tuning);
    wait(&mut town, &mut rng, &tuning, 12.0);
    town.take_down(garden, &mut Vec::new());
    wait(&mut town, &mut rng, &tuning, 300.0);
    let stuck = |house: &&House| {
        let low = matches!(house.kind, Kind::Home(home) if home.floors < home.most.min(2));
        low && house.families > house.room() && house.met.water && house.met.bread && house.met.work
    };
    assert_eq!(town.houses.iter().filter(stuck).count(), 0);
}

/// A chapel that is taken away again for all its gold has raised no house.
#[test]
fn nothing_is_raised_by_a_chapel_lent_for_nothing() {
    let mut tuning = dear();
    tuning.chapel.first = 0;
    let (mut town, mut rng) = street(&tuning);
    place(&mut town, Building::Garden, vec2(-200.0, 300.0), &tuning);
    wait(&mut town, &mut rng, &tuning, 200.0);
    let tall = |town: &Town| floors(town, |house| matches!(house.kind, Kind::Home(home) if home.floors > 2));
    let gold = town.purse.gold;
    let chapel = place(&mut town, Building::Chapel, vec2(-200.0, 700.0), &tuning);
    wait(&mut town, &mut rng, &tuning, 19.0);
    town.take_down(chapel, &mut Vec::new());
    assert!(town.purse.gold >= gold);
    wait(&mut town, &mut rng, &tuning, 100.0);
    assert_eq!(tall(&town), 0);
    // One that stands does raise them.
    place(&mut town, Building::Chapel, vec2(-200.0, 700.0), &tuning);
    wait(&mut town, &mut rng, &tuning, 200.0);
    assert!(tall(&town) > 0);
}

/// Who has no water stays, in the house as it is.
#[test]
fn no_house_grows_that_lacks_something() {
    let tuning = dear();
    let (mut town, mut rng) = street(&tuning);
    place(&mut town, Building::Garden, vec2(-200.0, 300.0), &tuning);
    place(&mut town, Building::Chapel, vec2(-200.0, 700.0), &tuning);
    let wells: Vec<u32> = town.houses.iter().filter(|house| Building::of(house.kind) == Some(Building::Well)).map(|house| house.id).collect();
    for well in wells {
        town.take_down(well, &mut Vec::new());
    }
    let before = floors(&town, |_| true);
    let count = town.houses.len();
    wait(&mut town, &mut rng, &tuning, 200.0);
    assert!(town.houses.len() <= count && floors(&town, |_| true) <= before);
}

/// The road laid last can be undone by itself, whatever was drawn from its end.
#[test]
fn a_new_road_is_undone_by_itself() {
    let tuning = dear();
    let (mut town, mut rng) = hamlet(&tuning, 1000);
    let from = town.roads[0].to;
    let on = (town.roads[0].to - town.roads[0].from).normalized();
    wait(&mut town, &mut rng, &tuning, 30.0);
    let gold = town.purse.gold;
    let size = town.roads[0].size;
    lay(&mut town, size, from, from + on * 1000.0, &tuning);
    let new = town.roads.last().expect("laid").id;
    let paid = gold - town.purse.gold;
    lay(&mut town, RoadSize::Path, from, from + vec2(-on.y, on.x) * 400.0, &tuning);
    let side = town.roads.last().expect("laid").id;
    town.take_up(side, &mut Vec::new());
    assert!(paid > 0 && town.roads.len() == 2, "{paid} {}", town.roads.len());
    town.take_up(new, &mut Vec::new());
    assert_eq!((town.purse.gold, town.roads.len()), (gold, 1));
}

/// What has to wait for gold hides nothing that can be done now, and a few houses hide no
/// ground that wants something else.
#[test]
fn the_page_tells_what_can_be_done() {
    let mut tuning = dear();
    tuning.chapel.first = 0;
    tuning.guildhall.first = 0;
    let (mut town, _) = street(&tuning);
    let told = |town: &Town| town.advice(&tuning).map_or(String::new(), |(words, _)| words);
    assert!(told(&town).contains("guildhall"), "{}", told(&town));
    town.purse.gold = 10;
    let said = told(&town);
    assert!(!said.contains("guildhall") && !said.contains("chapel") && !said.is_empty(), "{said}");
    // Three houses at the end of their work, and more ground that wants water.
    town.full = true;
    town.barren = Some(Need::Water);
    let places: Vec<Vec2> = town.houses.iter().map(|house| house.at).collect();
    town.wanting = places.iter().take(4).map(|&at| Wanting { at, facing: 0.0, need: Need::Water }).collect();
    for house in &mut town.houses {
        (house.held, house.met.water, house.met.bread, house.met.work) = (None, true, true, true);
    }
    for house in town.houses.iter_mut().filter(|house| house.kind.room() > 0).take(3) {
        house.held = Some(Need::Work);
    }
    assert!(told(&town).contains("Free ground wants a well"), "{}", told(&town));
    town.wanting.truncate(2);
    assert!(told(&town).contains("houses want more work"), "{}", told(&town));
}

fn at(world: &World, place: Vec2) -> (i32, i32) {
    let on = world.view.camera(&world.tuning).project(place.at_height(0.0), CANVAS).expect("before the camera");
    (on.x as i32, on.y as i32)
}

fn press(world: &mut World, pointer: (i32, i32), down: bool) -> Vec<Event> {
    let mut events = Vec::new();
    world.step(&Input { pointer: Some(pointer), mouse_left: down, ..Input::NONE }, &mut events);
    events
}

/// With too little gold a press does nothing and says so, for a building, a road and a field.
#[test]
fn what_is_too_dear_is_refused() {
    let mut world = World::new(1, dear());
    world.stopped = true;
    world.town.purse.gold = 3;
    let (from, to) = (at(&world, vec2(-40.0, -95.0)), at(&world, vec2(-40.0, -620.0)));
    world.build.tool = Some(Tool::Place(Building::Market));
    press(&mut world, from, false);
    let events = press(&mut world, from, true);
    assert!(events.contains(&Event::NotPlaced { why: Unfit::Gold }), "{events:?}");
    press(&mut world, from, false);
    for (tool, why) in [
        (Tool::Road(RoadSize::Lane), Event::RoadRefused { why: Refusal::Gold }),
        (Tool::Field, Event::NotPlaced { why: Unfit::Gold }),
    ] {
        world.build.tool = Some(tool);
        press(&mut world, from, true);
        press(&mut world, to, true);
        let events = press(&mut world, to, false);
        assert!(events.contains(&why), "{tool:?}: {events:?}");
    }
    // Told as it is, and not as what a field at the quill would lack.
    assert_eq!(world.build.refused_field(), Some(Unfit::Gold));
    assert_eq!((world.town.purse.gold, world.town.roads.len(), world.town.fields.len()), (3, 1, 0));
    // The footpath is free.
    world.build.tool = Some(Tool::Road(RoadSize::Path));
    press(&mut world, from, true);
    press(&mut world, to, true);
    let events = press(&mut world, to, false);
    assert!(events.iter().any(|event| matches!(event, Event::RoadLaid { .. })), "{events:?}");
}

/// The panel with the largest town there may be stays clear of the paces, and what every card
/// says fits on it.
#[test]
fn the_page_has_room_for_the_gold() {
    let mut world = World::new(1, Tuning::default());
    world.name = "Brackenbourne".to_string();
    for (k, building) in Building::ALL.into_iter().enumerate() {
        world.town.houses.push(inkstead::town::House::new(1000 + k as u32, building.kind(), vec2(0.0, 300.0)));
    }
    world.town.houses[0].families = 999;
    world.town.houses[0].met = Met { water: true, bread: true, work: true, chapel: true, comfort: true };
    world.town.purse = Purse { gold: 99_999, rate: 499_900, ..world.town.purse };
    let pace = menu::pace_card(0).x as i32;
    let wide = (0..CANVAS.0 as i32).filter(|&x| ledger::covers(&world.name, &world.town, &world.tuning, (x, 10))).count();
    println!("{wide} of {pace}");
    assert!(!ledger::covers(&world.name, &world.town, &world.tuning, (pace - 4, 10)));
    assert_eq!(ledger::costs(0, &world), Some(("Free".to_string(), true)));
    world.town.purse = Purse { gold: 10, rate: 6000, ..world.town.purse };
    assert_eq!(ledger::costs(10, &world), Some(("10 gold".to_string(), true)));
    assert_eq!(ledger::costs(30, &world), Some(("30 gold, in 20 seconds".to_string(), false)));
    assert_eq!(ledger::costs(250, &world), Some(("250 gold, in 4 minutes".to_string(), false)));
}

/// A town kept before there was gold opens, with some.
#[test]
fn a_town_kept_before_there_was_gold_opens() {
    let world = World::new(5, Tuning::default());
    let save = world.save().expect("it is kept");
    let mut kept: serde_json::Value = save.read().expect("it reads");
    fn old(value: &mut serde_json::Value) {
        const NEW: [&str; 5] = ["purse", "paid", "placed", "laid", "cost"];
        match value {
            serde_json::Value::Object(of) => {
                of.retain(|name, _| !NEW.contains(&name.as_str()));
                of.values_mut().for_each(old);
            }
            serde_json::Value::Array(of) => of.iter_mut().for_each(old),
            _ => {}
        }
    }
    old(&mut kept);
    assert!(kept["town"]["purse"].is_null() && !kept["town"]["houses"].is_null());
    let save = Save::of(&kept);
    let opened = World::load(5, Tuning::default(), &save).expect("it opens");
    assert_eq!(opened.town.purse.gold, Purse::default().gold);
    assert_eq!(opened.town.houses.len(), world.town.houses.len());
}
