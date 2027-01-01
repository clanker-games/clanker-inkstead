//! Faults that a night of play and review found, each as the player met it.

use engine::prelude::*;
use inkstead::build::Tool;
use inkstead::homes::Kind;
use inkstead::needs::{Building, Need, Rank};
use inkstead::people::{Errand, People};
use inkstead::roads::{RoadSize, plan};
use inkstead::site::Unfit;
use inkstead::town::{GROWING, House, Town, Wanting};
use inkstead::{CANVAS, Tuning, World, ledger, menu};

use crate::needs::free;
use crate::roads::flat;

struct Lane {
    town: Town,
    tuning: Tuning,
    rng: Rng,
}

impl Lane {
    /// Flat land with a lane `long` down from the hamlet's.
    fn new(long: f32) -> Lane {
        let (mut rng, mut tuning) = (Rng::new(3), flat());
        for building in Building::ALL {
            free(&mut tuning, building);
        }
        let mut lane = Lane { town: Town::hamlet(&mut rng, &tuning), tuning, rng };
        for k in 0..(long / 700.0).ceil() as u32 {
            let down = |k: u32| vec2(0.0, (700.0 * k as f32).min(long));
            lane.road(down(k), down(k + 1));
        }
        lane
    }

    fn road(&mut self, from: Vec2, to: Vec2) {
        let plan = plan(&self.town.roads, RoadSize::Lane, 104.0, from, to);
        assert_eq!(plan.refusal, None, "{from:?} to {to:?}");
        self.town.lay(&plan, &mut Vec::new());
    }

    fn place(&mut self, building: Building, at: Vec2) -> u32 {
        let site = self.town.site(building, at, &self.tuning);
        assert_eq!(site.unfit, None, "{building:?} at {at:?}");
        self.town.place(&site, &mut Vec::new())
    }

    fn wait(&mut self, seconds: f32) {
        for _ in 0..(seconds / DT) as u32 {
            self.town.step(&self.tuning, &mut self.rng, &mut Vec::new());
        }
    }

    fn told(&self) -> String {
        self.town.advice(&self.tuning).map_or(String::new(), |(words, _)| words)
    }

    fn serves(&self, id: u32) -> u32 {
        let k = self.town.houses.iter().position(|house| house.id == id).expect("it stands");
        self.town.reach(&self.town.houses, &self.tuning).serves[k]
    }

    /// The hand's own world with this town in it.
    fn world(self) -> World {
        let mut world = World::new(3, self.tuning);
        world.town = self.town;
        world
    }
}

fn step(world: &mut World, pointer: (i32, i32), down: bool) {
    let input = Input { pointer: Some(pointer), mouse_left: down, ..Input::NONE };
    world.step(&input, &mut Vec::new());
}

/// Where a place on the ground is on the canvas.
fn pixel(world: &World, at: Vec2) -> (i32, i32) {
    let on = world.view.camera(&world.tuning).project(at.at_height(0.0), CANVAS).expect("before the camera");
    (on.x as i32, on.y as i32)
}

#[test]
fn a_new_mill_takes_no_grain_from_an_older_one() {
    let mut lane = Lane::new(1400.0);
    // Else each feeds as many as it can with no grain at all.
    lane.tuning.mill.own = 20;
    let old = lane.place(Building::Mill, vec2(-130.0, 300.0));
    let patch = lane.town.patch(vec2(110.0, 1000.0), Some(vec2(700.0, 1380.0)));
    assert_eq!(patch.unfit, None);
    lane.town.sow(&patch, &mut Vec::new());
    lane.wait(11.0);
    let had = lane.serves(old);
    assert!(had > 40, "{had}");
    // Nearer to the field than the first.
    let new = lane.place(Building::Mill, vec2(-130.0, 1100.0));
    lane.wait(11.0);
    assert_eq!((lane.serves(old), lane.serves(new)), (had, lane.tuning.mill.own));
}

