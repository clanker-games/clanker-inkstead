//! Inkstead: a medieval town drawn as a page of an illuminated manuscript. The player
//! draws roads of three sizes and houses come by themselves beside them. Their families
//! need water, bread and work, from buildings the player places, as far as they walk
//! along the roads. What the game is to be is `docs/idea.md`.
//!
//! What stands is `town.rs` and its roads `roads.rs`, plain data in the state; what
//! reaches whom `needs.rs`; what it costs and what comes in `purse.rs`; the player's hand `build.rs`, and where a building would
//! stand `site.rs`; and how it is all seen `view.rs`, `road_view.rs`, `menu.rs`,
//! `ledger.rs` and `esc_menu.rs`, which change nothing.
//! Its tuning is `tuning.toml`, its asset files are in `assets/`, and its tests in
//! `tests/`. `cargo sim` runs it headless; `cargo play` opens its window.

pub mod build;
pub mod curve;
pub mod esc_menu;
pub mod field_view;
pub mod fields;
pub mod ground;
pub mod heard;
pub mod hills;
pub mod homes;
pub mod house_view;
pub mod ledger;
pub mod life;
pub mod menu;
pub mod needs;
pub mod page;
pub mod people;
pub mod purse;
pub mod river;
pub mod road_view;
pub mod roads;
pub mod save;
pub mod shapes;
pub mod site;
pub mod town;
pub mod view;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use build::Build;
use page::{Deed, Page};
use needs::{Building, ServiceTuning};
use people::People;
use purse::GoldTuning;
use roads::{Refusal, RoadSize};
use save::Kept;
use homes::Kind;
use site::Unfit;
use town::Town;
use view::View;

pub const CANVAS: (u32, u32) = (640, 360);

/// How far from the middle of the land the view can go, along x and along y.
pub const LAND: f32 = 3000.0;

/// A size of road. A width is for the roads laid after it is changed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoadTuning {
    pub width: f32,
    pub gap: f32,
    pub pace: f32,
    /// What a piece of it as long as one house costs.
    pub gold: f32,
}

/// The fields.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldTuning {
    /// How many squares of one feed a family, and how far a mill can be.
    pub tiles: f32,
    pub reach: f32,
    /// What a square costs.
    pub gold: f32,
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
    /// How far a shadow's edge goes to each side for each unit it falls.
    pub shadow_spread: f32,
    /// How strong the sun is: at 1 a face straight toward it is 1.23 ramp steps lighter.
    pub sun: f32,
    /// How warm the sun is and how cool the shade, of 255.
    pub sun_tint: u8,
    pub shade_tint: u8,
    /// How dark the most closed in corner is, of 255, and how near what closes it in
    /// stands, in units.
    pub corner_dark: u8,
    pub corner_reach: f32,
    /// How much light walls throw on what is by them.
    pub bounce: f32,
    pub house_every: f32,
    pub build_time: f32,
    pub river: bool,
    pub hills: bool,
    pub needs: bool,
    /// Whether things cost gold.
    pub money: bool,
    /// Whether families leave a house that has not what the town wants.
    pub leaving: bool,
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
    pub gold: GoldTuning,
    pub path: RoadTuning,
    pub lane: RoadTuning,
    pub street: RoadTuning,
    pub well: ServiceTuning,
    pub mill: ServiceTuning,
    pub market: ServiceTuning,
    pub chapel: ServiceTuning,
    pub guildhall: ServiceTuning,
    pub watermill: ServiceTuning,
    pub fishery: ServiceTuning,
    pub smithy: ServiceTuning,
    pub quarry: ServiceTuning,
    pub inn: ServiceTuning,
    pub square: ServiceTuning,
    pub garden: ServiceTuning,
    pub orchard: ServiceTuning,
    pub cross: ServiceTuning,
    pub field: FieldTuning,
    /// The families more that a windmill feeds within so far of a hill.
    pub windy: u32,
    pub windy_reach: f32,
}

