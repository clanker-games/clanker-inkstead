//! Families and what they need: how far along the roads it reaches, what comes of it when
//! it is there and when it is not, and a town that is played from its first house on.

use engine::prelude::*;
use inkstead::homes::Kind;
use inkstead::needs::{Building, Door, Met, Need, Rank, Walks, supply};
use inkstead::roads::{Road, RoadSize, lay, plan};
use inkstead::site::Unfit;
use inkstead::town::{GROWING, House, Town};
use inkstead::build::Tool;
use inkstead::{Event, Tuning};

use crate::roads::{check, flat};

struct Play {
    town: Town,
    rng: Rng,
    tuning: Tuning,
    events: Vec<Event>,
}

impl Play {
    fn new(seed: u64) -> Play {
        let (mut rng, tuning) = (Rng::new(seed), flat());
        Play {
            town: Town::hamlet(&mut rng, &tuning),
            rng,
            tuning,
            events: Vec::new(),
        }
    }

    fn wait(&mut self, seconds: f32) {
        for _ in 0..(seconds / DT) as u32 {
            self.town.step(&self.tuning, &mut self.rng, &mut self.events);
        }
    }

    fn road(&mut self, size: RoadSize, from: Vec2, to: Vec2) {
        let plan = plan(&self.town.roads, size, self.tuning.road(size).width, from, to);
        assert_eq!(plan.refusal, None, "{from:?} to {to:?}");
        self.town.lay(&plan, &mut self.events);
    }

    fn place(&mut self, building: Building, at: Vec2) -> u32 {
        let site = self.town.site(building, at, &self.tuning);
        assert_eq!(site.unfit, None, "{building:?} at {at:?}");
        self.town.place(&site, &mut self.events)
    }

    fn families(&self) -> u32 {
        self.town.count().families
    }
}

/// As many of a building as one likes.
pub fn free(tuning: &mut Tuning, building: Building) {
    let numbers = match building {
        Building::Well => &mut tuning.well,
        Building::Mill => &mut tuning.mill,
        Building::Market => &mut tuning.market,
        Building::Chapel => &mut tuning.chapel,
        Building::Guildhall => &mut tuning.guildhall,
        Building::Watermill => &mut tuning.watermill,
        Building::Fishery => &mut tuning.fishery,
        Building::Smithy => &mut tuning.smithy,
        Building::Quarry => &mut tuning.quarry,
        Building::Inn => &mut tuning.inn,
        Building::Square => &mut tuning.square,
        Building::Garden => &mut tuning.garden,
        Building::Orchard => &mut tuning.orchard,
        Building::Cross => &mut tuning.cross,
    };
    (numbers.first, numbers.every) = (0, 0);
}

fn network(size: RoadSize, lines: &[(Vec2, Vec2)]) -> Vec<Road> {
    let (mut roads, mut ids) = (Vec::new(), Ids::new());
    for &(from, to) in lines {
        let plan = plan(&roads, size, 100.0, from, to);
        assert_eq!(plan.refusal, None, "{from:?}");
        lay(&mut roads, &mut ids, &plan);
    }
    roads
}

/// Two places a stone's throw from one another are as far as the road between them.
#[test]
fn a_walk_goes_by_the_roads_and_by_how_wide_they_are() {
    let tuning = flat();
    let bow = [
        (vec2(-600.0, 0.0), vec2(600.0, 0.0)),
        (vec2(600.0, 0.0), vec2(600.0, 400.0)),
        (vec2(600.0, 400.0), vec2(-600.0, 400.0)),
    ];
    let far = |size: RoadSize| {
        let roads = network(size, &bow);
        let walks = Walks::new(&roads, &tuning);
        let from = Door { road: 0, along: 100.0 };
        let to = Door { road: 2, along: 1100.0 };
        walks.between(from, &walks.far(from, 1e9), to)
    };
    let long = 1100.0 + 400.0 + 1100.0;
    assert!((far(RoadSize::Lane) - long).abs() < 1.0, "{}", far(RoadSize::Lane));
    assert!((far(RoadSize::Path) - long * tuning.path.pace).abs() < 1.0);
    assert!((far(RoadSize::Street) - long * tuning.street.pace).abs() < 1.0);

    // Where no road goes, nobody does.
    let roads = network(RoadSize::Lane, &[bow[0], bow[2]]);
    let walks = Walks::new(&roads, &tuning);
    let from = Door { road: 0, along: 100.0 };
    let far = walks.far(from, 1e9);
    assert_eq!(walks.between(from, &far, Door { road: 1, along: 100.0 }), f32::INFINITY);
    assert_eq!(walks.between(from, &far, Door { road: 0, along: 350.0 }), 250.0);
}