/// Grain helps nobody that no mill is near, and the page says so.
#[test]
fn a_field_is_asked_for_only_where_grain_would_feed_somebody() {
    let mut lane = Lane::new(2100.0);
    lane.road(vec2(0.0, 2100.0), vec2(-1200.0, 2000.0));
    lane.tuning.mill.reach = 1200.0;
    lane.tuning.village_at = 1000;
    lane.place(Building::Mill, vec2(-130.0, 300.0));
    for y in [100.0, 800.0, 1500.0, 1900.0] {
        lane.place(Building::Well, vec2(130.0, y));
    }
    lane.wait(60.0);
    lane.tuning.village_at = 10;
    lane.wait(3.0);
    let far = lane.town.houses.iter().filter(|house| house.at.y > 1400.0 && house.kind.room() > 0 && !house.met.bread).count();
    assert!(far > 0 && lane.town.far_off > 0, "{far} and {}", lane.town.far_off);
    assert!(lane.told().contains("no mill in reach: build a windmill"), "{}", lane.told());
    // With one there too, both at the end of their grain, it is grain that is wanted.
    lane.tuning.mill.reach = 6000.0;
    lane.tuning.mill.own = 6;
    lane.wait(3.0);
    assert!(lane.town.hungry > 0 && lane.town.far_off == 0, "{} {}", lane.town.hungry, lane.town.far_off);
    // Once it is told that it is a village, and somebody works.
    lane.place(Building::Market, vec2(130.0, 450.0));
    lane.wait(3.0);
    lane.town.news = 0;
    assert!(lane.told().contains("lay out a field"), "{}", lane.told());
}

/// Whoever stops time to plan is told of what is built then.
#[test]
fn what_is_built_while_time_stands_is_counted() {
    let mut lane = Lane::new(700.0);
    lane.wait(20.0);
    let dry = lane.town.houses.iter().filter(|house| house.families > 0).count();
    assert!(dry > 0);
    let mut world = lane.world();
    world.stopped = true;
    let site = world.town.site(Building::Well, vec2(130.0, 100.0), &world.tuning);
    assert!(site.unfit.is_none() && world.town.gain(&site, &world.tuning).count > 0);
    world.town.place(&site, &mut Vec::new());
    let families = world.town.count().families;
    for _ in 0..400 {
        step(&mut world, (320, 200), false);
    }
    assert_eq!(world.town.count().families, families);
    assert!(world.town.houses.iter().filter(|house| house.families > 0).all(|house| house.met.water));
    let (told, _) = world.town.advice(&world.tuning).expect("something else is next");
    assert!(!told.contains("water"), "{told}");
    let again = world.town.site(Building::Well, vec2(130.0, 450.0), &world.tuning);
    assert_eq!((again.unfit, world.town.gain(&again, &world.tuning).count), (None, 0));
}

/// However much would go, the words for it are on the page.
#[test]
fn a_busy_road_can_be_pointed_at_to_remove_it() {
    let mut lane = Lane::new(700.0);
    lane.road(vec2(0.0, 700.0), vec2(0.0, 1400.0));
    lane.town.houses.clear();
    for (k, building) in Building::ALL.into_iter().chain(Building::ALL).enumerate() {
        let id = lane.town.ids.next_id();
        let at = vec2(if k % 2 == 0 { -300.0 } else { 300.0 }, 40.0 * k as f32);
        lane.town.houses.push(House { age: GROWING, ..House::new(id, building.kind(), at) });
    }
    let all = lane.town.houses.iter();
    let goes = ledger::will_go(all, 3).expect("all of it goes");
    assert!(goes.contains("2 wells") && goes.contains("other buildings and 3 fields will go"), "{goes}");
    let mut list = DrawList::new();
    for (words, at) in [(goes.as_str(), 5.0), (&goes.repeat(4), 320.0), (&goes.repeat(4), 639.0)] {
        menu::slip(vec2(at, 100.0), words, inkstead::view::WORDS, &mut list);
    }
}

#[test]
fn more_than_one_of_a_thing_is_told_as_one_would_say_it() {
    let two = |building: Building| {
        let house = House::new(1, building.kind(), Vec2::ZERO);
        ledger::will_go([house.clone(), house].iter(), 0).expect("they go")
    };
    assert_eq!(two(Building::Smithy), "2 smithies will go");
    assert_eq!(two(Building::Quarry), "2 quarries will go");
    assert_eq!(two(Building::Cross), "2 stone crosses will go");
    assert_eq!(ledger::one(Building::Inn), "an inn");
}

/// A field drawn toward its road goes from where it was begun to where the hand is, as
/// one drawn away from it does.
#[test]
fn a_field_follows_the_hand_toward_its_road() {
    let lane = Lane::new(1400.0);
    for to in [vec2(150.0, 1200.0), vec2(75.0, 1200.0), vec2(200.0, 500.0)] {
        let from = vec2(430.0, 850.0);
        let field = lane.town.patch(from, Some(to)).field;
        let slab = field.slab().grown(32.0);
        assert!(field.deep > 2 && slab.holds(from) && slab.holds(to), "to {to:?}: {field:?}");
    }
}

