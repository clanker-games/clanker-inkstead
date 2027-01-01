//! What houses are: that each is made of shapes there are, within the ground it says it
//! covers, that hardly two homes are the same, and that the great buildings are few.

use std::collections::BTreeSet;

use engine::assets::Assets;
use engine::prelude::*;
use inkstead::curve::Curve;
use inkstead::homes::{DEEP, DEEP_WING, FRONTS, Home, Kind, Room, Shape, Side};
use inkstead::house_view::{dressed, parts, shape};
use inkstead::needs::Building;
use inkstead::shapes::{SHAPES, UNPAINTED};
use inkstead::roads::{RoadSize, plan_along};
use inkstead::town::{GROWING, House, RAISING, Town};
use inkstead::{Tuning, World};

use crate::roads::flat;

/// Every building that is always the same, and homes for all kinds of room, each with
/// an id.
pub fn kinds() -> Vec<(Kind, u32)> {
    let mut rng = Rng::new(4);
    let mut all = Vec::new();
    for id in 0..1500 {
        let room = Room {
            wide: FRONTS[rng.index(3)],
            deep: [DEEP, DEEP_WING][rng.index(2)],
            size: RoadSize::ALL[rng.index(3)],
            corner: [None, None, Some(Side::Left), Some(Side::Right)][rng.index(4)],
        };
        all.push((Kind::choose(&room, 100, |_| 0, &mut rng), id));
        all.push((Kind::choose(&room, 5, |_| 9, &mut rng), id));
    }
    // And each home when it has grown.
    let grown = all.iter().filter_map(|&(kind, id)| match kind {
        Kind::Home(home) if home.floors < home.most => Some((Kind::Home(Home { floors: home.most, ..home }), id)),
        _ => None,
    });
    let grown: Vec<_> = grown.collect();
    all.extend(grown);
    all.extend(Building::ALL.map(|building| (building.kind(), 7)));
    all
}

/// The least and the most of the places of a house's corners, in its own frame.
pub fn bounds(assets: &Assets, kind: Kind, id: u32) -> (Vec3, Vec3) {
    let (mut low, mut high) = (vec3(9e9, 9e9, 9e9), vec3(-9e9, -9e9, -9e9));
    for part in parts(kind, id) {
        // The sails are told by the ground they need as they turn.
        if part.shape == "sails" || part.shape == "waterwheel" {
            continue;
        }
        let shape = shape(&part.shape).unwrap_or_else(|| panic!("{kind:?} has no shape {}", part.shape));
        for name in shape.plain.iter().chain(shape.stone).chain(shape.skin) {
            for corner in assets.mesh(name).expect("a mesh of the assets").corners() {
                let at = part.at + part.turn.apply(vec3(corner.x, corner.y, corner.height));
                low = vec3(low.x.min(at.x), low.y.min(at.y), low.z.min(at.z));
                high = vec3(high.x.max(at.x), high.y.max(at.y), high.z.max(at.z));
            }
        }
    }
    (low, high)
}

#[test]
fn every_house_is_within_the_ground_it_covers() {
    let assets = Assets::of::<World>().expect("the assets load");
    for (kind, id) in kinds() {
        let (low, high) = bounds(assets, kind, id);
        let half = kind.half();
        // Eaves by the side of the next house's may cross a little, a turret is where no
        // house is next, and a sign hangs out to the side of the road.
        // What stands at the river has its wheel or its jetty over the water behind it.
        let water = if matches!(kind, Kind::Watermill | Kind::Fishery) { 100.0 } else { 0.0 };
        let over = (-half.x - low.x).max(high.x - half.x).max(-half.y - low.y - water).max(high.y - half.y - 2.0);
        assert!(over < 10.0, "{kind:?} {id} is {over} over: {low:?} to {high:?}");
        assert!(low.z > -30.0 && high.z < kind.high() + 45.0, "{kind:?}: {low:?} to {high:?}");
    }
}

