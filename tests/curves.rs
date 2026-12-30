//! Roads with a bend: how they are cut and put together again, what they may not do, the
//! houses along them, and how a player draws one.

use engine::prelude::*;
use inkstead::curve::Curve;
use inkstead::roads::{Plan, Refusal, Road, RoadSize, bent, lay, plan_along, take_up, ways};
use inkstead::town::Town;
use inkstead::{Event, Tuning};

use crate::roads::check;

use crate::roads::flat;

const WIDE: f32 = 100.0;

fn bow(from: Vec2, bend: Vec2, to: Vec2) -> Curve {
    Curve { from, bend, to }
}

fn lane(roads: &[Road], curve: Curve) -> Plan {
    plan_along(roads, RoadSize::Lane, WIDE, curve)
}

fn put(roads: &mut Vec<Road>, ids: &mut Ids, curve: Curve) {
    let plan = lane(roads, curve);
    assert_eq!(plan.refusal, None, "{curve:?}");
    lay(roads, ids, &plan);
}

/// How far the farthest place of one line is from the other.
fn off(a: &Curve, b: &Curve) -> f32 {
    let on = b.line();
    a.line().0.iter().fold(0.0, |most: f32, &place| most.max(on.off(place)))
}

#[test]
fn a_curve_cut_is_the_same_curve_and_is_put_together_again() {
    let whole = bow(vec2(-600.0, 0.0), vec2(0.0, 700.0), vec2(600.0, 100.0));
    let line = whole.line();
    for part in 1..20 {
        let far = line.length() * part as f32 / 20.0;
        let at = line.at(far).0;
        let [first, rest] = whole.split(far, at);
        assert_eq!((first.from, first.to, rest.from, rest.to), (whole.from, at, at, whole.to));
        assert!(off(&first, &whole) < 0.6 && off(&rest, &whole) < 0.6, "{part}");
        let one = first.joined(&rest).expect("they are the parts of one");
        assert!(off(&one, &whole) < 1.0 && off(&whole, &one) < 1.0, "{part}: {one:?}");
    }
    // Two that are not: another bend, and a corner.
    let [first, _] = whole.split(400.0, line.at(400.0).0);
    let way = first.reversed().way() * -1.0;
    assert_eq!(first.joined(&Curve::straight(first.to, first.to + way * 500.0)), None);
    let straight = Curve::straight(vec2(0.0, 0.0), vec2(300.0, 0.0));
    assert_eq!(straight.joined(&Curve::straight(vec2(300.0, 0.0), vec2(500.0, 200.0))), None);
}

/// A bow over a straight road meets it twice, and each is cut twice.
#[test]
fn a_curve_can_cross_a_road_twice() {
    let (mut roads, mut ids) = (Vec::new(), Ids::new());
    let street = Curve::straight(vec2(-1000.0, 0.0), vec2(1000.0, 0.0));
    put(&mut roads, &mut ids, street);
    let over = bow(vec2(-600.0, -300.0), vec2(0.0, 1100.0), vec2(600.0, -300.0));
    let plan = lane(&roads, over);
    assert_eq!((plan.refusal, plan.cuts.len()), (None, 2));
    lay(&mut roads, &mut ids, &plan);
    assert_eq!(roads.len(), 6);
    let ends: Vec<Vec2> = roads.iter().flat_map(|road| [road.from, road.to]).collect();
    // Four ends of their own, and two crossings of four.
    let of = |place: Vec2| ends.iter().filter(|&&end| end == place).count();
    assert_eq!(ends.iter().filter(|&&end| of(end) == 1).count(), 4);
    assert_eq!(ends.iter().filter(|&&end| of(end) == 4).count(), 8);
    // They are drawn as the two they are.
    let mut drawn: Vec<f32> = ways(&roads).iter().map(|way| way.line.length()).collect();
    drawn.sort_by(f32::total_cmp);
    assert_eq!(drawn.len(), 2);
    assert!((drawn[0] - over.line().length()).abs() < 2.0, "{drawn:?}");
    assert!((drawn[1] - 2000.0).abs() < 0.1, "{drawn:?}");

    // With the bow taken up, the street is the one piece it was.
    while let Some(id) = roads.iter().find(|road| !road.curve().is_straight()).map(|road| road.id) {
        take_up(&mut roads, id);
    }
    assert_eq!(roads.len(), 1, "{roads:?}");
    assert!(off(&roads[0].curve(), &street) < 0.1);
}

#[test]
fn a_curve_a_road_crossed_is_one_again_without_it() {
    let (mut roads, mut ids) = (Vec::new(), Ids::new());
    let whole = bow(vec2(-900.0, 0.0), vec2(0.0, 900.0), vec2(900.0, 0.0));
    put(&mut roads, &mut ids, whole);
    for x in [-400.0, 0.0, 400.0] {
        put(&mut roads, &mut ids, Curve::straight(vec2(x, 0.0), vec2(x, 900.0)));
    }
    assert_eq!(roads.len(), 10);
    while let Some(id) = roads.iter().find(|road| road.curve().is_straight()).map(|road| road.id) {
        take_up(&mut roads, id);
    }
    assert_eq!(roads.len(), 1, "{roads:?}");
    assert!(off(&roads[0].curve(), &whole) < 2.0, "{roads:?}");
}