impl Tuning {
    pub fn building(&self, building: Building) -> &ServiceTuning {
        match building {
            Building::Well => &self.well,
            Building::Mill => &self.mill,
            Building::Market => &self.market,
            Building::Chapel => &self.chapel,
            Building::Guildhall => &self.guildhall,
            Building::Watermill => &self.watermill,
            Building::Fishery => &self.fishery,
            Building::Smithy => &self.smithy,
            Building::Quarry => &self.quarry,
            Building::Inn => &self.inn,
            Building::Square => &self.square,
            Building::Garden => &self.garden,
            Building::Orchard => &self.orchard,
            Building::Cross => &self.cross,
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
    FieldSown { id: u32 },
    FieldGone { id: u32 },
    /// What the town has done is painted in the margin.
    Painted { deed: Deed },
    ToolTaken,
    LeafTurned,
    /// The bell of a chapel, for the hours.
    Bell,
    /// A blackbird, now and then.
    Bird,
    /// The town is written down, as it is every minute.
    Kept,
}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    /// What the town is called.
    pub name: String,
    /// The steps since it was last kept.
    pub unkept: u32,
    pub view: View,
    pub town: Town,
    /// Who is out in the streets, for the eye alone.
    pub people: People,
    /// The border of the page and what is painted in its margin.
    pub page: Page,
    /// The steps since the window opened, which the music goes by.
    pub beat: u32,
    pub build: Build,
    /// How fast time goes, by its place in [`PACES`], and whether it is stopped.
    pub pace: u8,
    pub stopped: bool,
    /// The last step's input, for what is pressed anew.
    pub prev: Input,
}

const TURN_LEFT: Act = Act::of(World::ACTIONS, "turn_left");
const TURN_RIGHT: Act = Act::of(World::ACTIONS, "turn_right");
const ZOOM_IN: Act = Act::of(World::ACTIONS, "zoom_in");
const ZOOM_OUT: Act = Act::of(World::ACTIONS, "zoom_out");
const PAUSE: Act = Act::of(World::ACTIONS, "pause");
const FASTER: Act = Act::of(World::ACTIONS, "faster");

/// The steps of its people that a town has when it is opened again, which it does not keep.
const OUT: u32 = 1500;

/// The steps from one time the town is kept to the next.
const KEEP: u32 = 60 * 60;

/// The steps from one ringing of a chapel's bell to the next.
const HOUR: u32 = 170 * 60;

/// The steps from one time a bird may sing to the next.
const BIRD: u32 = 41 * 60;

/// How many steps of the town a step of the game is, by the pace that is chosen. The
/// first stops it.
pub const PACES: [u32; 4] = [0, 1, 2, 4];

impl World {
    /// The place in [`PACES`] of how fast time goes.
    pub fn pace_now(&self) -> usize {
        if self.stopped { 0 } else { usize::from(self.pace) }
    }

    fn set_pace(&mut self, pace: usize) {
        self.stopped = pace == 0;
        if pace > 0 {
            self.pace = pace as u8;
        }
    }
}

impl Game for World {
    const NAME: &'static str = "inkstead";
    const TITLE: &'static str = "Inkstead";
    const MENU: MenuLook = esc_menu::LOOK;

    const CANVAS_SIZE: (u32, u32) = CANVAS;
    const FILL_WINDOW: bool = true;
    /// The menu and the words are drawn at the window's size, as the scene is.
    const WINDOW_DRAW_MAX: (u32, u32) = (1920, 1080);
    const GPU_SCENE: bool = true;
    /// Soft shadows, dark corners and light that walls throw.
    const SOFT_LIGHT: bool = true;
    /// The mouse wheel.
    const KEYS: bool = true;
    const POINTER: bool = true;
    const SLOTS: u32 = 3;
    const SAVE_ANYWHERE: bool = true;
    /// The owner, 2026-12-28: it is not for phones.
    const TOUCH: Touch = Touch::NoPhones;

