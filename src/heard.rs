//! What is heard: the sound of each event, and what goes on as long as the view is by it.

use engine::prelude::*;

use crate::homes::Kind;
use crate::river::WATER;
use crate::{Event, World};

/// How long each tune is, in steps, and the quiet after it.
const TUNES: [(&str, u32); 2] = [("tune_day", TUNE_DAY), ("tune_town", TUNE_TOWN)];
const TUNE_DAY: u32 = 4348;
const TUNE_TOWN: u32 = 4523;
const QUIET: u32 = 50 * 60;

pub fn of(event: &Event) -> Option<&'static str> {
    Some(match event {
        Event::RoadLaid { .. } => "road_laid",
        Event::RoadRefused { .. } | Event::NotPlaced { .. } => "refused",
        Event::RoadTakenUp { .. } | Event::FieldGone { .. } => "taken_up",
        Event::HouseBegun { .. } => "house_begun",
        Event::HouseGone { .. } => "house_gone",
        Event::HouseRaised { .. } => "house_raised",
        Event::TownGrew { .. } => "town_grew",
        Event::Painted { .. } => "earned",
        Event::FamilyCame { .. } => "family_came",
        Event::FamilyLeft { .. } => "family_left",
        Event::Placed { .. } => "placed",
        Event::FieldSown { .. } => "field_sown",
        Event::ToolTaken => "tool_taken",
        Event::LeafTurned => "tab",
        Event::Bell => "chapel_bell",
        Event::Bird => "birds",
        Event::Kept => return None,
    })
}

/// How near something `far` from the middle of the view is heard, from 0 to 1.
fn near(far: f32, reach: f32) -> f32 {
    let share = (1.0 - far / reach).clamp(0.0, 1.0);
    share * share
}

pub fn voices(world: &World, voices: &mut Voices) {
    let (at, town) = (world.view.at, &world.town);
    // From high up everything is faint, but for the wind.
    let low = 1.0 - 0.7 * world.view.zoom;
    voices.play("breeze").level(0.25 + 0.3 * world.view.zoom);
    let river = near((town.river.off(at) - WATER / 2.0).max(0.0), 1300.0) * low;
    if river > 0.02 {
        voices.play("river").level(0.6 * river);
    }
    // Only the one that is nearest creaks.
    let mills = town.houses.iter().filter(|house| matches!(house.kind, Kind::Windmill | Kind::Watermill));
    let mill = mills.fold(0.0, |most: f32, house| most.max(near(house.at.distance(at), 750.0))) * low;
    if mill > 0.02 {
        voices.play("mill").level(0.5 * mill);
    }
    // One tune, some quiet, and the other.
    let mut beat = world.beat % TUNES.iter().map(|(_, long)| long + QUIET).sum::<u32>();
    for (name, long) in TUNES {
        if beat < long {
            voices.play(name).level(0.55).since(u64::from(beat));
            break;
        }
        if beat < long + QUIET {
            break;
        }
        beat -= long + QUIET;
    }
}