#[test]
fn hardly_two_homes_are_the_same() {
    let homes: Vec<(Kind, u32)> =
        kinds().into_iter().filter(|(kind, _)| matches!(kind, Kind::Home(_))).take(1000).collect();
    let looks: BTreeSet<String> = homes.iter().map(|&(kind, id)| format!("{:?}", parts(kind, id))).collect();
    assert!(looks.len() > 930, "{} looks of {} homes", looks.len(), homes.len());
    // And one is the same in every frame.
    let (kind, id) = homes[7];
    assert_eq!(parts(kind, id), parts(kind, id));
}

/// By the room: a narrow plot has no wide house, no wing without the depth for one, and
/// no straw on a tower.
#[test]
fn a_home_goes_by_its_room() {
    let mut rng = Rng::new(9);
    for (place, &wide) in FRONTS.iter().enumerate() {
        for deep in [DEEP, DEEP_WING] {
            let mut wings = 0;
            for _ in 0..300 {
                let room = Room {
                    wide,
                    deep,
                    size: RoadSize::Lane,
                    corner: None,
                };
                let kind = Kind::choose(&room, 5, |_| 9, &mut rng);
                let half = kind.half();
                assert!(half.x * 2.0 <= wide && half.y * 2.0 <= deep + 1.0, "{kind:?} in {room:?}");
                let Kind::Home(home) = kind else { continue };
                let Home { width, floors, wing, lean_to, .. } = home;
                assert_eq!(usize::from(width) + usize::from(lean_to.is_some()), place);
                assert!((1..=3).contains(&home.most) && !(home.most == 3 && home.cover.is_straw()));
                assert!((1..=home.most).contains(&floors) && floors < 3);
                assert!(home.shape != Shape::Hip || width > 0);
                wings += usize::from(wing);
            }
            assert_eq!(wings > 0, deep == DEEP_WING);
        }
    }
}

#[test]
fn a_town_is_mostly_homes_and_none_of_what_the_player_places() {
    let tuning = Tuning {
        house_every: 0.0,
        needs: false,
        river: false,
        hills: false,
        ..Tuning::default()
    };
    let mut rng = Rng::new(6);
    let mut town = Town::hamlet(&mut rng, &tuning);
    for (k, size) in [RoadSize::Street, RoadSize::Lane, RoadSize::Path, RoadSize::Path].into_iter().enumerate() {
        let y = -1700.0 + 900.0 * k as f32 + if k > 1 { 300.0 } else { 0.0 };
        let line = Curve::straight(vec2(-1600.0, y), vec2(1600.0, y));
        let plan = plan_along(&town.roads, size, tuning.road(size).width, line);
        assert_eq!(plan.refusal, None, "{size:?}");
        town.lay(&plan, &mut Vec::new());
        for _ in 0..200 {
            town.step(&tuning, &mut rng, &mut Vec::new());
        }
    }
    let count = |kind: Kind| town.houses.iter().filter(|house| house.kind == kind).count();
    let homes = town.houses.iter().filter(|house| matches!(house.kind, Kind::Home(_))).count();
    let all = town.houses.len();
    assert!(all > 60 && homes * 3 > all, "{homes} of {all}");
    assert!(Building::ALL.iter().all(|building| count(building.kind()) == 0));
}

