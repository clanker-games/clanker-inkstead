//! The menu Esc opens, a leaf of the book (the engine's A201).

use engine::prelude::*;
use inkstead::purse::Purse;
use inkstead::{Tuning, World, esc_menu};

use crate::people::town;

fn drawn(world: &World, view: &MenuView) -> DrawList {
    let mut d = DrawList::new();
    world.draw_menu(0, view, &mut d);
    d.check_vectors().unwrap();
    // It is drawn at the window's own size, which one command that does not scale undoes.
    assert!(d.scaled(12).is_some());
    d
}

/// The box round each letter: every polygon but the border's and the beasts'.
fn letters(d: &DrawList) -> Vec<Rect> {
    (d.commands().iter())
        .filter(|command| command.tag.is_none())
        .filter_map(|command| {
            let Op::Polygon { points, .. } = &command.op else { return None };
            let (mut least, mut most) = (points[0], points[0]);
            for at in points {
                least = vec2(least.x.min(at.x), least.y.min(at.y));
                most = vec2(most.x.max(at.x), most.y.max(at.y));
            }
            Some(Rect::new(least.x, least.y, most.x - least.x, most.y - least.y))
        })
        .collect()
}

fn count(words: &str) -> usize {
    words.chars().filter(|letter| *letter != ' ').count()
}

#[test]
fn every_word_is_whole_and_in_its_place_with_any_number_of_rows() {
    let world = World::new(1, Tuning::default());
    let rows = World::MENU.rows.unwrap();
    for many in 1..=8 {
        for title in ["Paused", "Settings", "Waiting for Bartholomew, who may have left"] {
            let all = (0..many).map(|row| match row {
                1 => ("Effects".to_string(), Some("100%".to_string())),
                _ => ("Quit to title".to_string(), None),
            });
            let said = "Unsaved play is lost";
            let view = menu_view(&rows, title, all.collect(), many - 1, Some((said.to_string(), true)));
            let seen = letters(&drawn(&world, &view));
            for letter in &seen {
                let on = esc_menu::INSIDE.contains_rect(*letter) || esc_menu::PURSE.contains_rect(*letter);
                assert!(on, "{many} rows, {title}: a letter is at {letter:?}");
            }
            let mut in_rows = 0;
            for row in &view.rows {
                let [x, y, w, h] = row.at;
                let row_is = Rect::new(x, y, w, h);
                let within = seen.iter().filter(|letter| row_is.contains_rect(**letter)).count();
                let value = row.value.as_ref().map_or(0, |value| count(value) + 2);
                assert_eq!(within, count(&row.words) + value, "{many} rows, {title}: {}", row.words);
                assert_eq!(within, seen.iter().filter(|letter| row_is.overlaps(**letter)).count());
                in_rows += within;
            }
            let [heading, under] = esc_menu::heading(&world, title);
            let [gold, rate] = esc_menu::purse(&world).unwrap();
            let others = [&heading, &under, said, "Gold", &gold, "a minute", &rate];
            let others: usize = others.into_iter().map(count).sum();
            assert_eq!(seen.len() - in_rows, others, "{many} rows, {title}");
        }
    }
}

#[test]
fn it_tells_the_town_as_it_is_and_what_the_menu_is_called() {
    let mut world = town(1, 30.0);
    let families = world.town.count().families;
    assert!(families > 1);
    world.name = "Thornwick".to_string();
    let of = format!("a hamlet of {families} families");
    assert_eq!(esc_menu::heading(&world, "Paused"), ["Thornwick".to_string(), format!("{of}, paused")]);
    assert_eq!(esc_menu::heading(&world, "Settings"), ["Settings".to_string(), format!("Thornwick, {of}")]);

    world.town.purse = Purse { gold: 312, rate: 1840, part: 0 };
    world.tuning.money = true;
    assert_eq!(esc_menu::purse(&world), Some(["312".to_string(), "+18".to_string()]));
    // Where nothing costs gold there is no purse.
    world.tuning.money = false;
    assert_eq!(esc_menu::purse(&world), None);
}

/// The border and the beasts are the page's own shapes: the cat's outlines cover what
/// its triangles do.
#[test]
fn the_border_and_the_beasts_are_painted_whole() {
    let world = World::new(1, Tuning::default());
    let view = menu_of(&world, 0, false).unwrap();
    let d = drawn(&world, &view);
    let assets = engine::assets::Assets::of::<World>().unwrap();
    let area = |points: &[Vec2]| {
        let next = points.iter().cycle().skip(1);
        points.iter().zip(next).map(|(a, b)| a.x * b.y - b.x * a.y).sum::<f32>() / 2.0
    };
    let meshes = inkstead::shapes::PAINTED.iter().find(|piece| piece.0 == "beast_cat").unwrap().1;
    let mut whole = 0.0;
    for mesh in meshes.iter().map(|mesh| assets.mesh(mesh).unwrap()) {
        for facet in mesh.triangles() {
            let at = facet.corners.map(|corner| vec2(mesh.corners()[corner].x, mesh.corners()[corner].y));
            whole += area(&at).abs();
        }
    }
    let seen: f32 = (d.tagged("beast_cat"))
        .map(|command| match &command.op {
            Op::Polygon { points, .. } => area(points).abs(),
            _ => 0.0,
        })
        .sum();
    let apart = (seen / (esc_menu::CAT * esc_menu::CAT) / whole - 1.0).abs();
    for name in ["bar", "corner", "vine_0", "vine_1", "vine_2", "beast_hare"] {
        assert!(d.tagged(name).next().is_some(), "no {name}");
    }
    assert!(apart < 0.01, "{seen} of {whole}");
}
