//! The build menu and the mouse: what a press, a drag, a click and each key do, all
//! through scripts of input, as a player would.

use engine::prelude::*;
use inkstead::build::{Tab, Tool};
use inkstead::needs::Building;
use inkstead::roads::{Refusal, RoadSize};
use inkstead::homes::Kind;
use inkstead::site::Unfit;
use inkstead::town::{GROWING, House};
use inkstead::{CANVAS, Event, PACES, World, ledger, menu};

use crate::roads::flat;

/// What takes a tool, as a player would: its tab, and the key of its card.
fn taking(tool: Tool) -> String {
    let Some((tab, place)) = tool.place() else {
        return "remove".to_string();
    };
    let turns = Tab::ALL.iter().position(|&other| other == tab).expect("a tab");
    format!("{}card_{}", "next_tab wait ".repeat(turns), place + 1)
}

/// A script in which a tool is taken by its name, `well` or `high_street`.
fn play(script: &str) -> (World, Vec<Event>) {
    let named = |word: &str| {
        Tool::all().find(|tool| tool.title().to_lowercase().replace([' ', '\''], "_") == word).map(taking)
    };
    let words = script.split_whitespace().map(|word| {
        let (name, rest) = word.split_once(':').map_or((word, String::new()), |(name, rest)| (name, format!(":{rest}")));
        named(name).map_or(word.to_string(), |keys| keys + &rest)
    });
    let script = &words.collect::<Vec<_>>().join(" ");
    let script = Script::parse_for::<World>(script).unwrap_or_else(|error| panic!("{script}: {error:?}"));
    let run = Run::<World>::new(1, flat(), script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    let events = runner.events().iter().map(|event| event.event.clone()).collect();
    (runner.into_state(), events)
}

/// The pixel a place on the ground is drawn at as the game begins.
fn at(x: f32, y: f32) -> String {
    let (world, _) = play("wait:1");
    let camera = world.view.camera(&world.tuning);
    let on = camera.project(vec3(x, y, 0.0), CANVAS).expect("it is before the camera");
    let (x, y) = (on.x.floor() as i32, on.y.floor() as i32);
    assert!(!menu::covers((x, y)) && x > 0 && y > 0 && x < CANVAS.0 as i32, "{x},{y}");
    format!("{x},{y}")
}

fn on_card(tool: Tool) -> String {
    let middle = menu::card_of(tool).center();
    format!("{},{}", middle.x as i32, middle.y as i32)
}

fn laid(events: &[Event]) -> Vec<RoadSize> {
    let size = |event: &Event| match event {
        Event::RoadLaid { size, .. } => Some(*size),
        _ => None,
    };
    events.iter().filter_map(size).collect()
}

#[test]
fn the_ground_under_a_pixel_is_drawn_at_that_pixel() {
    for script in ["wait:1", "zoom_in:200", "zoom_out+turn_left:200", "zoom_out+left:400"] {
        let (world, _) = play(script);
        let camera = world.view.camera(&world.tuning);
        for pixel in [(0, 0), (639, 0), (320, 180), (17, 300), (639, 359)] {
            let ground = world.view.ground_at(&world.tuning, pixel).expect("it looks down");
            let back = camera.project(ground.at_height(0.0), CANVAS).expect("before the camera");
            let far = back.distance(vec2(pixel.0 as f32 + 0.5, pixel.1 as f32 + 0.5));
            assert!(far < 0.02, "{script}, {pixel:?}: {far} pixels off");
        }
    }
}

#[test]
fn a_card_and_its_key_take_a_tool_and_put_it_away() {
    for tool in Tool::all() {
        let ear = tool.place().map_or(String::new(), |(tab, _)| {
            let middle = menu::ear(tab).center();
            format!("mouse_left@{},{}:3 wait:2 ", middle.x as i32, middle.y as i32)
        });
        let click = format!("mouse_left@{}:3", on_card(tool));
        assert_eq!(play(&format!("{ear}{click}")).0.build.tool, Some(tool));
        assert_eq!(play(&format!("{ear}{click} wait:2 {click}")).0.build.tool, None);
        let keys = taking(tool);
        assert_eq!(play(&format!("{keys}:5")).0.build.tool, Some(tool));
        let last = keys.split(' ').next_back().expect("a key");
        assert_eq!(play(&format!("{keys} wait {last}")).0.build.tool, None);
        assert_eq!(play(&format!("{ear}{click} wait:2 mouse_right:2")).0.build.tool, None);
    }
    // From one card to another, and the panel between them is not the ground.
    let two = format!("mouse_left@{} wait mouse_left@{}", on_card(Tool::Road(RoadSize::Path)), on_card(Tool::Road(RoadSize::Street)));
    assert_eq!(play(&two).0.build.tool, Some(Tool::Road(RoadSize::Street)));
}

#[test]
fn a_drag_lays_a_road_of_the_size_taken() {
    let (from, to) = (at(-300.0, 220.0), at(-300.0, -600.0));
    for size in RoadSize::ALL {
        let script = format!(
            "mouse_left@{} wait mouse_left@{from}:3 mouse_left@320,100:3 mouse_left@{to}:3 wait@{to}:2",
            on_card(Tool::Road(size)),
        );
        let (world, events) = play(&script);
        assert_eq!(laid(&events), [size], "{events:?}");
        let road = world.town.roads.last().expect("the road");
        assert_eq!((road.size, road.width), (size, world.tuning.road(size).width));
        // It went over the lane, which is in two pieces, as it is itself.
        assert_eq!(world.town.roads.len(), 4);
        assert_eq!((&world.build.draft, world.build.tool), (&None, Some(Tool::Road(size))));
    }
}

#[test]
fn clicks_lay_a_road_with_corners() {
    let (a, b, c) = (at(700.0, 300.0), at(700.0, -300.0), at(300.0, -700.0));
    let clicks = format!("lane wait@{a} mouse_left@{a}:2 wait@{a}:9 wait@{b}:9 mouse_left@{b}:2 wait@{b}:9 mouse_left@{c}:2 wait@{c}:4");
    let (world, events) = play(&clicks);
    assert_eq!(laid(&events).len(), 2, "{events:?}");
    let roads = &world.town.roads;
    assert_eq!(roads[roads.len() - 2].to, roads[roads.len() - 1].from);
    assert!(world.build.draft.is_some());

    // The right button ends the line and keeps the tool, and again puts it away.
    let (world, _) = play(&format!("{clicks} mouse_right@{c}"));
    assert_eq!((&world.build.draft, world.build.tool), (&None, Some(Tool::Road(RoadSize::Lane))));
    let (world, _) = play(&format!("{clicks} mouse_right@{c} wait mouse_right@{c}"));
    assert_eq!(world.build.tool, None);
}

#[test]
fn nothing_is_laid_with_no_tool_or_from_the_menu_or_let_go_on_it() {
    let (from, to, card) = (at(-200.0, -450.0), at(300.0, -750.0), on_card(Tool::Road(RoadSize::Lane)));
    let (_, events) = play(&format!("lane wait mouse_left@{from}:3 mouse_left@{to}:3 wait@{to}"));
    assert_eq!(laid(&events).len(), 1, "there it could be laid: {events:?}");
    for script in [
        format!("mouse_left@{from}:3 mouse_left@{to}:3 wait@{to}"),
        format!("lane mouse_left@{card}:3 wait@{card} mouse_left@{to}:3 wait@{to}"),
        format!("lane wait mouse_left@{from}:3 mouse_left@{card}:3 wait@{card}:3"),
        format!("lane wait mouse_left@{from}:3 mouse_left@{to}:3 mouse_left+mouse_right@{to} wait@{to}"),
    ] {
        let (world, events) = play(&script);
        assert_eq!((laid(&events).len(), world.town.roads.len()), (0, 1), "{script}");
        assert_eq!(world.build.draft, None, "{script}");
    }
}

#[test]
fn a_road_that_is_refused_is_not_laid_and_says_why() {
    let (from, to) = (at(-400.0, 0.0), at(400.0, 0.0));
    let (world, events) = play(&format!("lane wait mouse_left@{from}:3 mouse_left@{to}:3 wait@{to}:3"));
    assert!(events.contains(&Event::RoadRefused { why: Refusal::Sharp }), "{events:?}");
    assert_eq!(world.town.roads.len(), 1);
    assert!(world.build.refused.is_some());
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("slip").count() > 0);
}