/// Else a part that lost a mesh is only missed by eye, and one no home has is taken to
/// be in the game.
#[test]
fn every_mesh_of_a_house_is_in_one_shape_and_every_shape_is_in_some_house() {
    let assets = Assets::of::<World>().expect("the assets load");
    // What is drawn by itself, and not as a part of a house.
    let apart = ["tree.mesh", "ground.mesh", "bridge.mesh", "people.mesh", "crops.mesh", "farmyard.mesh", "page.mesh", "hills.mesh"];
    let of_a_house = |name: &str| !apart.contains(&assets.mesh_place(name).expect("its file").file.as_str());
    let mut told = Vec::new();
    for shape in SHAPES {
        for (meshes, end) in [(shape.plain, ""), (shape.stone, "_stone"), (shape.skin, "_skin")] {
            for (k, mesh) in meshes.iter().enumerate() {
                let one = format!("{}{end}", shape.name);
                assert!(*mesh == one || *mesh == format!("{one}_{k}"), "{mesh} is in {}", shape.name);
                told.push(mesh.to_string());
                // And as it is before it is painted.
                let place = UNPAINTED.binary_search_by(|twins| twins.0.cmp(mesh)).expect("its twins");
                told.extend(UNPAINTED[place].1.map(str::to_string));
            }
        }
    }
    told.sort();
    let mut there: Vec<String> =
        assets.meshes().map(|mesh| mesh.name()).filter(|name| of_a_house(name)).map(str::to_string).collect();
    there.sort();
    assert_eq!(told, there);

    // Each with a few ids, for what comes with one in many.
    let placed: BTreeSet<String> = (kinds().into_iter())
        .flat_map(|(kind, id)| (0..8).flat_map(move |more| dressed(kind, id + 5000 * more, more % 5)))
        .map(|part| part.shape)
        .collect();
    let idle: Vec<&str> = SHAPES.iter().map(|shape| shape.name).filter(|&name| !placed.contains(name)).collect();
    assert!(idle.is_empty(), "in no house: {idle:?}");
}

/// The meshes a house is drawn with, each with its scale and whether it has stones and a
/// shadow.
fn drawn(kind: Kind, id: u32, age: u32) -> Vec<(&'static str, f32, bool, bool)> {
    let mut town = World::new(1, flat()).town;
    town.houses = vec![House { age, ..House::new(id, kind, Vec2::ZERO) }];
    let mut list = DrawList::new();
    inkstead::house_view::draw(&town, &mut list);
    let mut all: Vec<_> = (list.tagged("house"))
        .map(|command| match command.op {
            Op::Solid { name, scale, dress, .. } => (name, scale, dress.surface.is_some(), !dress.no_shadow),
            _ => panic!("{command:?}"),
        })
        .collect();
    all.sort_by(|a, b| a.0.cmp(b.0));
    all
}

#[test]
fn a_house_is_drawn_with_all_its_meshes_and_grows_to_its_size() {
    for (kind, id) in kinds().into_iter().take(600) {
        let mut wanted = Vec::new();
        let parts = parts(kind, id);
        for part in &parts {
            let shape = shape(&part.shape).expect("a shape there is");
            let line = part.shape.starts_with("wing_joint") || part.shape.starts_with("wing_valley");
            wanted.extend(shape.plain.iter().map(|&mesh| (mesh, 1.0, false, !line)));
            wanted.extend(shape.stone.iter().map(|&mesh| (mesh, 1.0, true, true)));
            // One for each slope of a roof.
            wanted.extend(shape.skin.iter().flat_map(|&mesh| [(mesh, 1.0, false, false); 2]));
        }
        wanted.sort_by(|a, b| a.0.cmp(b.0));
        assert_eq!(drawn(kind, id, GROWING), wanted, "{kind:?} {id}");
        assert!(drawn(kind, id, 0).iter().all(|one| one.1 < 0.2));

        let Kind::Home(home) = kind else { continue };
        let has = |start: &str| parts.iter().any(|part| part.shape.starts_with(start));
        assert_eq!(has("wing_"), home.wing, "{home:?}");
        assert_eq!(has("leanto") || has("stair"), home.lean_to.is_some(), "{home:?}");
        assert!(!has("turret") || home.corner.is_some() && home.floors > 1 && !home.cover.is_straw());
    }
}

