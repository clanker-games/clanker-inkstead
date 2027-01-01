//! Roads and what comes beside them: where a road may be laid, how roads join, and
//! that a town drawn at random stays one, with every house by a road and none on one.

use engine::prelude::*;
use inkstead::ground::{apart, crossing, from_middle};
use inkstead::roads::{
    LEAST, Plan, ROOM, Refusal, Road, RoadSize, bent, lay, plan, plan_along, snap, take_up,
};
use inkstead::town::{GROWING, HOUSE_REACH, Town};
use inkstead::{Event, Tuning};

/// The tuning of a green with no river, for what is not about it.
pub fn flat() -> Tuning {
    let mut tuning = Tuning {
        river: false,
        hills: false,
        // Gold is `tests/gold.rs`.
        money: false,
        ..Tuning::default()
    };
    // Mills that need no field, but where one is what is tried.
    tuning.mill.own = tuning.mill.serves;
    tuning
}

const WIDE: f32 = 100.0;

fn road(from: Vec2, to: Vec2) -> (Vec<Road>, Ids) {
    let (mut roads, mut ids) = (Vec::new(), Ids::new());
    let plan = lane(&roads, from, to);
    assert_eq!(plan.refusal, None);
    lay(&mut roads, &mut ids, &plan);
    (roads, ids)
}

fn lane(roads: &[Road], from: Vec2, to: Vec2) -> Plan {
    plan(roads, RoadSize::Lane, WIDE, from, to)
}

#[test]
fn a_road_that_crosses_another_cuts_both() {
    let (mut roads, mut ids) = road(vec2(-500.0, 0.0), vec2(500.0, 0.0));
    let across = lane(&roads, vec2(50.0, -400.0), vec2(100.0, 400.0));
    assert_eq!(across.refusal, None);
    let laid = lay(&mut roads, &mut ids, &across);
    assert_eq!((roads.len(), laid.len()), (4, 2));
    // All four hold the crossing to the bit.
    let at = roads[0].to;
    assert!(at.y.abs() < 0.01 && (at.x - 75.0).abs() < 0.01, "{at:?}");
    assert!(roads.iter().all(|road| road.from == at || road.to == at), "{roads:?}");
}

/// They were taken to cross, by rounding, 300 units from each other.
#[test]
fn two_pieces_of_one_straight_road_do_not_cross() {
    let (a, b) = (vec2(425.3877, -1651.7095), vec2(115.47266, -1131.8187));
    let (c, d) = (vec2(-40.475464, -870.21155), vec2(-420.60858, -232.52802));
    assert_eq!(crossing(a, b, c, d), None);
    assert!((apart(a, b, c, d) - 304.4).abs() < 1.0, "{}", apart(a, b, c, d));
}

#[test]
fn a_road_that_ends_by_another_ends_on_it() {
    let (mut roads, mut ids) = road(vec2(-500.0, 0.0), vec2(500.0, 0.0));
    let side = lane(&roads, vec2(40.0, 70.0), vec2(0.0, 500.0));
    assert_eq!((side.curve.from, side.refusal), (vec2(40.0, 0.0), None));
    assert_eq!(lay(&mut roads, &mut ids, &side).len(), 1);
    assert_eq!(roads.len(), 3);

    // Near an end it is the end, and well clear of the road it is where it is put.
    assert_eq!(snap(&roads, vec2(530.0, 40.0), WIDE), vec2(500.0, 0.0));
    assert_eq!(snap(&roads, vec2(470.0, 85.0), WIDE), vec2(500.0, 0.0));
    let clear = vec2(-300.0, WIDE + ROOM + 1.0);
    assert_eq!(snap(&roads, clear, WIDE), clear);
}

#[test]
fn a_road_goes_on_from_an_end_with_no_cut() {
    let (mut roads, mut ids) = road(vec2(-500.0, 0.0), vec2(0.0, 0.0));
    let on = lane(&roads, vec2(10.0, 10.0), vec2(400.0, 200.0));
    assert_eq!((on.curve.from, on.refusal, on.cuts.len()), (vec2(0.0, 0.0), None, 0));
    lay(&mut roads, &mut ids, &on);
    assert_eq!(roads.len(), 2);
}