/// The click that lays a curved road over the paces of time does not press them.
#[test]
fn a_bend_laid_over_the_paces_does_not_stop_time() {
    let mut world = Lane::new(700.0).world();
    world.build.tool = Some(Tool::Road(RoadSize::Lane));
    world.build.curved = true;
    let (from, to) = (pixel(&world, vec2(0.0, 0.0)), pixel(&world, vec2(700.0, -1300.0)));
    step(&mut world, from, false);
    step(&mut world, from, true);
    step(&mut world, to, true);
    step(&mut world, to, false);
    assert!(world.build.draft.as_ref().is_some_and(|draft| draft.end.is_some()));
    let stop = menu::pace_card(0).center();
    let stop = (stop.x as i32, stop.y as i32);
    step(&mut world, stop, false);
    let roads = world.town.roads.len();
    step(&mut world, stop, true);
    assert!(world.town.roads.len() > roads && world.build.draft.is_none(), "it is laid by that click");
    assert_eq!(world.pace_now(), 1);
    step(&mut world, stop, false);
}

/// Between two leaves of the menu is the menu.
#[test]
fn no_road_is_begun_between_the_leaves() {
    let leaf = menu::ear(inkstead::build::Tab::ALL[0]);
    let pace = menu::pace_card(0);
    assert!(menu::covers(((leaf.x + leaf.w + 1.0) as i32, (leaf.y + 5.0) as i32)));
    assert!(menu::covers(((pace.x + pace.w + 0.5) as i32, (pace.y + 5.0) as i32)));
}

/// What the town is too small for is told so wherever the pointer is.
#[test]
fn what_is_not_earned_is_told_first() {
    let mut lane = Lane::new(700.0);
    lane.tuning.guildhall.first = 100;
    lane.tuning.watermill.first = 100;
    lane.tuning.quarry.first = 100;
    for building in [Building::Guildhall, Building::Watermill, Building::Quarry] {
        assert_eq!(lane.town.site(building, vec2(1500.0, -1500.0), &lane.tuning).unfit, Some(Unfit::NotEarned));
    }
}

/// The guildhall gives more than work: there is room for more about it. What is told of a
/// better street is of those who come.
#[test]
fn a_guildhall_makes_the_streets_about_it_better() {
    let mut lane = Lane::new(1400.0);
    for y in [100.0, 700.0] {
        lane.place(Building::Well, vec2(130.0, y));
    }
    lane.wait(60.0);
    // Without bread there is one family to a house, however good its street.
    let cross = lane.town.site(Building::Cross, vec2(-130.0, 500.0), &lane.tuning);
    let gain = lane.town.gain(&cross, &lane.tuning);
    assert!(cross.unfit.is_none() && gain.count == 0 && gain.room > 0, "{gain:?}");
    lane.place(Building::Mill, vec2(-130.0, 300.0));
    lane.place(Building::Market, vec2(130.0, 400.0));
    lane.wait(60.0);
    let hall = lane.town.site(Building::Guildhall, vec2(-130.0, 900.0), &lane.tuning);
    let gain = lane.town.gain(&hall, &lane.tuning);
    assert!(hall.unfit.is_none() && gain.count > 3, "{gain:?}");
    lane.town.place(&hall, &mut Vec::new());
    lane.wait(9.0);
    let homes = || lane.town.houses.iter().filter(|house| matches!(house.kind, Kind::Home(_)) && house.age == GROWING);
    assert!(homes().count() > 5 && homes().all(|house| house.room() == house.kind.room() + 1));
    assert!(homes().all(|house| house.held != Some(Need::Comfort)));
}

/// What is news is read for as long however fast time goes.
#[test]
fn news_is_told_as_long_at_every_pace() {
    let lasts = |pace: u8| {
        let mut world = Lane::new(700.0).world();
        (world.town.news, world.pace) = (720, pace);
        (0..2000).take_while(|_| {
            step(&mut world, (320, 200), false);
            world.town.news > 0
        }).count()
    };
    let slow = lasts(1);
    assert!([2, 3].into_iter().all(|pace| lasts(pace) + 60 > slow), "{slow} {} {}", lasts(2), lasts(3));
}