/// Each mesh has the same one in a thin wash and in lines alone: the same corners,
/// triangles and strokes, in other paint.
#[test]
fn a_mesh_has_the_same_lines_before_it_is_painted() {
    let assets = Assets::of::<World>().expect("the assets");
    let all = SHAPES.iter().flat_map(|shape| shape.plain.iter().chain(shape.stone).chain(shape.skin));
    let mut count = 0;
    for name in all {
        let place = UNPAINTED.binary_search_by(|twins| twins.0.cmp(name)).unwrap_or_else(|_| panic!("{name} has none"));
        let mesh = assets.mesh(name).expect("a mesh");
        for twin in UNPAINTED[place].1 {
            let twin = assets.mesh(twin).expect("its twin");
            assert!(mesh.corners() == twin.corners(), "{name}");
            assert_eq!(mesh.triangles().len(), twin.triangles().len(), "{name}");
            assert_eq!(mesh.strokes().len(), twin.strokes().len(), "{name}");
        }
        count += 1;
    }
    assert_eq!(count, UNPAINTED.len());
}

/// How far a mesh is: 1 in its lines, 2 with a thin wash and 3 painted.
fn stage_of(name: &str) -> (&str, u32) {
    let twin = |k: usize| UNPAINTED.iter().find(|twins| twins.1[k] == name);
    match (twin(1), twin(0)) {
        (Some(twins), _) => (twins.0, 1),
        (_, Some(twins)) => (twins.0, 2),
        _ => (name, 3),
    }
}

#[test]
fn a_house_is_drawn_in_ink_from_end_to_end_before_it_has_any_color() {
    let some = kinds().into_iter().step_by(601).chain(Building::ALL.map(|building| (building.kind(), 7)));
    for (kind, id) in some {
        let whole = drawn(kind, id, GROWING).len();
        let mut had: std::collections::BTreeMap<&str, u32> = Default::default();
        let (mut inked, mut thin) = (false, false);
        for age in (0..=GROWING).step_by(GROWING as usize / 40) {
            let now = drawn(kind, id, age);
            let stages: Vec<(&str, u32)> = now.iter().map(|mesh| stage_of(mesh.0)).collect();
            if stages.iter().any(|&(_, stage)| stage > 1) {
                assert!(inked && now.len() == whole, "{kind:?} has color before all its lines");
            }
            inked |= now.len() == whole && stages.iter().all(|&(_, stage)| stage == 1);
            thin |= stages.iter().any(|&(_, stage)| stage == 2);
            // Lines on paper throw no shadow.
            assert!(now.iter().zip(&stages).all(|(mesh, &(_, stage))| stage > 1 || !mesh.3 && !mesh.2));
            // A shape it has twice, such as two dormers, by the one that is behind.
            let mut least: std::collections::BTreeMap<&str, u32> = Default::default();
            for (name, stage) in stages {
                let at = least.entry(name).or_insert(stage);
                *at = stage.min(*at);
            }
            if now.len() == whole {
                for (name, stage) in least {
                    let before = had.insert(name, stage).unwrap_or(0);
                    assert!(before <= stage, "{kind:?}: {name} loses its color");
                }
            }
        }
        assert!(inked && thin, "{kind:?}");
    }
}

#[test]
fn a_floor_more_is_drawn_on_a_house_that_stands() {
    let (kind, id) = (kinds().into_iter())
        .find(|(kind, _)| matches!(kind, Kind::Home(home) if home.floors == 3 && home.wing))
        .expect("one of three floors");
    let mut town = World::new(1, flat()).town;
    let mut names = |families, age| -> Vec<&'static str> {
        town.houses = vec![House { age, families, ..House::new(id, kind, Vec2::ZERO) }];
        let mut list = DrawList::new();
        inkstead::house_view::draw(&town, &mut list);
        let of = list.tagged("house").map(|command| match command.op {
            Op::Solid { name, .. } => name,
            _ => panic!("{command:?}"),
        });
        of.collect()
    };
    let begun = names(3, GROWING - RAISING + 10);
    assert!(begun.iter().any(|name| name.starts_with("ground_") && stage_of(name).1 == 3), "{begun:?}");
    assert!(begun.iter().filter(|name| name.starts_with("upper_")).any(|name| stage_of(name).1 == 3), "{begun:?}");
    assert!(!begun.iter().any(|name| name.starts_with("roof_") && stage_of(name).1 > 1), "{begun:?}");
    // One that nobody lives in yet is new from its foot.
    assert!(names(0, GROWING / 5).iter().all(|name| stage_of(name).1 == 1));
}