#[test]
fn a_click_removes_a_road_and_the_houses_only_it_had() {
    // The lane shows between its two rows, and past its end.
    let end = at(545.0, 0.0);
    let (world, events) = play(&format!("remove wait@{end} mouse_left@{end}"));
    assert_eq!((world.town.roads.len(), world.town.houses.len()), (0, 0));
    assert!(matches!(events[..], [.., Event::RoadTakenUp { .. }]), "{events:?}");
}

/// A 2D command that does not scale would have the window show the menu enlarged from
/// the canvas, and blurred, with no error.
#[test]
fn the_menu_is_drawn_at_the_size_of_the_window() {
    let (from, to) = (at(-300.0, 220.0), at(-300.0, -600.0));
    for script in ["wait:2", "remove:2", &format!("lane wait mouse_left@{from}:3 mouse_left@{to}:3")] {
        let (world, _) = play(script);
        let mut list = DrawList::new();
        world.draw(&mut list);
        world.draw_cursor(0, Some((200, 200)), &mut list);
        assert!(list.scaled(12).is_some(), "{script}");
    }
}

/// The view moved under a pointer that was still, and the road was taken for a click.
#[test]
fn a_road_drawn_by_moving_the_view_is_laid_as_the_button_is_let_go() {
    let from = at(-300.0, 220.0);
    let script = format!("lane wait@{from} mouse_left@{from}:3 mouse_left+up@{from}:40 mouse_left@{from}:3 wait@{from}:3");
    let (world, events) = play(&script);
    assert_eq!(laid(&events).len(), 1, "{events:?}");
    assert_eq!(world.build.draft, None);
    // And with nothing moved it is a click.
    let (world, events) = play(&format!("lane wait@{from} mouse_left@{from}:30 wait@{from}:3"));
    assert!(laid(&events).is_empty() && world.build.draft.is_some_and(|draft| draft.by_clicks));
}

