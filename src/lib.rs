//! Inkstead: a medieval town drawn as a page of an illuminated manuscript. The player
//! draws roads of three sizes and houses come by themselves beside them. Their families
//! need water, bread and work, from buildings the player places, as far as they walk
//! along the roads. What the game is to be is `docs/idea.md`.
//!
//! What stands is `town.rs` and its roads `roads.rs`, plain data in the state; what
//! reaches whom `needs.rs`; the player's hand `build.rs`, and where a building would
//! stand `site.rs`; and how it is all seen `view.rs`, `road_view.rs`, `menu.rs` and
//! `ledger.rs`, which change nothing.
//! Its tuning is `tuning.toml`, its asset files are in `assets/`, and its tests in
//! `tests/`. `cargo sim` runs it headless; `cargo play` opens its window.

pub mod build;
pub mod curve;
pub mod ground;
pub mod homes;
pub mod house_view;
pub mod ledger;
pub mod menu;
pub mod needs;
pub mod river;
pub mod road_view;
pub mod roads;
pub mod shapes;
pub mod site;
pub mod town;
pub mod view;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use build::Build;
use needs::{Building, ServiceTuning};
use roads::{Refusal, RoadSize};
use homes::Kind;
use site::Unfit;
use town::Town;
use view::View;

pub const CANVAS: (u32, u32) = (640, 360);

/// How far from the middle of the land the view can go, along x and along y.
pub const LAND: f32 = 2200.0;

/// A size of road. A width is for the roads laid after it is changed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoadTuning {
    pub width: f32,
    pub gap: f32,
    pub pace: f32,
}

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
    pub house_every: f32,
    pub river: bool,
    pub needs: bool,
    pub patience: f32,
    pub come_after: f32,
    pub leave_after: f32,
    pub fall_after: f32,
    /// The seconds the last family of a house with water stays without bread or work.
    pub hold_out: f32,
    /// The families from which no house stays lived in without bread, and without work.
    pub village_at: u32,
    pub town_at: u32,
    pub rise_after: f32,
    pub path: RoadTuning,
    pub lane: RoadTuning,
    pub street: RoadTuning,
    pub well: ServiceTuning,
    pub mill: ServiceTuning,
    pub market: ServiceTuning,
    pub chapel: ServiceTuning,
    pub guildhall: ServiceTuning,
}