#[test]
fn a_curve_that_cannot_be_laid_says_why() {
    let (mut roads, mut ids) = (Vec::new(), Ids::new());
    put(&mut roads, &mut ids, Curve::straight(vec2(-1000.0, 0.0), vec2(1000.0, 0.0)));
    let why = |from, bend, to| lane(&roads, bow(from, bend, to)).refusal;
    let (a, b) = (vec2(-300.0, 400.0), vec2(300.0, 400.0));
    assert_eq!(why(a, vec2(0.0, 900.0), b), None);
    assert_eq!(why(a, vec2(0.0, 1900.0), b), Some(Refusal::Tight));
    // It comes by the road without a crossing.
    assert_eq!(why(a, vec2(0.0, -200.0), b), Some(Refusal::Close));
    // It leaves the road and comes back to its side.
    assert_eq!(why(vec2(0.0, 0.0), vec2(200.0, 500.0), vec2(800.0, 60.0)), Some(Refusal::Close));
    // Out of the green at its middle, with both ends on it.
    let far = (vec2(-900.0, 1700.0), vec2(0.0, 3200.0), vec2(900.0, 1700.0));
    assert_eq!(why(far.0, far.1, far.2), Some(Refusal::OffTheGreen));
    // Along the road it begins on.
    assert_eq!(why(vec2(0.0, 0.0), vec2(500.0, 30.0), vec2(900.0, 700.0)), Some(Refusal::Sharp));
}

#[test]
fn a_bend_near_one_that_goes_smoothly_on_is_that_one() {
    let (mut roads, mut ids) = (Vec::new(), Ids::new());
    put(&mut roads, &mut ids, Curve::straight(vec2(-800.0, 0.0), vec2(0.0, 0.0)));
    let (from, to) = (vec2(0.0, 0.0), vec2(600.0, 500.0));
    // The bend by the hand is at 420, 30: a little off the way the road goes.
    let smooth = bent(&roads, from, to, vec2(60.0, -110.0));
    assert!(smooth.bend.y.abs() < 0.01 && smooth.bend.x > 300.0, "{smooth:?}");
    put(&mut roads, &mut ids, smooth);
    assert_eq!(ways(&roads).len(), 1, "the two are one road to look at");
    // Well off it, it is where the hand has it, and with hardly a pull it is straight.
    let free = bent(&roads, from, to, vec2(-150.0, 150.0));
    assert_eq!(free.bend, vec2(0.0, 550.0));
    assert!(bent(&roads, from, to, vec2(5.0, 5.0)).is_straight());
}

/// Two roads whose ways cross before both of them: from near there the bend goes
/// smoothly on from both, and from nearer one's way than the other's it goes on from
/// that one.
#[test]
fn a_bend_between_two_roads_goes_smoothly_on_from_both() {
    let (mut roads, mut ids) = (Vec::new(), Ids::new());
    put(&mut roads, &mut ids, Curve::straight(vec2(-900.0, 0.0), vec2(0.0, 0.0)));
    put(&mut roads, &mut ids, Curve::straight(vec2(600.0, 1400.0), vec2(600.0, 600.0)));
    let (from, to) = (vec2(0.0, 0.0), vec2(600.0, 600.0));
    for (x, y) in [(0.0, 0.0), (30.0, 20.0), (-25.0, 30.0), (20.0, -35.0)] {
        // The bend is where the pull has it twice over from the middle, 300, 300.
        let hand = bent(&roads, from, to, vec2(150.0 + x, -150.0 + y));
        assert!(hand.bend.distance(vec2(600.0, 0.0)) < 0.01, "{hand:?}");
    }
    let (first, last) = (bent(&roads, from, to, vec2(20.0, -130.0)), bent(&roads, from, to, vec2(140.0, -10.0)));
    assert!(first.bend.y.abs() < 0.01 && first.bend.x < 400.0, "{first:?}");
    assert!((last.bend.x - 600.0).abs() < 0.01 && last.bend.y > 200.0, "{last:?}");
}

/// A joint in the road it begins on, where a path goes off to the other side, does not
/// let it lie over the piece beyond.
#[test]
fn a_joint_does_not_let_a_road_lie_on_the_next_piece() {
    let along = bow(vec2(-80.0, 0.0), vec2(60.0, 105.0), vec2(1080.0, 115.0));
    let (mut roads, mut ids) = (Vec::new(), Ids::new());
    put(&mut roads, &mut ids, Curve::straight(vec2(-1000.0, 0.0), vec2(1200.0, 0.0)));
    assert_eq!(lane(&roads, along).refusal, Some(Refusal::Close));
    put(&mut roads, &mut ids, Curve::straight(vec2(0.0, 0.0), vec2(0.0, -500.0)));
    assert_eq!(roads.len(), 3);
    assert_eq!(lane(&roads, along).refusal, Some(Refusal::Close));
}