/// As after the engine's own menu, which has the button let go somewhere else.
#[test]
fn a_road_ends_where_it_was_last_shown() {
    let (from, to, away) = (at(-300.0, 220.0), at(-300.0, -600.0), at(500.0, 100.0));
    let script = format!("lane wait@{from} mouse_left@{from}:2 mouse_left@{to}:8 wait@{away}:2");
    let (world, events) = play(&script);
    assert_eq!(laid(&events).len(), 1, "{events:?}");
    let ends = world.town.roads.iter().flat_map(|road| [road.from, road.to]);
    let near = |place: Vec2| ends.clone().any(|end| end.distance(place) < 40.0);
    assert!(near(vec2(-300.0, -600.0)) && !near(vec2(500.0, 100.0)));
}

#[test]
fn a_refusal_is_told_and_then_gone() {
    let from = at(-300.0, 220.0);
    let twice = format!("lane wait@{from} mouse_left@{from}:3 wait@{from}:5 mouse_left@{from}:3 wait@{from}:3");
    let slips = |world: &World| {
        let mut list = DrawList::new();
        world.draw(&mut list);
        list.tagged("slip").count()
    };
    let (world, events) = play(&twice);
    assert!(events.contains(&Event::RoadRefused { why: Refusal::Short }));
    assert!(slips(&world) > 0);
    let (world, _) = play(&format!("{twice} mouse_right@{from}:2 wait@{from}:3"));
    assert_eq!((world.build.refused, slips(&world)), (None, 0));

    // On the green, and past where a road can go.
    let edge = "lane zoom_out:200 wait@551,53 mouse_left@551,53:3 wait@551,53:2";
    let (world, events) = play(edge);
    assert!(events.contains(&Event::RoadRefused { why: Refusal::OffTheGreen }));
    assert!(slips(&world) > 0);
}

fn on_curve() -> String {
    let middle = menu::curve_card().center();
    format!("{},{}", middle.x as i32, middle.y as i32)
}

