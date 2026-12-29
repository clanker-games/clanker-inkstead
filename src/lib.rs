//! Inkstead: a medieval town drawn as a page of an illuminated manuscript. So far
//! it is a hamlet to look round: the view moves, turns and zooms, and nothing can be
//! built. What the game is to be is `docs/idea.md`.
//!
//! What stands is `town.rs`, plain data in the state, and how it is seen `view.rs`.
//! Its tuning is `tuning.toml`, its asset files are in `assets/`, and its tests in
//! `tests/`. `cargo sim` runs it headless; `cargo play` opens its window.

pub mod town;
pub mod view;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use town::Town;
use view::View;

pub const CANVAS: (u32, u32) = (640, 360);

/// How far from the middle of the land the view can go, along x and along y.
pub const LAND: f32 = 900.0;

/// The numbers a person tunes while watching.
///
/// `tuning.toml` is the only place the values live. It is embedded here as the
/// default, `play` watches it on disk, and `sim` replaces or overrides it per run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub move_speed: f32,
    pub turn_speed: f32,
    pub zoom_speed: f32,
    pub wheel_step: f32,
    pub near: f32,
    pub far: f32,
    pub near_tilt: f32,
    pub far_tilt: f32,
    pub whole_leaves: f32,
    pub shadow_steps: i32,
}

impl Default for Tuning {
    /// The embedded `tuning.toml`. Panics if that file is not a complete tuning,
    /// which any test that makes a world would catch.
    fn default() -> Self {
        match parse_tuning(include_str!("../tuning.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
}

/// A fact the game emits during a step. None yet.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    pub view: View,
    pub town: Town,
}

const TURN_LEFT: Act = Act::of(World::ACTIONS, "turn_left");
const TURN_RIGHT: Act = Act::of(World::ACTIONS, "turn_right");
const ZOOM_IN: Act = Act::of(World::ACTIONS, "zoom_in");
const ZOOM_OUT: Act = Act::of(World::ACTIONS, "zoom_out");

impl Game for World {
    const NAME: &'static str = "inkstead";
    const TITLE: &'static str = "Inkstead";

    const CANVAS_SIZE: (u32, u32) = CANVAS;
    const FILL_WINDOW: bool = true;
    const GPU_SCENE: bool = true;
    /// The mouse wheel.
    const KEYS: bool = true;
    /// The owner, 2026-12-28: it is not for phones.
    const TOUCH: Touch = Touch::NoPhones;

    /// A new one goes at the end: replays hold an action by its place here.
    const ACTIONS: &'static [Action] = &[
        Action::new("turn_left", "Turn left").key(Bind::Q).pad(Bind::PadLB),
        Action::new("turn_right", "Turn right").key(Bind::E).pad(Bind::PadRB),
        Action::new("zoom_in", "Zoom in").key(Bind::R).pad(Bind::PadRT),
        Action::new("zoom_out", "Zoom out").key(Bind::F).pad(Bind::PadLT),
    ];

    /// Every file in `assets/`, by its path from that folder, embedded with
    /// `include_bytes!`. A test fails on a file there that this list leaves out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile {
            name: "palette.txt",
            bytes: include_bytes!("../assets/palette.txt"),
        },
        AssetFile {
            name: "surfaces.txt",
            bytes: include_bytes!("../assets/surfaces.txt"),
        },
        AssetFile {
            name: "ground.mesh",
            bytes: include_bytes!("../assets/ground.mesh"),
        },
        AssetFile {
            name: "slated.mesh",
            bytes: include_bytes!("../assets/slated.mesh"),
        },
        AssetFile {
            name: "thatched.mesh",
            bytes: include_bytes!("../assets/thatched.mesh"),
        },
        AssetFile {
            name: "tiled.mesh",
            bytes: include_bytes!("../assets/tiled.mesh"),
        },
        AssetFile {
            name: "tree.mesh",
            bytes: include_bytes!("../assets/tree.mesh"),
        },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let mut rng = Rng::new(seed);
        let town = Town::hamlet(&mut rng);
        World {
            rng,
            tuning,
            view: View {
                at: vec2(0.0, 0.0),
                around: 0.07,
                zoom: 0.55,
            },
            town,
        }
    }

    fn step(&mut self, input: &Input, _events: &mut Vec<Event>) {
        let tuning = &self.tuning;
        let held = |more: Act, less: Act| f32::from(input.held(more)) - f32::from(input.held(less));
        // A notch up is -1, and nearer.
        let zoom = held(ZOOM_OUT, ZOOM_IN) * tuning.zoom_speed * DT
            + input.wheel as f32 * tuning.wheel_step;
        self.view.zoom = (self.view.zoom + zoom).clamp(0.0, 1.0);

        let turned = self.view.around
            + held(TURN_RIGHT, TURN_LEFT) * tuning.turn_speed * DT / std::f32::consts::TAU;
        self.view.around = turned - turned.floor();

        // Up on the canvas is -1, and the way the camera looks.
        let (ahead, right) = self.view.ways();
        let speed = tuning.move_speed * self.view.distance(tuning) * DT;
        let to = self.view.at + (right * input.axis_x() - ahead * input.axis_y()) * speed;
        self.view.at = vec2(to.x.clamp(-LAND, LAND), to.y.clamp(-LAND, LAND));
    }

    fn draw(&self, d: &mut DrawList) {
        view::draw(self, d);
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    /// The view is over the land and between its ends, and can be looked by.
    fn check_invariants(&self) -> Result<(), String> {
        let View { at, around, zoom } = &self.view;
        if at.x.abs() > LAND || at.y.abs() > LAND {
            return Err(format!("the view is off the land, at {}, {}", at.x, at.y));
        }
        if !(0.0..=1.0).contains(zoom) || !(0.0..=1.0).contains(around) {
            return Err(format!("the view is at {zoom} of its zoom and {around} round"));
        }
        self.view
            .camera(&self.tuning)
            .check()
            .map_err(|error| format!("the camera: {error}"))
    }
}