/// Nobody jumps or faces about at once, on the way there and home again on the other side
/// of the road, and nobody waits behind another for ever.
#[test]
fn who_walks_goes_smoothly_and_gets_there() {
    use std::collections::BTreeMap;
    let mut world = crate::people::town(2, 60.0);
    let (mut last, mut home): (BTreeMap<u32, (Vec2, f32)>, u32) = (BTreeMap::new(), 0);
    let mut since: BTreeMap<u32, u32> = BTreeMap::new();
    let lines: Vec<_> = world.town.roads.iter().map(|road| road.line()).collect();
    let mut right = [0; 2];
    for _ in 0..60 * 120 {
        world.step(&Input::NONE, &mut Vec::new());
        for walker in &world.people.out {
            *since.entry(walker.id).or_default() += 1;
            let (at, turn) = walker.at();
            if let Some((was, faced)) = last.insert(walker.id, (at, turn)) {
                let off = (turn - faced + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                assert!(at.distance(was) < 1.6 && off.abs() < 0.7, "{was:?} to {at:?}, by {off}: {walker:?}");
            }
            home += u32::from(walker.back);
            // Along a road one is on its right-hand side, there and back.
            let ahead = Vec2::from_angle(turn);
            let road = lines.iter().min_by(|a, b| a.off(at).total_cmp(&b.off(at))).expect("a road");
            let (on, along) = road.nearest(at);
            if walker.stays == 0 && walker.errand != Errand::Leave && road.at(along).1.dot(ahead).abs() > 0.99 && at.distance(on) > 4.0 {
                assert!((at - on).dot(ahead.perpendicular()) > 0.0, "{at:?}: {walker:?}");
                right[usize::from(walker.back)] += 1;
            }
            assert!(since[&walker.id] < 60 * 110, "{walker:?}");
        }
    }
    assert!(home > 100 && right.iter().all(|&count| count > 1000), "{home} {right:?}");
}

/// A town that is opened again has its people in the streets.
#[test]
fn a_town_that_is_opened_has_people_out() {
    let world = crate::people::town(2, 90.0);
    let kept = world.save().expect("it is kept");
    let again = World::load(1, world.tuning.clone(), &kept).expect("it opens");
    assert!(again.people.out.len() * 3 > world.people.out.len() * 2, "{} of {}", again.people.out.len(), world.people.out.len());
    assert_eq!(again.town, world.town);
}

/// Free ground is told of only where a house would come: not where the building itself is to
/// stand, not where something else is lacking too, and not by a mill that has no grain.
#[test]
fn free_ground_is_told_of_only_where_a_house_would_come() {
    let mut lane = Lane::new(1400.0);
    let wants = |lane: &mut Lane, need: Need, at: Vec2| {
        let there = lane.town.site(Building::Well, at, &lane.tuning).house;
        lane.town.houses.retain(|house| house.at.distance(there.at) > 300.0);
        (lane.town.barren, lane.town.wanting) = (Some(need), vec![Wanting { at: there.at, facing: there.facing, need }]);
    };
    let told = |lane: &Lane, building: Building, at: Vec2| {
        let site = lane.town.site(building, at, &lane.tuning);
        assert_eq!(site.unfit, None);
        let gain = lane.town.gain(&site, &lane.tuning);
        (gain.opens, gain.wants_too)
    };
    wants(&mut lane, Need::Water, vec2(130.0, 900.0));
    assert_eq!(told(&lane, Building::Well, vec2(130.0, 600.0)), (1, None));
    assert_eq!(told(&lane, Building::Well, vec2(130.0, 900.0)), (0, None));
    lane.town.rank = Rank::Village;
    assert_eq!(told(&lane, Building::Well, vec2(130.0, 600.0)), (0, Some(Need::Bread)));
    lane.place(Building::Well, vec2(130.0, 600.0));
    lane.wait(8.0);
    (lane.town.rank, lane.tuning.village_at) = (Rank::Village, 1);
    wants(&mut lane, Need::Bread, vec2(130.0, 1200.0));
    lane.place(Building::Well, vec2(130.0, 900.0));
    lane.town.houses.last_mut().expect("the well").age = GROWING;
    assert_eq!(told(&lane, Building::Mill, vec2(-130.0, 900.0)), (1, None));
    lane.tuning.mill.own = 0;
    assert_eq!(told(&lane, Building::Mill, vec2(-130.0, 900.0)), (0, None));
}

/// And of what is taken away then.
#[test]
fn what_is_removed_while_time_stands_is_missed_at_once() {
    let mut lane = Lane::new(700.0);
    let well = vec2(130.0, 100.0);
    lane.place(Building::Well, well);
    lane.wait(20.0);
    let mut world = lane.world();
    world.stopped = true;
    let has = |world: &World| world.town.houses.iter().filter(|house| house.met.water).count();
    for _ in 0..60 {
        step(&mut world, (320, 200), false);
    }
    assert!(has(&world) > 0);
    world.build.tool = Some(Tool::TakeUp);
    let at = pixel(&world, well);
    step(&mut world, at, false);
    step(&mut world, at, true);
    assert_eq!(world.town.placed(Building::Well), 0);
    assert_eq!(has(&world), 0);
}

/// A chapel is told of where a house would grow by it.
#[test]
fn a_chapel_is_asked_for_only_where_a_house_would_grow() {
    let mut lane = Lane::new(700.0);
    lane.place(Building::Well, vec2(130.0, 100.0));
    lane.place(Building::Mill, vec2(-130.0, 300.0));
    lane.place(Building::Market, vec2(130.0, 500.0));
    lane.wait(20.0);
    lane.tuning.guildhall.first = 1000;
    let homes = |lane: &mut Lane, kind: Kind| {
        for house in lane.town.houses.iter_mut().filter(|house| house.kind.room() > 0) {
            (house.kind, house.held) = (kind, None);
        }
        (lane.town.full, lane.town.barren, lane.town.news) = (true, None, 0);
    };
    let tall = lane.town.houses.iter().map(|house| house.kind);
    let tall = tall.clone().find(|kind| matches!(kind, Kind::Home(home) if home.most > 2)).expect("some can grow");
    homes(&mut lane, tall);
    assert!(lane.told().contains("place a chapel"), "{}", lane.told());
    homes(&mut lane, Kind::Tiled);
    assert_eq!(lane.told(), "No ground is free: draw another road");
}

/// Whoever comes up to another who goes the same way goes behind them.
#[test]
fn nobody_walks_through_who_is_before_them() {
    let world = crate::people::town(2, 60.0);
    let long = world.people.out.iter().max_by(|a, b| a.long.total_cmp(&b.long)).expect("somebody");
    // With nobody at home, nobody else sets out.
    let mut town = world.town.clone();
    town.houses.iter_mut().for_each(|house| house.families = 0);
    let mut closed = 0;
    for id in 1000..1020 {
        let of = |id: u32, gone: f32| {
            let mut walker = long.clone();
            (walker.id, walker.gone, walker.back, walker.stays) = (id, gone, false, 0);
            walker
        };
        let mut people = People::new(1);
        people.out = vec![of(id, 150.0), of(id + 100, 100.0)];
        for _ in 0..60 * 8 {
            people.step(&town, &world.tuning, &[]);
            let gone = [id, id + 100].map(|id| people.out.iter().find(|walker| walker.id == id).expect("on the way").gone);
            closed += u32::from(gone[0] - gone[1] < 30.0);
            assert!(gone[0] - gone[1] > 20.0, "{gone:?}");
        }
    }
    assert!(closed > 0, "nobody came up to another");
}

/// Free ground is asked for once: what one well gives it while time stands, a second is not
/// told to give.
#[test]
fn free_ground_is_counted_while_time_stands() {
    let mut lane = Lane::new(1400.0);
    lane.town.houses.clear();
    lane.wait(3.0);
    assert_eq!(lane.town.barren, Some(Need::Water));
    let mut world = lane.world();
    world.stopped = true;
    let opens = |world: &World, at: Vec2| {
        let site = world.town.site(Building::Well, at, &world.tuning);
        assert_eq!(site.unfit, None, "{at:?}");
        world.town.gain(&site, &world.tuning).opens
    };
    let (first, second) = (vec2(130.0, 700.0), vec2(-130.0, 500.0));
    assert!(opens(&world, first) > 0 && opens(&world, second) > 0);
    let mut events = Vec::new();
    let site = world.town.site(Building::Well, first, &world.tuning);
    world.town.place(&site, &mut events);
    for _ in 0..400 {
        step(&mut world, (320, 200), false);
    }
    assert_eq!((opens(&world, second), world.town.barren), (0, None));
}

/// Ground that has bread in reach and wants water alone is not told to want bread, though
/// other ground does, and the well that would open it says so.
#[test]
fn dry_ground_by_a_mill_with_bread_left_asks_for_a_well() {
    let mut lane = Lane::new(2100.0);
    lane.tuning.village_at = 1;
    lane.tuning.town_at = 1000;
    lane.tuning.well.reach = 600.0;
    lane.tuning.guildhall.first = 1000;
    lane.tuning.chapel.first = 1000;
    lane.tuning.mill.reach = 1200.0;
    lane.place(Building::Mill, vec2(-130.0, 300.0));
    lane.place(Building::Market, vec2(130.0, 400.0));
    lane.place(Building::Well, vec2(130.0, 100.0));
    lane.place(Building::Well, vec2(130.0, 2000.0));
    lane.wait(90.0);
    assert!(lane.town.full && !lane.town.wanting.is_empty());
    assert!(lane.told().contains("wants a well"), "{} {:?}", lane.told(), lane.town.wanting);
    let site = lane.town.site(Building::Well, vec2(130.0, 900.0), &lane.tuning);
    let gain = lane.town.gain(&site, &lane.tuning);
    assert!(site.unfit.is_none() && gain.opens > 0, "{gain:?}");
    let cross = lane.town.site(Building::Cross, vec2(130.0, 900.0), &lane.tuning);
    assert_eq!(lane.town.gain(&cross, &lane.tuning).opens, 0);
}

/// The grain of a new field goes to the mill that has no bread left, and not to an older one.
#[test]
fn a_field_beside_the_mill_that_asks_feeds_it() {
    let mut lane = Lane::new(1400.0);
    lane.tuning.mill.own = 20;
    let old = lane.place(Building::Mill, vec2(-130.0, 400.0));
    let new = lane.place(Building::Mill, vec2(-130.0, 1300.0));
    lane.wait(9.0);
    let own = lane.tuning.mill.own;
    assert_eq!((lane.serves(old), lane.serves(new)), (own, own));
    let patch = lane.town.patch(vec2(110.0, 1000.0), Some(vec2(350.0, 1200.0)));
    assert_eq!(patch.unfit, None);
    lane.town.sow(&patch, &mut Vec::new());
    lane.wait(1.0);
    assert!(lane.serves(old) == own && lane.serves(new) > own, "{} {}", lane.serves(old), lane.serves(new));
}

/// And so it does when the field is sown while that mill is still being drawn.
#[test]
fn a_field_waits_for_the_mill_that_is_being_built() {
    let mut lane = Lane::new(1400.0);
    lane.tuning.mill.own = 20;
    let old = lane.place(Building::Mill, vec2(-130.0, 400.0));
    lane.wait(9.0);
    let new = lane.place(Building::Mill, vec2(-130.0, 1300.0));
    lane.wait(1.0);
    let patch = lane.town.patch(vec2(110.0, 1000.0), Some(vec2(350.0, 1200.0)));
    lane.town.sow(&patch, &mut Vec::new());
    lane.wait(2.0);
    assert_eq!(lane.town.fields[0].to, None);
    lane.wait(6.0);
    assert!(lane.town.fields[0].to.is_some());
    let own = lane.tuning.mill.own;
    assert!(lane.serves(old) == own && lane.serves(new) > own, "{} {}", lane.serves(old), lane.serves(new));
}

/// A second well is told at once what it would give besides the first, which is still being
/// drawn.
#[test]
fn a_building_that_is_begun_counts_in_what_another_would_give() {
    let mut lane = Lane::new(700.0);
    lane.wait(20.0);
    let first = lane.town.site(Building::Well, vec2(130.0, 100.0), &lane.tuning);
    assert!(lane.town.gain(&first, &lane.tuning).count > 0);
    lane.town.place(&first, &mut Vec::new());
    let again = lane.town.site(Building::Well, vec2(130.0, 450.0), &lane.tuning);
    assert_eq!((again.unfit, lane.town.gain(&again, &lane.tuning).count), (None, 0));

    // Nor is it told to open the free ground that the first will, all of which is in its reach.
    let mut lane = Lane::new(700.0);
    lane.town.houses.clear();
    lane.wait(3.0);
    let (first, second) = (vec2(130.0, 300.0), vec2(-130.0, 500.0));
    let opens = |lane: &Lane| lane.town.gain(&lane.town.site(Building::Well, second, &lane.tuning), &lane.tuning).opens;
    assert!(opens(&lane) > 0);
    lane.place(Building::Well, first);
    assert_eq!(opens(&lane), 0);
}

/// Where water is used up nobody comes for a better street, and no number is told.
#[test]
fn a_comfort_tells_only_of_those_who_come() {
    let mut lane = Lane::new(1400.0);
    lane.tuning.well.serves = 12;
    lane.tuning.well.reach = 3000.0;
    lane.place(Building::Well, vec2(130.0, 700.0));
    lane.place(Building::Mill, vec2(-130.0, 300.0));
    lane.place(Building::Market, vec2(130.0, 400.0));
    lane.wait(240.0);
    let before = lane.town.count().families;
    let cross = lane.town.site(Building::Cross, vec2(130.0, 1000.0), &lane.tuning);
    let gain = lane.town.gain(&cross, &lane.tuning);
    assert!(cross.unfit.is_none() && gain.room > 0 && gain.count == 0, "{gain:?}");
    lane.town.place(&cross, &mut Vec::new());
    lane.wait(120.0);
    assert!(lane.town.count().families <= before);
}

/// Whoever moves away keeps to the right-hand side of the road as all others do.
#[test]
fn who_leaves_keeps_to_the_right() {
    let mut world = crate::people::town(2, 60.0);
    world.tuning.leaving = true;
    let wells: Vec<u32> = world.town.houses.iter().filter(|house| house.kind == Kind::Well).map(|house| house.id).collect();
    let mut events = Vec::new();
    for id in wells {
        world.town.take_down(id, &mut events);
    }
    let lines: Vec<_> = world.town.roads.iter().map(|road| road.line()).collect();
    let mut seen = 0;
    for _ in 0..60 * 40 {
        world.step(&Input::NONE, &mut events);
        for walker in world.people.out.iter().filter(|walker| walker.errand == Errand::Leave) {
            let (at, turn) = walker.at();
            let ahead = Vec2::from_angle(turn);
            let road = lines.iter().min_by(|a, b| a.off(at).total_cmp(&b.off(at))).expect("a road");
            let (on, along) = road.nearest(at);
            if road.at(along).1.dot(ahead).abs() > 0.99 && at.distance(on) > 4.0 {
                assert!((at - on).dot(ahead.perpendicular()) > 0.0, "{at:?}: {walker:?}");
                seen += 1;
            }
        }
    }
    assert!(seen > 1000, "{seen}");
}

/// The boats of two fisheries side by side share the water between them.
#[test]
fn two_boats_keep_apart() {
    let mut met = 0;
    for seed in 1..=8 {
        let mut tuning = Tuning { hills: false, ..Tuning::default() };
        free(&mut tuning, Building::Fishery);
        let mut world = World::new(seed, tuning);
        let width = world.tuning.lane.width;
        for to in [vec2(0.0, 1300.0), vec2(0.0, -1300.0), vec2(1300.0, 0.0), vec2(-1300.0, 0.0)] {
            let plan = plan(&world.town.roads, RoadSize::Lane, width, Vec2::ZERO, to);
            let plan = world.town.over(plan);
            if plan.refusal.is_none() {
                world.town.lay(&plan, &mut Vec::new());
            }
        }
        let mut first = None;
        for k in 0..60 * 60 {
            let at = vec2((k % 60) as f32 * 50.0 - 1500.0, (k / 60) as f32 * 50.0 - 1500.0);
            let site = world.town.site(Building::Fishery, at, &world.tuning);
            let near = |first: Vec2| (250.0..400.0).contains(&first.distance(site.house.at));
            if site.unfit.is_none() && first.is_none_or(near) {
                world.town.place(&site, &mut Vec::new());
                if first.replace(site.house.at).is_some() {
                    break;
                }
            }
        }
        for _ in 0..4000 {
            world.town.step(&world.tuning, &mut world.rng, &mut Vec::new());
            let creatures = inkstead::life::creatures(&world.town);
            let boats: Vec<Vec3> = creatures.iter().filter(|one| one.name == "rowboat").map(|one| one.at).collect();
            if let [a, b] = boats[..] {
                assert!(vec2(a.x - b.x, a.y - b.y).length() > 96.0, "seed {seed}: {a:?} {b:?}");
                met += 1;
            }
        }
    }
    assert!(met > 4000, "{met}");
}