#[test]
fn a_road_that_cannot_be_laid_says_why() {
    let (roads, _) = road(vec2(-500.0, 0.0), vec2(500.0, 0.0));
    let why = |from, to| lane(&roads, from, to).refusal;
    assert_eq!(why(vec2(0.0, 300.0), vec2(30.0, 300.0)), Some(Refusal::Short));
    // It would be under the road it comes from.
    assert_eq!(why(vec2(0.0, -20.0), vec2(0.0, 95.0)), Some(Refusal::Short));
    assert_eq!(why(vec2(0.0, 300.0), vec2(0.0, 2600.0)), Some(Refusal::OffTheGreen));
    assert_eq!(why(vec2(0.0, 0.0), vec2(500.0, 120.0)), Some(Refusal::Sharp));
    assert_eq!(why(vec2(500.0, 0.0), vec2(-400.0, 150.0)), Some(Refusal::Sharp));
    // Over the same ground, whole or in part.
    assert_eq!(why(vec2(-500.0, 0.0), vec2(500.0, 0.0)), Some(Refusal::Sharp));
    assert_eq!(why(vec2(-200.0, 0.0), vec2(200.0, 0.0)), Some(Refusal::Sharp));
    assert_eq!(why(vec2(-300.0, 0.0), vec2(800.0, 0.0)), Some(Refusal::Sharp));
    // It crosses 20 from the end of the other.
    assert_eq!(why(vec2(480.0, -300.0), vec2(480.0, 300.0)), Some(Refusal::Crossing));
    // And 70, of which its own width hides all but 20: what is left is to show.
    assert_eq!(why(vec2(430.0, -300.0), vec2(430.0, 300.0)), Some(Refusal::Crossing));
    assert_eq!(why(vec2(390.0, -300.0), vec2(390.0, 300.0)), None);
    // Past the end of the other, by less than there has to be between two.
    assert_eq!(why(vec2(580.0, -300.0), vec2(580.0, 300.0)), Some(Refusal::Close));
    assert_eq!(why(vec2(-400.0, 300.0), vec2(400.0, 300.0)), None);
}

/// Every pair of roads meets at an end of both or is well apart, no house is on a road
/// or in another house, and each has a road before its door.
pub fn check(town: &Town, why: &str) {
    town.check().unwrap_or_else(|error| panic!("{why}: {error}"));
    for (k, a) in town.roads.iter().enumerate() {
        for b in &town.roads[k + 1..] {
            assert_ne!(a.id, b.id, "{why}");
            let meet = [a.from, a.to].iter().any(|&end| end == b.from || end == b.to);
            let far = a.line().apart(&b.line());
            // Two that part from a third a little way from each other can be nearer than
            // two that have nothing to do with one another, which `plan` keeps apart: as
            // near as the least piece, seen at the sharpest corner.
            assert!(meet || far > LEAST * 0.49, "{why}: {far} between {a:?} and {b:?}");
        }
        assert!(a.line().length() >= LEAST - 1.0, "{why}: {a:?}");
    }
    for (k, house) in town.houses.iter().enumerate() {
        let slab = house.slab();
        // Its steps are not the same ones once a bend is cut, which turns its end a little.
        for road in &town.roads {
            let on = road.footing(&town.roads, 0.0).iter().any(|ground| slab.grown(-12.0).overlaps(ground));
            assert!(!on, "{why}: {house:?} is on {road:?}");
        }
        for other in &town.houses[k + 1..] {
            let far = slab.grown(-12.0).overlaps(&other.slab().grown(-12.0));
            assert!(!far, "{why}: {house:?} is in {other:?}");
        }
        assert!(town.by_a_road(house), "{why}: {house:?} is by no road");
        assert!(slab.corners().iter().all(|&at| from_middle(at) < HOUSE_REACH + 20.0));
    }
}