/// The ends as a straight road is drawn, and then the mouse bends it and a click lays it.
#[test]
fn a_curved_road_is_drawn_then_bent_then_laid() {
    let (from, to, aside) = (at(-300.0, 220.0), at(-300.0, -600.0), at(-150.0, -600.0));
    let begun = format!("lane wait mouse_left@{}:2 wait:2", on_curve());
    let drag = format!("mouse_left@{from}:3 mouse_left@320,100:3 mouse_left@{to}:3 wait@{to}:3");
    let clicks = format!("mouse_left@{from}:2 wait@{to}:3 mouse_left@{to}:2 wait@{to}:3");
    for (ends, goes_on) in [(&drag, false), (&clicks, true)] {
        // Set, and nothing laid yet.
        let (world, events) = play(&format!("{begun} {ends} wait@{aside}:3"));
        assert!(world.build.curved && laid(&events).is_empty(), "{events:?}");
        let plan = world.build.plan(&world.town, &world.tuning).expect("it is bent");
        assert!(!plan.curve.is_straight());
        assert_eq!(plan.refusal, None);

        let script = format!("{begun} {ends} wait@{aside}:3 mouse_left@{aside}:2 wait@{aside}:3");
        let (world, events) = play(&script);
        assert_eq!(laid(&events), [RoadSize::Lane], "{events:?}");
        let roads = &world.town.roads;
        assert!(roads.iter().any(|road| !road.curve().is_straight()), "{roads:?}");
        // By clicks, the next one begins there.
        assert_eq!(world.build.draft.is_some(), goes_on);

        // The right button gives it up, and the tool is still taken.
        let (world, events) = play(&format!("{begun} {ends} mouse_right@{aside}:2 wait:2"));
        assert!(laid_none(&events) && world.build.draft.is_none());
        assert_eq!(world.build.tool, Some(Tool::Road(RoadSize::Lane)));
        // So does going back to straight roads.
        let (world, events) = play(&format!("{begun} {ends} curved:2 wait:2"));
        assert!(laid_none(&events) && world.build.draft.is_none() && !world.build.curved);
    }
}

/// Bent toward the foot of the page, the road goes on bending over the menu, and a
/// click there lays it and takes no card.
#[test]
fn a_road_is_bent_over_the_menu() {
    let (from, to, low) = ("230,240", "410,240", "410,300");
    assert!(menu::covers((410, 300)));
    let begun = format!("lane wait mouse_left@{}:2 wait:2", on_curve());
    let ends = format!("mouse_left@{from}:3 mouse_left@320,100:3 mouse_left@{to}:3 wait@{to}:3");
    let (world, _) = play(&format!("{begun} {ends} wait@{low}:3"));
    let plan = world.build.plan(&world.town, &world.tuning).expect("it is still drawn");
    assert!(!plan.curve.is_straight());
    let (world, events) = play(&format!("{begun} {ends} wait@{low}:3 mouse_left@{low}:2 wait@{low}:3"));
    assert_eq!(world.build.tool, Some(Tool::Road(RoadSize::Lane)));
    assert!(events.iter().any(|event| matches!(event, Event::RoadLaid { .. } | Event::RoadRefused { .. })));
}

/// While the end of a curved road is placed, only what no bend can mend is told.
#[test]
fn a_curved_road_is_not_refused_for_its_chord() {
    // Along the lane, from its end: straight, it is too sharp a corner.
    let (from, to) = (at(540.0, 0.0), at(-100.0, 250.0));
    let drawn = format!("mouse_left@{from}:3 mouse_left@320,100:3 mouse_left@{to}:3");
    let refusal = |script: &str| {
        let world = play(script).0;
        world.build.plan(&world.town, &world.tuning).expect("it is drawn").refusal
    };
    assert_eq!(refusal(&format!("lane wait {drawn}")), Some(Refusal::Sharp));
    assert_eq!(refusal(&format!("lane wait mouse_left@{}:2 wait:2 {drawn}", on_curve())), None);
}

fn laid_none(events: &[Event]) -> bool {
    laid(events).is_empty()
}

fn tagged(world: &World, tag: &'static str) -> usize {
    let mut list = DrawList::new();
    world.draw(&mut list);
    list.tagged(tag).count()
}