/// What is drawn as reached is what is reached.
#[test]
fn the_roads_within_a_walk_end_where_it_does() {
    let tuning = flat();
    let roads = network(
        RoadSize::Lane,
        &[(vec2(-900.0, 0.0), vec2(900.0, 0.0)), (vec2(300.0, 0.0), vec2(300.0, 900.0))],
    );
    let walks = Walks::new(&roads, &tuning);
    let at = House { age: GROWING, ..House::new(1, Kind::Well, vec2(0.0, 116.0)) };
    let from = walks.door(&House { facing: std::f32::consts::PI, ..at }).expect("it is by the road");
    let long = |reach: f32| -> f32 {
        walks.within(from, reach).iter().flat_map(|walk| walk.windows(2)).map(|two| two[0].distance(two[1])).sum()
    };
    assert!((long(200.0) - 400.0).abs() < 1.0, "{}", long(200.0));
    // 500 either way, and 200 up the side road.
    assert!((long(500.0) - 1200.0).abs() < 1.0, "{}", long(500.0));
    assert!((long(1e6) - 2700.0).abs() < 1.0, "{}", long(1e6));
}

/// The rule that is off until the bad things are built.
#[test]
fn a_hamlet_with_no_well_empties_and_a_well_brings_it_back() {
    let mut play = Play::new(1);
    play.tuning.leaving = true;
    let first = play.families();
    assert!(first >= 6, "{first}");
    // Its families have some patience.
    play.wait(play.tuning.patience - 1.0);
    assert_eq!(play.families(), first);
    play.wait(60.0);
    assert_eq!(play.families(), 0);
    assert!(play.events.iter().any(|event| matches!(event, Event::FamilyLeft { .. })));
    play.wait(90.0);
    assert!(play.town.houses.is_empty(), "an empty house falls down");
    assert!(!play.events.iter().any(|event| matches!(event, Event::HouseBegun { .. })), "none comes without water");

    play.place(Building::Well, vec2(0.0, 90.0));
    play.wait(60.0);
    let homes = play.town.houses.len() - 1;
    assert!(homes >= 6 && play.families() >= 6, "{homes} houses, {} families", play.families());
}

#[test]
fn each_need_that_is_met_brings_more() {
    let mut play = Play::new(2);
    play.tuning.leaving = true;
    play.tuning.village_at = 1000;
    play.tuning.town_at = 1000;
    play.road(RoadSize::Lane, vec2(-540.0, 0.0), vec2(-540.0, 900.0));
    play.place(Building::Well, vec2(0.0, 90.0));
    play.wait(60.0);
    let most = |play: &Play| play.town.houses.iter().map(|house| house.families).max();
    assert_eq!(most(&play), Some(1));
    play.place(Building::Mill, vec2(-600.0, 800.0));
    play.wait(40.0);
    assert_eq!(most(&play), Some(2));
    play.place(Building::Market, vec2(300.0, 90.0));
    play.wait(100.0);
    assert!(most(&play) > Some(2));
    assert!(play.events.iter().any(|event| matches!(event, Event::HouseRaised { .. })));
    // A third floor is for those by a chapel.
    let third = |play: &Play| {
        play.town.houses.iter().any(|house| matches!(house.kind, Kind::Home(home) if home.floors > 2))
    };
    play.wait(100.0);
    assert!(!third(&play));

    // Without work they leave again, to two in a house, and without bread to one.
    let of = |play: &Play, building: Building| {
        play.town.houses.iter().find(|house| house.kind == building.kind()).expect("it stands").id
    };
    let market = of(&play, Building::Market);
    play.town.take_down(market, &mut Vec::new());
    play.wait(120.0);
    assert_eq!(most(&play), Some(2));
    let mill = of(&play, Building::Mill);
    play.town.take_down(mill, &mut Vec::new());
    play.wait(60.0);
    assert_eq!(most(&play), Some(1));
}