    /// A new one goes at the end: replays hold an action by its place here.
    const ACTIONS: &'static [Action] = &[
        Action::new("turn_left", "Turn left").key(Bind::Q).pad(Bind::PadLB),
        Action::new("turn_right", "Turn right").key(Bind::E).pad(Bind::PadRB),
        Action::new("zoom_in", "Zoom in").key(Bind::R).pad(Bind::PadRT),
        Action::new("zoom_out", "Zoom out").key(Bind::F).pad(Bind::PadLT),
        Action::new("next_tab", "Next leaf of the menu").key(Bind::Tab),
        Action::new("card_1", "First card").key(Bind::Digit1),
        Action::new("card_2", "Second card").key(Bind::Digit2),
        Action::new("card_3", "Third card").key(Bind::Digit3),
        Action::new("card_4", "Fourth card").key(Bind::Digit4),
        Action::new("card_5", "Fifth card").key(Bind::Digit5),
        Action::new("card_6", "Sixth card").key(Bind::Digit6),
        Action::new("remove", "Remove").key(Bind::X),
        Action::new("curved", "Curved roads").key(Bind::C),
        Action::new("pause", "Stop time").key(Bind::Space),
        Action::new("faster", "Faster time").key(Bind::T),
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
            name: "birds.wav",
            bytes: include_bytes!("../assets/birds.wav"),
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
            name: "crops.mesh",
            bytes: include_bytes!("../assets/crops.mesh"),
        },
        AssetFile {
            name: "cross.mesh",
            bytes: include_bytes!("../assets/cross.mesh"),
        },
        AssetFile {
            name: "farmyard.mesh",
            bytes: include_bytes!("../assets/farmyard.mesh"),
        },
        AssetFile {
            name: "field.mesh",
            bytes: include_bytes!("../assets/field.mesh"),
        },
        AssetFile {
            name: "fishery.mesh",
            bytes: include_bytes!("../assets/fishery.mesh"),
        },
        AssetFile {
            name: "garden.mesh",
            bytes: include_bytes!("../assets/garden.mesh"),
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
            name: "hills.mesh",
            bytes: include_bytes!("../assets/hills.mesh"),
        },
        AssetFile {
            name: "inn.mesh",
            bytes: include_bytes!("../assets/inn.mesh"),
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
            name: "orchard.mesh",
            bytes: include_bytes!("../assets/orchard.mesh"),
        },
        AssetFile {
            name: "page.mesh",
            bytes: include_bytes!("../assets/page.mesh"),
        },
        AssetFile {
            name: "people.mesh",
            bytes: include_bytes!("../assets/people.mesh"),
        },
        AssetFile {
            name: "quarry.mesh",
            bytes: include_bytes!("../assets/quarry.mesh"),
        },
        AssetFile {
            name: "river.wav",
            bytes: include_bytes!("../assets/river.wav"),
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
            name: "smithy.mesh",
            bytes: include_bytes!("../assets/smithy.mesh"),
        },
        AssetFile {
            name: "sounds.toml",
            bytes: include_bytes!("../assets/sounds.toml"),
        },
        AssetFile {
            name: "square.mesh",
            bytes: include_bytes!("../assets/square.mesh"),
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
            name: "tune_day.wav",
            bytes: include_bytes!("../assets/tune_day.wav"),
        },
        AssetFile {
            name: "tune_town.wav",
            bytes: include_bytes!("../assets/tune_town.wav"),
        },
        AssetFile {
            name: "watermill.mesh",
            bytes: include_bytes!("../assets/watermill.mesh"),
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
            name: save::name_of(seed),
            unkept: 0,
            page: Page::default(),
            beat: 0,
            view: View {
                at: vec2(0.0, 0.0),
                around: 0.07,
                zoom: 0.55,
            },
            town,
            people: People::new(seed),
            build: Build::default(),
            pace: 1,
            stopped: false,
            prev: Input::NONE,
        }
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        let tuning = &self.tuning;
        let before = events.len();
        // The pointer is on the frame the player saw, drawn before the view moves.
        let hover = input.pointer.and_then(|pixel| self.view.ground_at(tuning, pixel));
        let eye = self.view.camera(tuning).from;
        // What removes looks past the homes, which it does not take.
        let taking = self.build.tool == Some(build::Tool::TakeUp);
        let over = hover.and_then(|to| self.town.seen(eye, to, taking));
        // A road that waits for its bend has the whole of the canvas, and is laid by the
        // click that is over the paces too.
        let bending = self.build.draft.as_ref().is_some_and(|draft| draft.end.is_some());
        let on = (self.name.as_str(), &mut self.town, tuning);
        self.build.step(input, &self.prev, (hover, over), on, events);
        let times = PACES[self.pace_now()];
        if times == 0 {
            // What is built while time stands is seen and told of, though nobody comes to it.
            self.town.build_up(&self.tuning);
            if self.town.share == 0 || events.len() > before {
                self.town.renew(&self.tuning);
            }
            self.people.mend_for(&self.town, &events[before..]);
        }
        let mut told = before;
        let news = self.town.news;
        for _ in 0..times {
            self.town.step(&self.tuning, &mut self.rng, events);
            self.people.step(&self.town, &self.tuning, &events[told..]);
            told = events.len();
        }
        // It is read as slowly however fast time goes.
        if times > 1 && self.town.news < news {
            self.town.news += (news - self.town.news) * (times - 1) / times;
        }
        self.page.step(&self.town, events);
        self.beat = self.beat.wrapping_add(1);
        let rings = self.beat.is_multiple_of(HOUR) && self.town.placed(Building::Chapel) > 0;
        if rings {
            events.push(Event::Bell);
        }
        if self.beat % BIRD == BIRD / 2 && view::chance(self.beat / BIRD, 91) < 0.6 {
            events.push(Event::Bird);
        }
        self.unkept += 1;
        if self.unkept >= KEEP {
            self.unkept = 0;
            events.push(Event::Kept);
        }
        let pressed = input.newly_pressed(&self.prev);
        if pressed.held(PAUSE) {
            self.stopped = !self.stopped;
        }
        if pressed.held(FASTER) {
            self.set_pace(self.pace_now() % (PACES.len() - 1) + 1);
        }
        if pressed.mouse_left
            && !bending
            && let Some(pace) = input.pointer.and_then(menu::pace_at)
        {
            self.set_pace(pace);
        }
        self.prev = *input;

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