/// The first seeds of the many it was tried with, on every thread there is.
#[test]
fn a_town_drawn_at_random_stays_a_town() {
    const SEEDS: u64 = 12;
    const THREADS: u64 = 6;
    let of = |thread: u64| (1..=SEEDS).filter(move |seed| seed % THREADS == thread);
    let made: Vec<(u32, u32, usize)> = std::thread::scope(|scope| {
        let begun: Vec<_> = (0..THREADS).map(|k| scope.spawn(move || random_towns(of(k)))).collect();
        begun.into_iter().map(|one| one.join().expect("it stays a town")).collect()
    });
    let laid: u32 = made.iter().map(|one| one.0).sum();
    let bowed: u32 = made.iter().map(|one| one.1).sum();
    let most = made.iter().map(|one| one.2).max().unwrap_or(0);
    assert!(laid > 150 && bowed > 50, "only {laid} roads were laid, {bowed} of them bent");
    assert!(most > 50, "the largest town has {most} houses");
}

/// How many roads were laid, how many of them bent, and the most houses in one town.
fn random_towns(seeds: impl Iterator<Item = u64>) -> (u32, u32, usize) {
    let tuning = Tuning {
        house_every: 0.0,
        needs: false,
        river: false,
        hills: false,
        ..Tuning::default()
    };
    let (mut laid, mut bowed, mut most) = (0, 0, 0);
    for seed in seeds {
        let mut rng = Rng::new(seed);
        let mut town = Town::hamlet(&mut rng, &tuning);
        let mut events: Vec<Event> = Vec::new();
        check(&town, "the hamlet");
        for turn in 0..120 {
            let mut place = || vec2(rng.range_f32(-1900.0, 1900.0), rng.range_f32(-1900.0, 1900.0));
            let from = place();
            let mut to = from + (place() - from) * 0.4;
            let mut from = from;
            // As a player draws: from by an old road, and often to by another.
            if turn % 2 == 0 {
                let by = |rng: &mut Rng, roads: &[Road]| {
                    let road = &roads[rng.index(roads.len())];
                    let along = rng.range_f32(0.0, 1.0);
                    let aside = vec2(rng.range_f32(-60.0, 60.0), rng.range_f32(-60.0, 60.0));
                    road.from + (road.to - road.from) * along + aside
                };
                from = by(&mut rng, &town.roads);
                let on = by(&mut rng, &town.roads);
                to = if turn % 4 == 0 { on } else { from + (to - from).normalized() * 500.0 };
            }
            let size = RoadSize::ALL[rng.index(3)];
            let why = format!("seed {seed}, turn {turn}");
            if rng.chance(0.12) && town.roads.len() > 1 {
                let id = town.roads[rng.index(town.roads.len())].id;
                town.take_up(id, &mut events);
            } else {
                let width = tuning.road(size).width;
                let mut plan = plan(&town.roads, size, width, from, to);
                if turn % 3 != 0 && plan.curve.from != plan.curve.to {
                    let long = plan.curve.from.distance(plan.curve.to);
                    let pull = vec2(rng.range_f32(-0.6, 0.6), rng.range_f32(-0.6, 0.6)) * long;
                    let curve = bent(&town.roads, plan.curve.from, plan.curve.to, pull);
                    plan = plan_along(&town.roads, size, width, curve);
                }
                if plan.refusal.is_none() {
                    bowed += u32::from(!plan.curve.is_straight());
                    let gone = town.in_the_way(&plan).count();
                    let before = town.houses.len();
                    town.lay(&plan, &mut events);
                    assert_eq!(town.houses.len(), before - gone, "{why}");
                    laid += 1;
                }
            }
            for _ in 0..6 {
                town.step(&tuning, &mut rng, &mut events);
            }
            if turn % 10 == 9 {
                check(&town, &why);
            }
        }
        most = most.max(town.houses.len());
    }
    (laid, bowed, most)
}