/// No building gives more than it has, a house has nothing from beyond its reach, and
/// what is told of a building before it is placed is what comes of it.
#[test]
fn what_is_shared_out_is_what_there_is() {
    let mut play = Play::new(3);
    play.road(RoadSize::Street, vec2(0.0, 0.0), vec2(0.0, 1300.0));
    play.road(RoadSize::Path, vec2(0.0, 900.0), vec2(1500.0, 900.0));
    play.place(Building::Well, vec2(-300.0, 90.0));
    play.place(Building::Mill, vec2(1300.0, 1000.0));
    play.tuning.well.serves = 9;
    for round in 0..12 {
        play.wait(10.0);
        let (town, tuning) = (&play.town, &play.tuning);
        let walks = Walks::new(&town.roads, tuning);
        let supply = supply(town, tuning);
        for (k, building) in town.houses.iter().enumerate() {
            let Some(what) = Building::of(building.kind) else { continue };
            let (need, numbers) = (what.gives(), tuning.building(what));
            let mine = |house: &usize| supply.by[*house][need as usize] == Some(k);
            let mine: Vec<usize> = (0..town.houses.len()).filter(mine).collect();
            let given: u32 = mine.iter().map(|&house| town.houses[house].families).sum();
            assert!(given + supply.left[k] <= numbers.serves, "round {round}: {given}");
            let door = walks.door(building).expect("a building is by a road");
            let far = walks.far(door, 1e9);
            for house in mine {
                let to = walks.door(&town.houses[house]).expect("so is a house");
                assert!(walks.between(door, &far, to) <= numbers.reach + 0.1);
            }
        }
    }
    assert!(play.families() <= 9, "a well of 9 families keeps no more");
    play.tuning.well.serves = 30;
    let site = play.town.site(Building::Well, vec2(300.0, 90.0), &play.tuning);
    let gain = play.town.gain(&site, &play.tuning);
    let dry = |play: &Play| -> u32 {
        play.town.houses.iter().filter(|house| !house.met.water).map(|house| house.families).sum()
    };
    assert_eq!(gain.houses.is_empty() && gain.count == 0, dry(&play) == 0 && gain.houses.is_empty());
}

#[test]
fn a_building_goes_by_a_road_and_takes_the_homes_in_its_way() {
    let mut play = Play::new(4);
    let unfit = |play: &Play, building, at| play.town.site(building, at, &play.tuning).unfit;
    assert_eq!(unfit(&play, Building::Well, vec2(0.0, 1500.0)), Some(Unfit::NoRoad));
    assert_eq!(unfit(&play, Building::Chapel, vec2(0.0, 90.0)), Some(Unfit::NotEarned));
    let before = play.town.houses.len();
    let site = play.town.site(Building::Mill, vec2(0.0, 90.0), &play.tuning);
    assert!(site.unfit.is_none() && !site.gone.is_empty());
    let gone = site.gone.len();
    play.place(Building::Mill, vec2(0.0, 90.0));
    assert_eq!(play.town.houses.len(), before - gone + 1);
    check(&play.town, "a mill among houses");
    assert_eq!(unfit(&play, Building::Well, vec2(20.0, 90.0)), Some(Unfit::Taken));
    // A road through it takes it, as it takes a home.
    play.road(RoadSize::Lane, vec2(0.0, 0.0), vec2(0.0, 900.0));
    assert_eq!(play.town.placed(Building::Mill), 0);
    check(&play.town, "a lane through a mill");
}

/// Wherever the pointer is, a building that is said to fit does.
#[test]
fn a_building_that_fits_is_on_nothing() {
    for seed in 1..=8 {
        let mut play = Play::new(seed);
        play.road(RoadSize::Street, vec2(-300.0, 0.0), vec2(200.0, 1300.0));
        play.road(RoadSize::Path, vec2(400.0, 0.0), vec2(1300.0, -1200.0));
        for building in Building::ALL {
            free(&mut play.tuning, building);
        }
        let mut placed = 0;
        for _ in 0..120 {
            let building = Building::ALL[play.rng.index(Building::ALL.len())];
            let at = vec2(play.rng.range_f32(-1500.0, 1500.0), play.rng.range_f32(-1500.0, 1500.0));
            let site = play.town.site(building, at, &play.tuning);
            if site.unfit.is_none() {
                play.town.place(&site, &mut play.events);
                placed += 1;
            }
            play.wait(0.3);
        }
        assert!(placed > 5, "seed {seed}: {placed}");
        check(&play.town, "buildings anywhere");
        let walks = Walks::new(&play.town.roads, &play.tuning);
        for house in &play.town.houses {
            assert!(walks.door(house).is_some(), "seed {seed}: no road by {house:?}");
        }
    }
}