    fn saves(event: &Event) -> bool {
        matches!(event, Event::Kept)
    }

    fn save(&self) -> Option<Save> {
        Some(Save::of(&Kept {
            name: self.name.clone(),
            town: self.town.clone(),
            view: self.view.clone(),
            rng: self.rng.clone(),
            pace: self.pace,
            page: self.page.clone(),
        }))
    }

    fn load(seed: u64, tuning: Tuning, save: &Save) -> Result<Self, String> {
        let kept: Kept = save.read()?;
        let mut world = World {
            rng: kept.rng,
            name: kept.name,
            view: kept.view,
            town: kept.town,
            page: kept.page,
            pace: kept.pace.clamp(1, PACES.len() as u8 - 1),
            ..World::new(seed, tuning)
        };
        world.check_invariants()?;
        world.town.purse.rate = world.town.rate_now(&world.tuning);
        // Its people are out already.
        world.people.fill(&world.town, &world.tuning, OUT);
        Ok(world)
    }

    fn sound(event: &Event) -> Option<&'static str> {
        heard::of(event)
    }

    fn voices(&self, _seat: u32, voices: &mut Voices) {
        heard::voices(self, voices);
    }

    const MUSIC: &'static [&'static str] = &["tune_day", "tune_town"];

    const ACHIEVEMENTS: &'static [Achievement] = &[
        Achievement::of("village", "A Village", "Have 30 families"),
        Achievement::of("harvest", "The Harvest", "Sow a hundred squares of field"),
        Achievement::of("bridge", "The Bridge", "Lay a road over the river"),
        Achievement::of("chapel", "The Chapel", "Build a chapel"),
        Achievement::of("town", "A Town", "Have 80 families"),
        Achievement::of("guildhall", "The Guildhall", "Build a guildhall"),
        Achievement::of("border", "The Whole Page", "Have the border painted all round"),
    ];

    fn achievements(&self, _seat: u32, earned: &mut Earned) {
        for (name, deed) in ["village", "harvest", "bridge", "chapel", "town", "guildhall"].into_iter().zip([
            Deed::Village,
            Deed::Harvest,
            Deed::Bridge,
            Deed::Chapel,
            Deed::Town,
            Deed::Guildhall,
        ]) {
            earned.when(name, self.page.has(deed));
        }
        earned.when("border", self.page.painted >= 1.0);
    }

    fn summary(&self) -> Option<String> {
        let rank = self.town.rank.name().to_lowercase();
        Some(format!("{}, {rank} of {}", self.name, self.town.count().families))
    }

    fn draw(&self, d: &mut DrawList) {
        view::draw(self, d);
    }

    fn draw_menu(&self, _seat: u32, menu: &MenuView, d: &mut DrawList) {
        esc_menu::draw(self, menu, d);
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