#[test]
fn a_well_is_placed_by_a_click_and_removed_by_another() {
    let spot = at(-40.0, 95.0);
    let (world, events) = play(&format!("well wait@{spot}:2 mouse_left@{spot}:2 wait@{spot}:60"));
    let placed = |event: &Event| matches!(event, Event::Placed { building: Building::Well, .. });
    assert_eq!(events.iter().filter(|event| placed(event)).count(), 1, "{events:?}");
    assert_eq!(world.town.placed(Building::Well), 1);
    // It is still in hand, and another does not go on the first.
    assert_eq!(world.build.tool, Some(Tool::Place(Building::Well)));
    let script = format!("well wait@{spot}:2 mouse_left@{spot}:2 wait@{spot}:9 mouse_left@{spot}:2 wait@{spot}:2");
    let (world, events) = play(&script);
    assert!(events.contains(&Event::NotPlaced { why: Unfit::Taken }), "{events:?}");
    assert_eq!(world.town.placed(Building::Well), 1);

    let (world, _) = play(&format!("{script} remove wait@{spot}:2 mouse_left@{spot}:2"));
    assert_eq!((world.town.placed(Building::Well), world.town.roads.len()), (0, 1));
}

#[test]
fn a_building_not_earned_is_refused() {
    let spot = at(-40.0, 95.0);
    let (world, events) = play(&format!("chapel wait@{spot}:2 mouse_left@{spot}:2 wait@{spot}:2"));
    assert!(events.contains(&Event::NotPlaced { why: Unfit::NotEarned }), "{events:?}");
    assert!(world.build.unfit.is_some() && world.town.placed(Building::Chapel) == 0);
}

/// A drop over every house while there is no water, and none once it comes.
#[test]
fn the_page_marks_the_houses_that_lack_water() {
    let (world, _) = play("wait:2");
    let homes = world.town.houses.len();
    assert_eq!(tagged(&world, "mark"), homes * 2, "a round of paper and its rim each");
    assert!(tagged(&world, "ledger") > 0 && tagged(&world, "advice") > 0);
    let spot = at(-40.0, 95.0);
    let (world, _) = play(&format!("well wait@{spot}:2 mouse_left@{spot}:2 wait@{spot}:400 mouse_right@{spot} wait:2"));
    assert_eq!(tagged(&world, "mark"), 0);
}

/// What is pointed at is what is seen there, not the ground behind it.
#[test]
fn a_roof_is_the_building_it_is_on() {
    let mut world = World::new(1, flat());
    world.town.houses.clear();
    let house = |id, kind: Kind, at| House { age: GROWING, ..House::new(id, kind, at) };
    world.town.houses.push(house(900, Kind::Guildhall, vec2(0.0, 300.0)));
    world.town.houses.push(house(901, Kind::Windmill, vec2(-700.0, 300.0)));
    let camera = world.view.camera(&world.tuning);
    let on = |place: Vec3| {
        let pixel = camera.project(place, CANVAS).expect("it is in view");
        let ground = world.view.ground_at(&world.tuning, (pixel.x as i32, pixel.y as i32)).expect("the green");
        world.town.seen(camera.from, ground, false)
    };
    for high in [2.0, 150.0, 280.0, 400.0] {
        assert_eq!(on(vec3(0.0, 300.0, high)), Some(900), "{high} up the guildhall");
    }
    assert_eq!(on(vec3(-700.0, 450.0, 250.0)), Some(901));
    assert_eq!(on(vec3(300.0, 300.0, 0.0)), None);
    // Over its field, which is low.
    assert_eq!(on(vec3(-700.0, 180.0, 300.0)), None);
}

/// A tall building under the pointer keeps the road behind it.
#[test]
fn a_click_on_a_building_removes_it_and_not_the_road_behind() {
    let mut world = World::new(1, flat());
    let hall = House { age: GROWING, ..House::new(900, Kind::Guildhall, vec2(0.0, 250.0)) };
    world.town.houses = vec![hall];
    let camera = world.view.camera(&world.tuning);
    let pixel = camera.project(vec3(0.0, 250.0, 330.0), CANVAS).expect("its roof is in view");
    let ground = world.view.ground_at(&world.tuning, (pixel.x as i32, pixel.y as i32));
    world.build.tool = Some(Tool::TakeUp);
    let input = Input { pointer: Some((pixel.x as i32, pixel.y as i32)), mouse_left: true, ..Input::NONE };
    let mut events = Vec::new();
    world.step(&input, &mut events);
    assert_eq!(events.iter().filter(|event| matches!(event, Event::RoadTakenUp { .. })).count(), 0, "{ground:?}");
    assert!(events.contains(&Event::HouseGone { id: 900 }), "{events:?}");
}