/// A player who builds only what the page advises, where there is room: a town with a chapel
/// and a guildhall comes of it, and it stands.
#[test]
fn a_town_that_is_played_well_earns_its_great_buildings() {
    for seed in 1..=3 {
        let mut play = Play::new(seed);
        let lane = |y: f32| (vec2(-1100.0, y), vec2(1100.0, y));
        play.place(Building::Well, vec2(-150.0, 90.0));
        play.road(RoadSize::Street, vec2(0.0, 0.0), vec2(0.0, 1500.0));
        play.road(RoadSize::Street, vec2(0.0, 0.0), vec2(0.0, -1500.0));
        for y in [-1300.0, -650.0, 650.0, 1300.0] {
            play.road(RoadSize::Lane, lane(y).0, lane(y).1);
        }
        let (mut log, mut told) = (Vec::new(), Vec::new());
        for round in 0..70 {
            play.wait(10.0);
            let count = play.town.count();
            log.push(count.families);
            // What the page says, and nothing else.
            let Some((said, _)) = play.town.advice(&play.tuning) else { continue };
            let named = |building: &Building| {
                said.contains(&Tool::Place(*building).title().to_lowercase()) && play.town.may(*building, &play.tuning)
            };
            let Some(next) = Building::ALL.into_iter().find(named) else {
                told.push(said);
                continue;
            };
            // Of many places, the one that does the most and takes the least.
            let mut best = (i64::MIN, None);
            for _ in 0..60 {
                let at = vec2(play.rng.range_f32(-1300.0, 1300.0), play.rng.range_f32(-1700.0, 1700.0));
                let site = play.town.site(next, at, &play.tuning);
                if site.unfit.is_none() {
                    let gain = play.town.gain(&site, &play.tuning);
                    let gain = i64::from(gain.count) + 2 * gain.opens as i64 + i64::from(gain.wants_too.is_some());
                    let worth = gain * 2 - 4 * site.gone.len() as i64;
                    if worth > best.0 {
                        best = (worth, Some(site));
                    }
                }
            }
            if let Some(site) = best.1 {
                play.town.place(&site, &mut play.events);
            }
            if round == 20 {
                assert!(count.families > 40, "seed {seed}: {log:?}");
            }
        }
        let placed = Building::ALL.map(|building| play.town.placed(building));
        println!("seed {seed}: {placed:?} {log:?} {:?}", told.last());
        check(&play.town, "a town that was played");
        assert!(placed[3] >= 1 && placed[4] >= 1, "seed {seed}: {placed:?} {log:?}");
        let last = *log.last().expect("many rounds");
        assert!(last > 95 && last * 10 > log.iter().max().unwrap() * 8, "seed {seed}: {log:?}");
        assert!(play.town.houses.iter().any(|house| matches!(house.kind, Kind::Home(home) if home.floors == 3)));
    }
}

#[test]
fn a_house_keeps_as_many_as_its_needs_let_it() {
    let met = |water, bread, work| Met { water, bread, work, chapel: false, comfort: false };
    let keeps = |rank: Rank, water, bread, work| met(water, bread, work).keeps(4, rank.wants());
    for (rank, of) in [(Rank::Hamlet, [0, 1, 2, 4]), (Rank::Village, [0, 0, 2, 4]), (Rank::Town, [0, 0, 0, 4])] {
        let found = [
            keeps(rank, false, true, true),
            keeps(rank, true, false, true),
            keeps(rank, true, true, false),
            keeps(rank, true, true, true),
        ];
        assert_eq!(found, of, "{rank:?}");
    }
}

/// A street of houses with a well, a mill and a market in reach of all of it.
fn street(seed: u64) -> Play {
    let mut play = Play::new(seed);
    for building in Building::ALL {
        free(&mut play.tuning, building);
    }
    play.road(RoadSize::Street, vec2(0.0, 0.0), vec2(0.0, 1300.0));
    play.road(RoadSize::Lane, vec2(0.0, 1300.0), vec2(1200.0, 1300.0));
    play.place(Building::Well, vec2(300.0, 90.0));
    play.place(Building::Well, vec2(200.0, 700.0));
    play.place(Building::Mill, vec2(900.0, 1100.0));
    play.place(Building::Market, vec2(300.0, -90.0));
    play
}