impl Tuning {
    pub fn building(&self, building: Building) -> &ServiceTuning {
        match building {
            Building::Well => &self.well,
            Building::Mill => &self.mill,
            Building::Market => &self.market,
            Building::Chapel => &self.chapel,
            Building::Guildhall => &self.guildhall,
        }
    }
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

/// A fact the game emits during a step.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    RoadLaid { size: RoadSize, pieces: usize },
    RoadRefused { why: Refusal },
    RoadTakenUp { id: u32 },
    HouseBegun { id: u32, kind: Kind },
    HouseGone { id: u32 },
    /// It is a village or a town from now on, and wants more.
    TownGrew { rank: needs::Rank },
    HouseRaised { id: u32, floors: u8 },
    FamilyCame { house: u32 },
    FamilyLeft { house: u32 },
    Placed { id: u32, building: Building },
    NotPlaced { why: Unfit },
}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    pub view: View,
    pub town: Town,
    pub build: Build,
    /// The last step's input, for what is pressed anew.
    pub prev: Input,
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
    /// The menu and the words are drawn at the window's size, as the scene is.
    const WINDOW_DRAW_MAX: (u32, u32) = (1920, 1080);
    const GPU_SCENE: bool = true;
    /// The mouse wheel.
    const KEYS: bool = true;
    const POINTER: bool = true;
    /// The owner, 2026-12-28: it is not for phones.
    const TOUCH: Touch = Touch::NoPhones;

    /// A new one goes at the end: replays hold an action by its place here.
    const ACTIONS: &'static [Action] = &[
        Action::new("turn_left", "Turn left").key(Bind::Q).pad(Bind::PadLB),
        Action::new("turn_right", "Turn right").key(Bind::E).pad(Bind::PadRB),
        Action::new("zoom_in", "Zoom in").key(Bind::R).pad(Bind::PadRT),
        Action::new("zoom_out", "Zoom out").key(Bind::F).pad(Bind::PadLT),
        Action::new("footpath", "Footpath").key(Bind::Digit1),
        Action::new("lane", "Lane").key(Bind::Digit2),
        Action::new("high_street", "High street").key(Bind::Digit3),
        Action::new("remove", "Remove").key(Bind::Digit4),
        Action::new("curved", "Curved roads").key(Bind::C),
        Action::new("well", "Well").key(Bind::Digit5),
        Action::new("mill", "Mill").key(Bind::Digit6),
        Action::new("market", "Market").key(Bind::Digit7),
        Action::new("chapel", "Chapel").key(Bind::Digit8),
        Action::new("guildhall", "Guildhall").key(Bind::Digit9),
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
            name: "barn.mesh",
            bytes: include_bytes!("../assets/barn.mesh"),
        },
        AssetFile {
            name: "bridge.mesh",
            bytes: include_bytes!("../assets/bridge.mesh"),
        },
        AssetFile {
            name: "chapel.mesh",
            bytes: include_bytes!("../assets/chapel.mesh"),
        },
        AssetFile {
            name: "cottage.mesh",
            bytes: include_bytes!("../assets/cottage.mesh"),
        },
        AssetFile {
            name: "field.mesh",
            bytes: include_bytes!("../assets/field.mesh"),
        },
        AssetFile {
            name: "ground.mesh",
            bytes: include_bytes!("../assets/ground.mesh"),
        },
        AssetFile {
            name: "guildhall.mesh",
            bytes: include_bytes!("../assets/guildhall.mesh"),
        },
        AssetFile {
            name: "kit_extras.mesh",
            bytes: include_bytes!("../assets/kit_extras.mesh"),
        },
        AssetFile {
            name: "kit_roofs.mesh",
            bytes: include_bytes!("../assets/kit_roofs.mesh"),
        },
        AssetFile {
            name: "kit_walls.mesh",
            bytes: include_bytes!("../assets/kit_walls.mesh"),
        },
        AssetFile {
            name: "market.mesh",
            bytes: include_bytes!("../assets/market.mesh"),
        },
        AssetFile {
            name: "shop.mesh",
            bytes: include_bytes!("../assets/shop.mesh"),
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
            name: "townhouse.mesh",
            bytes: include_bytes!("../assets/townhouse.mesh"),
        },
        AssetFile {
            name: "tree.mesh",
            bytes: include_bytes!("../assets/tree.mesh"),
        },
        AssetFile {
            name: "well.mesh",
            bytes: include_bytes!("../assets/well.mesh"),
        },
        AssetFile {
            name: "windmill.mesh",
            bytes: include_bytes!("../assets/windmill.mesh"),
        },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let mut rng = Rng::new(seed);
        let town = Town::hamlet(&mut rng, &tuning);
        World {
            rng,
            tuning,
            view: View {
                at: vec2(0.0, 0.0),
                around: 0.07,
                zoom: 0.55,
            },
            town,
            build: Build::default(),
            prev: Input::NONE,
        }
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        let tuning = &self.tuning;
        // The pointer is on the frame the player saw, drawn before the view moves.
        let hover = input.pointer.and_then(|pixel| self.view.ground_at(tuning, pixel));
        let eye = self.view.camera(tuning).from;
        // What removes looks past the homes, which it does not take.
        let taking = self.build.tool == Some(build::Tool::TakeUp);
        let over = hover.and_then(|to| self.town.seen(eye, to, taking));
        let on = (&mut self.town, tuning);
        self.build.step(input, &self.prev, (hover, over), on, events);
        self.town.step(tuning, &mut self.rng, events);
        self.prev = *input;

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

    fn draw_cursor(&self, _seat: u32, pointer: Option<(i32, i32)>, d: &mut DrawList) {
        if let Some((x, y)) = pointer {
            menu::cursor(vec2(x as f32 + 0.5, y as f32 + 0.5), d);
        }
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
        // Another gap may leave room for a house.
        self.town.full = false;
    }

    /// The view is over the land and between its ends, and can be looked by, and what
    /// stands is whole.
    fn check_invariants(&self) -> Result<(), String> {
        let View { at, around, zoom } = &self.view;
        if at.x.abs() > LAND || at.y.abs() > LAND {
            return Err(format!("the view is off the land, at {}, {}", at.x, at.y));
        }
        if !(0.0..=1.0).contains(zoom) || !(0.0..=1.0).contains(around) {
            return Err(format!("the view is at {zoom} of its zoom and {around} round"));
        }
        self.town.check()?;
        self.view
            .camera(&self.tuning)
            .check()
            .map_err(|error| format!("the camera: {error}"))
    }
}