#[test]
fn a_building_takes_its_time_and_one_of_an_old_save_is_whole() {
    let tuning = Tuning { build_time: 6.0, ..flat() };
    let mut town = World::new(1, flat()).town;
    town.houses = vec![House::new(900, Kind::Well, Vec2::ZERO)];
    for _ in 0..359 {
        town.build_up(&tuning);
    }
    assert!(town.houses[0].age < GROWING);
    town.build_up(&tuning);
    assert_eq!(town.houses[0].age, GROWING);

    // The first release had its steps as `age`, 48 for the whole of it.
    let mut kept = serde_json::to_value(House::new(1, Kind::Well, Vec2::ZERO)).expect("plain data");
    let fields = kept.as_object_mut().expect("its fields");
    fields.remove("built").expect("how far it is");
    fields.insert("age".to_string(), 48.into());
    let house: House = serde_json::from_value(kept).expect("it loads");
    assert_eq!(house.age, GROWING);
}

/// A turret stands by the other road, and a lean-to away from it.
#[test]
fn a_home_at_a_corner_has_its_turret_by_the_other_road() {
    let tuning = Tuning { house_every: 0.0, needs: false, ..flat() };
    let mut corners = 0;
    for seed in 1..=3 {
        let mut rng = Rng::new(seed);
        let mut town = Town::hamlet(&mut rng, &tuning);
        for (far, size) in [(-1500.0, RoadSize::Path), (-800.0, RoadSize::Lane), (700.0, RoadSize::Street)] {
            let askew = far + 37.0 * seed as f32;
            for (from, to) in [(vec2(-1700.0, far), vec2(1700.0, far)), (vec2(askew, -1700.0), vec2(far, 1700.0))] {
                let plan = plan_along(&town.roads, size, tuning.road(size).width, Curve::straight(from, to));
                assert_eq!(plan.refusal, None, "{from:?}");
                town.lay(&plan, &mut Vec::new());
            }
        }
        while !town.full {
            town.step(&tuning, &mut rng, &mut Vec::new());
        }
        for house in &town.houses {
            let Kind::Home(home) = house.kind else { continue };
            let Some(side) = home.corner else { continue };
            corners += 1;
            assert_ne!(home.lean_to, Some(side), "{house:?}");
            let aside = Vec2::from_angle(house.facing) * side.sign();
            let half = house.slab().half;
            let at = house.at + house.front() * (half.y - 60.0) + aside * (half.x + 45.0);
            let by = town.roads.iter().any(|road| road.line().off(at) < road.width / 2.0 + 5.0);
            assert!(by, "seed {seed}: no road by the corner of {house:?}");
        }
    }
    assert!(corners > 10, "{corners} corners");
}

/// A banner hangs clear of a bay on its floor, at the other corner or not at all.
#[test]
fn no_banner_hangs_in_a_bay() {
    let (mut banners, mut both) = (0, 0);
    for (kind, id) in kinds() {
        for comforts in [2, 4] {
            let parts = dressed(kind, id, comforts);
            let of = |name: &str| parts.iter().filter(|part| part.shape.starts_with(name)).map(|part| part.at).collect::<Vec<_>>();
            for banner in of("banner_") {
                banners += 1;
                for bay in of("oriel_") {
                    both += 1;
                    // A bay is as high as its floor, and a banner hangs from the top of one.
                    let apart = (banner.x - bay.x).abs() > 55.0;
                    assert!(apart || banner.z < bay.z || banner.z > bay.z + 84.0, "{kind:?} {id}");
                }
            }
        }
    }
    assert!(banners > 500 && both > 50, "{banners} {both}");
}