/// Out and back by the same way, with both ends in one place or not.
#[test]
fn a_road_that_folds_back_is_refused() {
    for (from, bend, to) in [
        (vec2(566.0, 0.0), vec2(1095.0, 366.0), vec2(566.0, 0.0)),
        (vec2(0.0, 0.0), vec2(885.4, 0.0), vec2(437.7, 0.0)),
    ] {
        assert_eq!(lane(&[], bow(from, bend, to)).refusal, Some(Refusal::Tight), "{bend:?}");
    }
}

/// So gentle a bend that its pieces are straight, in whatever order they are joined.
#[test]
fn a_gentle_bend_is_one_again_whatever_goes_first() {
    let whole = bow(vec2(-900.0, 0.0), vec2(0.4, 47.9), vec2(900.0, 0.0));
    for seed in 0..60 {
        let mut rng = Rng::new(seed);
        let (mut roads, mut ids) = (Vec::new(), Ids::new());
        put(&mut roads, &mut ids, whole);
        for x in [-474.0, 351.0, -596.0, -357.0] {
            let plan = plan_along(&roads, RoadSize::Path, 40.0, Curve::straight(vec2(x, -400.0), vec2(x, 400.0)));
            assert_eq!(plan.refusal, None);
            lay(&mut roads, &mut ids, &plan);
        }
        loop {
            let paths: Vec<u32> = (roads.iter())
                .filter(|road| road.size == RoadSize::Path)
                .map(|road| road.id)
                .collect();
            if paths.is_empty() {
                break;
            }
            take_up(&mut roads, paths[rng.index(paths.len())]);
        }
        assert_eq!(roads.len(), 1, "{seed}: {roads:?}");
        assert!(off(&roads[0].curve(), &whole) < 1.5);
    }
}

/// On the outside and on the inside of a bend, each house with its front to the road.
#[test]
fn houses_stand_along_a_bend() {
    let tuning = Tuning {
        house_every: 0.0,
        needs: false,
        river: false,
        hills: false,
        ..Tuning::default()
    };
    for bend in [500.0, 1100.0, -900.0] {
        let mut rng = Rng::new(2);
        let mut town = Town::hamlet(&mut rng, &tuning);
        let before = town.houses.len();
        let at = |x: f32, y: f32| vec2(x, 1100.0 + y);
        let curve = bow(at(-900.0, 0.0), at(0.0, bend), at(900.0, 0.0));
        let size = RoadSize::Lane;
        let plan = plan_along(&town.roads, size, tuning.road(size).width, curve);
        assert_eq!(plan.refusal, None, "{bend}");
        town.lay(&plan, &mut Vec::new());
        for _ in 0..900 {
            town.step(&tuning, &mut rng, &mut Vec::new());
        }
        check(&town, "a bend");
        let line = curve.line();
        let (mut inside, mut outside) = (0, 0);
        for house in town.houses.iter().filter(|house| line.off(house.at) < 300.0) {
            let (on, along) = line.nearest(house.at);
            let to_road = (on - house.at).normalized();
            assert!(house.front().dot(to_road) > 0.97, "{bend}: {house:?}");
            let aside = line.at(along).1.perpendicular().dot(to_road);
            *(if aside * bend > 0.0 { &mut inside } else { &mut outside }) += 1;
        }
        assert!(inside >= 3 && outside >= 3, "{bend}: {inside} and {outside} of {}", town.houses.len());
        assert!(town.houses.len() >= before);
    }
}

#[test]
fn the_town_says_what_it_lays_along_a_bend_once() {
    let tuning = flat();
    let mut town = Town::hamlet(&mut Rng::new(1), &tuning);
    let mut events = Vec::new();
    let curve = bow(vec2(-600.0, 1200.0), vec2(0.0, 1700.0), vec2(600.0, 1200.0));
    let plan = plan_along(&town.roads, RoadSize::Path, 56.0, curve);
    town.lay(&plan, &mut events);
    let laid = events.iter().filter(|event| matches!(event, Event::RoadLaid { .. })).count();
    assert_eq!(laid, 1);
}

/// A bend and its chord meet at both ends. Only the end that is left with two pieces
/// can have them made one, or the third road at the other end is left with nothing.
#[test]
fn a_bend_and_its_chord_are_not_joined_at_the_wrong_end() {
    let (mut roads, mut ids) = (Vec::new(), Ids::new());
    let (a, b) = (vec2(-400.0, 0.0), vec2(400.0, 0.0));
    put(&mut roads, &mut ids, Curve::straight(a, b));
    put(&mut roads, &mut ids, bow(a, vec2(0.0, 900.0), b));
    put(&mut roads, &mut ids, Curve::straight(a, vec2(-900.0, 0.0)));
    put(&mut roads, &mut ids, Curve::straight(b, vec2(900.0, 0.0)));
    let gone = roads.iter().find(|road| road.to == vec2(900.0, 0.0)).expect("it was laid").id;
    take_up(&mut roads, gone);
    assert_eq!(roads.len(), 3, "{roads:?}");
    assert_eq!(roads.iter().filter(|road| road.ends_at(a)).count(), 3);
}