#[test]
fn houses_come_beside_a_road_until_it_is_full() {
    let tuning = Tuning {
        house_every: 0.8,
        needs: false,
        river: false,
        hills: false,
        ..Tuning::default()
    };
    let mut rng = Rng::new(3);
    let mut town = Town::hamlet(&mut rng, &tuning);
    let mut events = Vec::new();
    let mut steps = |town: &mut Town, count: usize| {
        for _ in 0..count {
            town.step(&tuning, &mut rng, &mut events);
        }
    };
    // The one empty plot, and no more.
    let began = town.houses.len();
    steps(&mut town, 200);
    assert!(town.full);
    let hamlet = town.houses.len();
    assert!(hamlet == began + 1 || hamlet == began + 2, "{began} and {hamlet}");

    let road = plan(&town.roads, RoadSize::Street, tuning.street.width, vec2(-500.0, 900.0), vec2(500.0, 900.0));
    town.lay(&road, &mut Vec::new());
    assert!(!town.full);
    // The first is begun at once.
    steps(&mut town, 10);
    assert_eq!(town.houses.len(), hamlet + 1);
    assert!(town.houses[hamlet].age < GROWING);
    steps(&mut town, 1500);
    assert!(town.full && town.houses.iter().all(|house| house.age == GROWING));
    // 1,000 units are three of the widest houses and most of a fourth, on each side,
    // or five of the narrowest.
    let new = town.houses.len() - hamlet;
    assert!((8..=10).contains(&new), "{new} houses");
    check(&town, "a street");

    let id = town.roads.last().expect("the street").id;
    town.take_up(id, &mut Vec::new());
    assert_eq!((town.roads.len(), town.houses.len()), (1, hamlet));
}

/// A road's cuts go with the roads that made them.
#[test]
fn a_road_removed_leaves_no_joint() {
    let (mut roads, mut ids) = road(vec2(-600.0, 0.0), vec2(600.0, 0.0));
    let whole = (roads[0].from, roads[0].to);
    for x in [-250.0, 0.0, 250.0] {
        let across = lane(&roads, vec2(x, -400.0), vec2(x + 30.0, 400.0));
        assert_eq!(across.refusal, None);
        lay(&mut roads, &mut ids, &across);
    }
    assert_eq!(roads.len(), 10);
    while let Some(id) = roads.iter().find(|road| road.from.y.abs() + road.to.y.abs() > 1.0).map(|road| road.id) {
        take_up(&mut roads, id);
    }
    assert_eq!(roads.len(), 1, "{roads:?}");
    let ends = (roads[0].from, roads[0].to);
    assert!(ends == whole || ends == (whole.1, whole.0), "{ends:?}");
    // A bend the player drew stays one.
    let (mut roads, mut ids) = road(vec2(-500.0, 0.0), vec2(0.0, 0.0));
    for to in [vec2(500.0, 100.0), vec2(0.0, 500.0)] {
        let on = lane(&roads, vec2(0.0, 0.0), to);
        assert_eq!(on.refusal, None);
        lay(&mut roads, &mut ids, &on);
    }
    take_up(&mut roads, 2);
    assert_eq!(roads.len(), 2);
}

#[test]
fn a_place_snapped_stays_where_it_is() {
    let (mut roads, mut ids) = road(vec2(-600.0, 0.0), vec2(600.0, 0.0));
    let side = lane(&roads, vec2(0.0, 0.0), vec2(0.0, 500.0));
    lay(&mut roads, &mut ids, &side);
    for x in -80..80 {
        for y in -30..60 {
            let place = vec2(x as f32 * 9.0, y as f32 * 9.0);
            for width in [56.0, WIDE, 172.0] {
                let on = snap(&roads, place, width);
                assert!(snap(&roads, on, width).distance(on) < 0.01, "{place:?}, {on:?}");
            }
        }
    }
}

/// Side roads a little way from each other, a wider road on from a short piece, and a
/// gap that is closed: each was refused.
#[test]
fn roads_go_where_a_player_would_have_them() {
    let (mut roads, mut ids) = road(vec2(-600.0, 0.0), vec2(600.0, 0.0));
    let side = lane(&roads, vec2(0.0, 0.0), vec2(0.0, 500.0));
    lay(&mut roads, &mut ids, &side);
    for x in [80.0, 100.0, 110.0, 150.0, 300.0] {
        assert_eq!(lane(&roads, vec2(x, 0.0), vec2(x, -500.0)).refusal, None, "{x}");
    }
    // On the same side it would be against the first.
    let beside = lane(&roads, vec2(100.0, 0.0), vec2(200.0, 400.0));
    assert_eq!(beside.refusal, Some(Refusal::Close));

    let (mut roads, mut ids) = road(vec2(-600.0, 0.0), vec2(0.0, 0.0));
    let on = lane(&roads, vec2(0.0, 0.0), vec2(130.0, 0.0));
    lay(&mut roads, &mut ids, &on);
    let wider = plan(&roads, RoadSize::Street, 172.0, vec2(130.0, 0.0), vec2(600.0, 0.0));
    assert_eq!(wider.refusal, None);

    for short in [115.0, 130.0, 150.0] {
        let (mut roads, mut ids) = road(vec2(0.0, -500.0), vec2(0.0, 500.0));
        let near = lane(&roads, vec2(-700.0, 0.0), vec2(-short, 0.0));
        assert_eq!((near.curve.to, near.refusal), (vec2(-short, 0.0), None));
        lay(&mut roads, &mut ids, &near);
        assert_eq!(lane(&roads, near.curve.to, vec2(0.0, 0.0)).refusal, None, "{short}");
    }
}