/// The panel in the corner is no ground, and neither is the line under it.
#[test]
fn a_click_on_what_is_told_does_nothing_to_the_town() {
    let (world, _) = play("wait:1");
    for at in ["20,14", "60,14", "30,33"] {
        for tool in ["well", "remove", "lane"] {
            let (after, events) = play(&format!("{tool} mouse_left@{at}:2 wait@{at}:2"));
            assert!(after.build.hover.is_none(), "{tool} at {at}");
            assert_eq!(after.town.houses.len(), world.town.houses.len(), "{events:?}");
        }
    }
}

/// What goes is told by its name.
#[test]
fn what_will_go_is_named() {
    let house = |kind: Kind| House::new(1, kind, Vec2::ZERO);
    let told = |kinds: &[Kind]| ledger::will_go(kinds.iter().map(|&kind| house(kind)).collect::<Vec<_>>().iter(), 0);
    assert_eq!(told(&[]), None);
    assert_eq!(told(&[Kind::Cottage]).as_deref(), Some("a house will go"));
    assert_eq!(told(&[Kind::Well]).as_deref(), Some("a well will go"));
    let all = [Kind::Cottage, Kind::Well, Kind::Barn, Kind::Guildhall, Kind::Well];
    assert_eq!(told(&all).as_deref(), Some("2 wells, a guildhall and 2 houses will go"));
}

/// A building just placed is not covered by the refusal of a second one there.
#[test]
fn a_building_just_placed_is_shown_as_it_is() {
    let spot = at(-40.0, 95.0);
    let placed = format!("well wait@{spot}:2 mouse_left@{spot}:2 wait@{spot}:9");
    let shown = |script: &str| {
        let (world, _) = play(script);
        world.build.shown_site(&world.town, &world.tuning).is_some()
    };
    assert!(!shown(&placed));
    let away = at(160.0, 95.0);
    assert!(shown(&format!("{placed} wait@{away}:2")));
}

/// Every word about a house and a building, at the least once and none too long.
#[test]
fn what_is_under_the_pointer_is_told() {
    let spot = at(-40.0, 95.0);
    let (world, _) = play(&format!("well wait@{spot}:2 mouse_left@{spot}:2 wait@{spot}:90 mouse_right@{spot} wait@{spot}:3"));
    let house = ledger::looked_at(&world).expect("the well is under the pointer");
    assert!(ledger::about(house, &world).starts_with("Well: water for "), "{}", ledger::about(house, &world));
    assert!(tagged(&world, "slip") > 0);
    for house in &world.town.houses {
        let words = ledger::about(house, &world);
        assert!(!words.is_empty() && words_width(&words, 11.0) < 300.0, "{words}");
    }
}

#[test]
fn time_stops_and_goes_faster() {
    let wind = |script: &str| play(script).0.town.wind;
    let as_it_is = wind("wait:60");
    assert_eq!(wind("wait:10 pause wait:49"), wind("wait:11"));
    assert!((wind("faster wait:59") - (2.0 * as_it_is - 0.011)).abs() < 1e-3);
    // Round to the first again, past the fastest, and on from a stop.
    assert_eq!(play("faster wait faster wait faster").0.pace_now(), 1);
    assert_eq!(play("pause wait faster").0.pace_now(), 1);
    assert_eq!(play("faster wait pause wait pause").0.pace_now(), 2);
    for pace in 0..PACES.len() {
        let middle = menu::pace_card(pace).center();
        let (world, _) = play(&format!("mouse_left@{},{}:2 wait:2", middle.x as i32, middle.y as i32));
        assert_eq!(world.pace_now(), pace);
    }
    // What is built while it stands is seen, and nobody comes yet.
    let spot = at(-40.0, 95.0);
    let (world, events) = play(&format!("pause wait well wait@{spot}:2 mouse_left@{spot}:2 wait@{spot}:400"));
    let well = world.town.houses.iter().find(|house| house.kind == Kind::Well).expect("placed");
    assert_eq!(well.age, GROWING);
    assert!(!events.iter().any(|event| matches!(event, Event::HouseBegun { .. } | Event::FamilyCame { .. })));
}