/// With `leaving`, a village without bread empties, where a hamlet would have kept one in each house.
#[test]
fn a_village_that_loses_its_mill_empties_and_a_hamlet_does_not() {
    for (village_at, stays) in [(20, false), (1000, true)] {
        let mut play = street(5);
        play.tuning.leaving = true;
        (play.tuning.village_at, play.tuning.town_at) = (village_at, 1000);
        play.wait(150.0);
        let before = play.families();
        assert!(before > 24, "{before}");
        assert_eq!(play.town.rank == Rank::Village, !stays);
        let grew = |event: &Event| *event == Event::TownGrew { rank: Rank::Village };
        assert_eq!(play.events.iter().filter(|event| grew(event)).count(), usize::from(!stays));
        let mill = play.town.houses.iter().find(|house| house.kind == Kind::Windmill).expect("placed").id;
        play.town.take_down(mill, &mut play.events);
        play.wait(20.0);
        assert!(play.families() > 0, "they hold out for a while");
        let (words, urgent) = play.town.advice(&play.tuning).expect("no bread is news");
        assert_eq!(urgent, !stays, "{words}");
        play.wait(200.0);
        let homes = |play: &Play, garden: bool| -> usize {
            let homes = play.town.houses.iter().filter(|house| house.kind.room() > 0);
            homes.filter(|house| house.kind.has_garden() == garden).count()
        };
        assert_eq!(homes(&play, false) > 0, stays, "{} families of {before}", play.families());
        // It is a village still, and wants its bread back.
        assert_eq!(play.town.rank == Rank::Village, !stays);
        play.place(Building::Mill, vec2(900.0, 1100.0));
        play.wait(200.0);
        assert!(play.families() * 10 > before * 7, "{} of {before}", play.families());
    }
}

/// The nearest mill is full and another is not: some go to the other, and all fill up.
#[test]
fn a_full_mill_does_not_hold_back_those_another_can_feed() {
    let mut play = street(3);
    (play.tuning.mill.serves, play.tuning.mill.reach) = (14, 1900.0);
    play.wait(200.0);
    let one = play.town.count();
    let held = play.town.houses.iter().filter(|house| house.held == Some(Need::Bread)).count();
    assert!(one.met[Need::Bread as usize] >= 13 && held > 0, "{one:?}, {held} held");
    let site = play.town.site(Building::Mill, vec2(300.0, 1500.0), &play.tuning);
    let told = play.town.gain(&site, &play.tuning).count;
    assert!(site.unfit.is_none() && told > 5, "{told} by {:?}", site.unfit);
    play.town.place(&site, &mut play.events);
    play.wait(200.0);
    let two = play.town.count();
    assert!(two.met[Need::Bread as usize] >= 22, "{one:?}, then {two:?}");
    assert!(two.families > one.families + 5, "{one:?}, then {two:?}");
}

/// Nobody is driven out by those who come: with nothing taken away, a family that has
/// come stays, however little there is.
#[test]
fn who_comes_drives_nobody_out() {
    for seed in 0..6 {
        let mut play = street(seed);
        play.tuning.village_at = 12;
        play.tuning.town_at = 1000;
        play.tuning.well.serves = 9 + seed as u32 * 2;
        play.tuning.mill.serves = 11 + seed as u32;
        play.tuning.market.serves = 7;
        play.wait(240.0);
        play.events.clear();
        play.wait(400.0);
        let went = |event: &&Event| matches!(event, Event::FamilyLeft { .. } | Event::HouseGone { .. });
        assert_eq!(play.events.iter().filter(went).count(), 0, "seed {seed}: {:?}", play.town.count());
    }
}

/// Where the advice stops, the town has nothing left to say it by: a small town that has
/// stopped growing is always told what would have it grow.
#[test]
fn a_town_that_stands_still_is_told_why() {
    for seed in 0..4 {
        let mut play = Play::new(seed);
        play.place(Building::Well, vec2(-150.0, 90.0));
        play.wait(40.0);
        let more = [(Building::Mill, vec2(700.0, 0.0)), (Building::Market, vec2(200.0, 90.0))];
        for (building, at) in more {
            let said = play.town.advice(&play.tuning).expect("told what is next").0;
            assert!(said.contains(Tool::Place(building).title().to_lowercase().as_str()), "{said}");
            let near = (0..40).map(|k| at + vec2(-30.0 * k as f32, 0.0));
            let site = near.map(|at| play.town.site(building, at, &play.tuning)).find(|site| site.unfit.is_none());
            play.town.place(&site.expect("there is room"), &mut play.events);
            // It is not told that there is none while it is being built.
            for _ in 0..90 {
                play.wait(DT);
                let said = play.town.advice(&play.tuning).map_or(String::new(), |(words, _)| words);
                assert!(!said.contains("want more") && !said.contains("no water"), "seed {seed}: {said}");
            }
            play.wait(40.0);
        }
        play.wait(200.0);
        let said = play.town.advice(&play.tuning).expect("it stands still").0;
        assert!(said.contains("road") || said.contains("well") || said.contains("market"), "{said}");
    }
}