/// The round end of a road is ground it covers.
#[test]
fn a_house_at_the_end_of_a_road_goes() {
    let tuning = flat();
    let mut town = Town::hamlet(&mut Rng::new(1), &tuning);
    let house = town.houses[3].clone();
    let foot = house.slab().half.length();
    let out = (house.at - town.roads[0].from).normalized();
    let to = house.at + house.front() * -(house.slab().half.y + 30.0);
    let from = to + house.front() * -600.0;
    let street = plan(&town.roads, RoadSize::Street, tuning.street.width, from, to);
    assert_eq!(street.refusal, None, "{foot} {out:?}");
    assert!(!street.curve.line().slabs(street.width, [0.0; 2])[0].overlaps(&house.slab()));
    assert!(town.in_the_way(&street).any(|other| other.id == house.id));
    town.lay(&street, &mut Vec::new());
    check(&town, "a street behind a house");
}

#[test]
fn the_gap_is_kept_between_two_houses_of_a_row() {
    for gap in [0.0, 70.0, 300.0, -300.0] {
        let mut tuning = Tuning {
            house_every: 0.0,
            needs: false,
            river: false,
            hills: false,
        ..Tuning::default()
        };
        tuning.path.gap = gap;
        let mut rng = Rng::new(1);
        let mut town = Town::hamlet(&mut rng, &tuning);
        let road = plan(&town.roads, RoadSize::Path, 56.0, vec2(-900.0, 1000.0), vec2(900.0, 1000.0));
        town.lay(&road, &mut Vec::new());
        for _ in 0..600 {
            town.step(&tuning, &mut rng, &mut Vec::new());
        }
        for above in [true, false] {
            let of_row = town.houses.iter().filter(|house| house.at.y > 600.0 && (house.at.y < 1000.0) == above);
            let mut row: Vec<(f32, f32)> = of_row.map(|house| (house.at.x, house.slab().half.x)).collect();
            row.sort_by(|a, b| a.0.total_cmp(&b.0));
            assert!(row.len() > 2, "{gap}: {row:?}");
            for pair in row.windows(2) {
                let between = pair[1].0 - pair[0].0 - pair[0].1 - pair[1].1;
                assert!(between > gap.max(0.0) - 26.0, "{gap}: {between}");
            }
        }
    }
}

/// A row is as full on the side of a road that no other road meets.
#[test]
fn side_roads_do_not_empty_the_other_side() {
    let tuning = Tuning {
        house_every: 0.0,
        needs: false,
        river: false,
        hills: false,
        ..Tuning::default()
    };
    let mut rng = Rng::new(1);
    let mut town = Town::hamlet(&mut rng, &tuning);
    let lay = |town: &mut Town, size, from, to| {
        let plan = plan(&town.roads, size, tuning.road(size).width, from, to);
        assert_eq!(plan.refusal, None, "{from:?}");
        town.lay(&plan, &mut Vec::new());
    };
    lay(&mut town, RoadSize::Street, vec2(-1200.0, 1200.0), vec2(1200.0, 1200.0));
    for k in 0..9 {
        let x = -960.0 + 240.0 * k as f32;
        lay(&mut town, RoadSize::Path, vec2(x, 1200.0), vec2(x, 1500.0));
    }
    for _ in 0..900 {
        town.step(&tuning, &mut rng, &mut Vec::new());
    }
    let open = town.houses.iter().filter(|house| (800.0..1200.0).contains(&house.at.y)).count();
    assert!(open >= 7, "{open} houses");
    check(&town, "side roads");
}

