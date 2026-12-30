//! Faults that a night of play and review found, each as the player met it.

use engine::prelude::*;
use inkstead::build::Tool;
use inkstead::homes::Kind;
use inkstead::needs::{Building, Need};
use inkstead::roads::{RoadSize, plan};
use inkstead::site::Unfit;
use inkstead::town::{GROWING, House, Town};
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
    let old = lane.place(Building::Mill, vec2(-130.0, 300.0));
    let patch = lane.town.patch(vec2(110.0, 1000.0), Some(vec2(700.0, 1380.0)));
    assert_eq!(patch.unfit, None);
    lane.town.sow(&patch, &mut Vec::new());
    lane.wait(5.0);
    let had = lane.serves(old);
    assert!(had > 40, "{had}");
    // Nearer to the field than the first.
    let new = lane.place(Building::Mill, vec2(-130.0, 1100.0));
    lane.wait(5.0);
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
    for _ in 0..200 {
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
    let (from, to) = (pixel(&world, vec2(0.0, 0.0)), pixel(&world, vec2(500.0, -500.0)));
    step(&mut world, from, false);
    step(&mut world, from, true);
    step(&mut world, to, true);
    step(&mut world, to, false);
    assert!(world.build.draft.as_ref().is_some_and(|draft| draft.end.is_some()));
    let stop = menu::pace_card(0).center();
    let stop = (stop.x as i32, stop.y as i32);
    step(&mut world, stop, false);
    step(&mut world, stop, true);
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
    lane.wait(3.0);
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
            assert!(since[&walker.id] < 60 * 110, "{walker:?}");
        }
    }
    assert!(home > 100, "{home}");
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
