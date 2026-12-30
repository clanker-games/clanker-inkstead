//! The game: its assets folder is its asset list, the view goes where it is sent and
//! never into a house, and the hamlet is all there and all seen.

use std::path::Path;

use engine::assets::{Assets, check_folder};
use engine::parts::check_gpu;
use engine::prelude::*;
use engine::seen;
use inkstead::{LAND, Tuning, World};

#[test]
fn the_assets_folder_is_the_asset_list_and_it_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if let Err(problems) = check_folder(&folder, World::ASSETS) {
        panic!("assets:\n{problems}");
    }
}

fn after(seed: u64, script: &str) -> World {
    let script = Script::parse_for::<World>(script).expect("a valid inline script");
    let run = Run::<World>::new(seed, Tuning::default(), script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    runner.into_state()
}

#[test]
fn a_script_moves_turns_and_zooms_the_view() {
    let start = after(1, "wait:1").view;
    let moved = after(1, "right+up:30").view;
    let (ahead, right) = start.ways();
    assert!((moved.at - start.at).dot(ahead) > 50.0, "{moved:?}");
    assert!((moved.at - start.at).dot(right) > 50.0, "{moved:?}");
    assert_eq!((moved.around, moved.zoom), (start.around, start.zoom));

    assert!(after(1, "turn_right:10").view.around > start.around);
    // Past the whole turn it goes on from the other end.
    assert!(after(1, "turn_left:60").view.around > 0.8);

    assert!(after(1, "zoom_in:20").view.zoom < start.zoom);
    assert!(after(1, "wheel_up:2").view.zoom < start.zoom);
    assert!(after(1, "wheel_down:2").view.zoom > start.zoom);
    assert_eq!(after(1, "zoom_in:200").view.zoom, 0.0);
    assert_eq!(after(1, "zoom_out:200").view.zoom, 1.0);
}

#[test]
fn the_view_stays_over_the_land() {
    let view = after(1, "zoom_out+right:200").view;
    assert!(view.at.x.abs() == LAND || view.at.y.abs() == LAND, "{view:?}");
}

/// Else the camera would be inside a house.
#[test]
fn the_camera_is_over_every_roof_at_its_nearest() {
    let world = after(1, "zoom_in:200");
    let assets = Assets::of::<World>().expect("the assets load");
    let highest = crate::homes::kinds().into_iter().fold((0.0, None), |most: (f32, _), (kind, id)| {
        let high = crate::homes::bounds(assets, kind, id).1.z;
        if high > most.0 { (high, Some(kind)) } else { most }
    });
    assert!(highest.0 > 450.0, "{highest:?}");
    let eye = world.view.camera(&world.tuning).from.z;
    // No house is drawn larger than its shapes.
    assert!(world.town.houses.iter().all(|house| house.scale <= 1.0));
    assert!(eye > highest.0 + 20.0, "the eye is at {eye}, a roof at {highest:?}");
}

#[test]
fn a_hamlet_has_a_row_of_houses_on_each_side_and_hardly_two_alike_side_by_side() {
    let (mut pairs, mut alike) = (0, 0);
    for seed in 1..=50 {
        let town = World::new(seed, Tuning::default()).town;
        let count = town.houses.len();
        assert!((6..=11).contains(&count) && town.roads.len() == 1, "seed {seed}: {count}");
        assert!(town.trees.len() > 25, "seed {seed}: {} trees", town.trees.len());
        for pair in town.houses.windows(2) {
            let side_by_side = pair[0].at.distance(pair[1].at) < 300.0;
            pairs += usize::from(side_by_side);
            alike += usize::from(side_by_side && pair[0].kind.like(pair[1].kind) > 3);
        }
    }
    assert!(pairs > 150 && alike * 20 < pairs, "{alike} of {pairs} pairs are alike");
    let of = |seed| World::new(seed, Tuning::default()).town;
    assert_eq!(of(3), of(3));
    assert_ne!(of(3), of(4));
}

#[test]
fn every_house_is_seen_from_where_the_game_begins() {
    let world = after(1, "wait:1");
    let seen = seen(&world);
    for house in &world.town.houses {
        let row = seen.tag("house", house.id).expect("it is drawn");
        assert!(row.seen > 1000, "house {}: {} pixels", house.id, row.seen);
    }
}

/// A game in 3D is drawn by the GPU in its window. Once the game has scenes,
/// give the script what brings each kind of screen up.
#[test]
fn every_frame_with_a_scene_is_drawn_on_the_gpu() {
    let script = "wait:10 right:10 zoom_in:40 turn_left:10 zoom_out:60 card_2 wait@300,60:3 \
                  mouse_left@300,60:3 mouse_left@500,90:5 wait@500,90:20 mouse_left@320,100:2 \
                  mouse_left@420,250:3 wait@420,250:9 remove wait@400,75:5";
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let run = Run::<World>::new(1, Tuning::default(), script);
    let mut runner = run.runner();
    for frame in 0..=run.end() {
        runner.run_to(frame);
        let mut list = DrawList::new();
        runner.state().draw(&mut list);
        if let Err(why) = check_gpu::<World>(&list) {
            panic!("frame {frame}: {why}");
        }
    }
}