fn filled(seed: u64, roads: &[(RoadSize, Vec2, Vec2)]) -> Town {
    let tuning = Tuning {
        house_every: 0.0,
        needs: false,
        river: false,
        hills: false,
        ..Tuning::default()
    };
    let mut rng = Rng::new(seed);
    let mut town = Town::hamlet(&mut rng, &tuning);
    for &(size, from, to) in roads {
        let plan = plan(&town.roads, size, tuning.road(size).width, from, to);
        assert_eq!(plan.refusal, None, "{from:?}");
        town.lay(&plan, &mut Vec::new());
    }
    for _ in 0..900 {
        town.step(&tuning, &mut rng, &mut Vec::new());
    }
    assert!(town.full);
    check(&town, "a full town");
    town
}

/// How much of a row along y, with its houses' middles from `low` to `high`, is built.
fn built(town: &Town, low: f32, high: f32) -> f32 {
    let row = town.houses.iter().filter(|house| (low..high).contains(&house.at.y) && house.front().y.abs() > 0.9);
    row.map(|house| house.slab().half.x * 2.0).sum()
}

/// The wings of one took the plots of the other.
#[test]
fn two_streets_back_to_back_are_both_full() {
    for seed in 1..=6 {
        let street = |y: f32| (RoadSize::Street, vec2(-1200.0, y), vec2(1200.0, y));
        let town = filled(seed, &[street(900.0), street(1600.0)]);
        let rows = [built(&town, 1000.0, 1250.0), built(&town, 1250.0, 1500.0)];
        assert!(rows.iter().all(|&row| row > 1950.0), "seed {seed}: {rows:?}");
    }
}

#[test]
fn the_blocks_between_side_roads_are_full() {
    for seed in 1..=6 {
        let mut roads = vec![(RoadSize::Street, vec2(-1200.0, 1200.0), vec2(1200.0, 1200.0))];
        roads.extend([-600.0, 0.0, 600.0].map(|x| (RoadSize::Lane, vec2(x, 700.0), vec2(x, 1700.0))));
        let town = filled(seed, &roads);
        let row = built(&town, 1200.0, 1500.0);
        assert!(row > 1500.0, "seed {seed}: {row}");
    }
}

/// Its round is drawn beyond a narrower road.
#[test]
fn a_street_that_ends_on_a_path_covers_the_ground_of_its_round() {
    let tuning = flat();
    let (mut roads, mut ids) = (Vec::new(), Ids::new());
    let path = plan(&roads, RoadSize::Path, 56.0, vec2(-500.0, 0.0), vec2(500.0, 0.0));
    lay(&mut roads, &mut ids, &path);
    let street = plan(&roads, RoadSize::Street, tuning.street.width, vec2(0.0, 600.0), vec2(0.0, 0.0));
    assert_eq!((street.refusal, street.open), (None, [true, false]));
    let beyond = vec2(0.0, -80.0);
    assert!(street.footing().iter().any(|slab| slab.holds(beyond)));
    lay(&mut roads, &mut ids, &street);
    assert!(roads.iter().any(|road| road.footing(&roads, 0.0).iter().any(|slab| slab.holds(beyond))));
}

#[test]
fn a_hamlet_has_no_tree_in_a_house() {
    for seed in 1..=100 {
        let town = Town::hamlet(&mut Rng::new(seed), &flat());
        for tree in &town.trees {
            let house = town.houses.iter().find(|house| house.slab().grown(34.0).holds(tree.at));
            assert!(house.is_none(), "seed {seed}: {tree:?} is in {house:?}");
        }
    }
}

/// What was left of it past a road that ended on it was wholly under that road.
#[test]
fn the_open_end_of_a_road_shows_past_one_that_ends_on_it() {
    let (roads, _) = road(vec2(-600.0, 0.0), vec2(0.0, 0.0));
    for width in [56.0, WIDE, 172.0] {
        for far in 0..300 {
            let on = snap(&roads, vec2(-(far as f32), 0.0), width);
            assert!(on.x == 0.0 || on.x <= -(LEAST + width / 2.0), "{width}: {on:?}");
        }
    }
}
