//! Writes the meshes of `assets/`: `cargo run -q --example meshes`. The houses, the
//! trees and the ground, each with its lines of ink. A mesh changed by hand is
//! written over by the next run, so change it here. Begun from the engine's example
//! `ink-lane`, of its ink toy.

// What is made is a file that is kept, and no game's state.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

mod houses;
mod kit;

use std::f64::consts::{PI, TAU};
use std::path::Path;

use houses::{KINDS, house};
use kit::*;

/// How far round a clump is before it is scaled.
const CLUMP: f64 = 22.0;

/// One round clump of a crown, its outline inked and leaves on it as curls. The
/// far one has the same bumps with fewer faces, and lines that come and go.
fn clump(tone: Paint, far: bool, curls: &[P]) -> Sheet {
    let mut out = Sheet::default();
    let (rows, around) = if far { (3, 7) } else { (6, 10) };
    let place = |i: usize, k: usize| {
        let t = i as f64 / rows as f64 * PI;
        let a = (k % around) as f64 / around as f64 * TAU;
        let r = CLUMP * (1.0 + 0.05 * t.sin() * (a * 4.0 + 1.0).sin());
        [
            t.sin() * a.cos() * r,
            t.sin() * a.sin() * r,
            t.cos() * r * 0.92,
        ]
    };
    let nib = if far { "e 2.8 part" } else { "e 2" };
    out.piece(Some(("outline", nib)), |piece| {
        for i in 0..rows {
            for k in 0..around {
                let [a, b, c, d] = [
                    place(i, k),
                    place(i, k + 1),
                    place(i + 1, k + 1),
                    place(i + 1, k),
                ];
                if i > 0 {
                    piece.tri([a, b, d], tone);
                }
                if i + 1 < rows {
                    piece.tri([b, c, d], tone);
                }
            }
        }
    });
    let size = if far { 7.5 } else { 5.5 };
    for &[a, t] in curls {
        // On the clump, with the ways round it and down it.
        let n = [t.sin() * a.cos(), t.sin() * a.sin(), t.cos()];
        let u = [-a.sin(), a.cos(), 0.0];
        let down = [t.cos() * a.cos(), t.cos() * a.sin(), -t.sin()];
        let at = |x: f64, y: f64| {
            let off = add(mul(u, x * size), mul(down, y * size));
            let v = add(mul(n, CLUMP), off);
            mul(unit(v), CLUMP * 1.07)
        };
        let curl = [
            at(-1.0, -0.4),
            at(-0.55, 0.35),
            at(0.1, 0.5),
            at(0.75, 0.2),
            at(1.0, -0.5),
        ];
        out.line(&curl, if far { "e 1.8 part" } else { "e 1.2" });
    }
    out
}

fn trees() -> String {
    let mut text = String::new();
    let near = [[0.3, 1.0], [2.4, 1.5], [4.3, 1.1]];
    let tones = ['f', 'g', 'G'].map(|key| Paint(key, 0, 0));
    for (k, tone) in tones.into_iter().enumerate() {
        write(&format!("clump_{k}"), &clump(tone, false, &near), &mut text);
        write(
            &format!("far_clump_{k}"),
            &clump(tone, true, &near[k..k + 1]),
            &mut text,
        );
    }
    // What is seen between the clumps, and the trunk.
    let mut core = clump(tones[0], true, &[]);
    core.0[0].ink = None;
    write("core", &core, &mut text);
    let mut trunk = Sheet::default();
    trunk.edged("I 1.8", |piece| {
        let rings = [
            ([0.0, 0.0], 10.0, 0.0),
            ([3.0, 0.0], 6.0, 34.0),
            ([6.0, 1.0], 5.6, 80.0),
        ];
        let at = |i: usize, k: usize| {
            let ([x, y], r, z) = rings[i];
            let a = (k % 6) as f64 / 6.0 * TAU;
            [x + r * a.cos(), y + r * a.sin(), z]
        };
        for i in 0..2 {
            for k in 0..6 {
                piece.quad(
                    [at(i, k), at(i, k + 1), at(i + 1, k + 1), at(i + 1, k)],
                    Paint('w', 0, -4),
                );
            }
        }
    });
    write("trunk", &trunk, &mut text);
    text
}

/// The green the houses stand on, what roads are made of, and the grass.
fn ground() -> String {
    let mut text = String::new();
    let mut green = Sheet::default();
    let rim: Vec<V> = (0..44)
        .map(|k| {
            let a = f64::from(k) / 44.0 * TAU;
            let r = 940.0
                * (1.0
                    + 0.035 * (a * 3.0 + 0.5).sin()
                    + 0.02 * (a * 7.0).cos()
                    + 0.012 * (a * 17.0).sin());
            // Rounder than a box and squarer than a ring.
            let square = 1.0 / (a.cos().powi(4) + a.sin().powi(4)).powf(0.25);
            [r * square * 0.9 * a.cos(), r * square * 0.9 * a.sin(), 0.0]
        })
        .collect();
    // From high up it is as wide as the least a line is.
    green.piece(Some(("outline", "f 0.25")), |piece| {
        for k in 0..rim.len() {
            piece.tri(
                [[0.0; 3], rim[k], rim[(k + 1) % rim.len()]],
                Paint('G', 0, 0),
            );
        }
    });
    write("green", &green, &mut text);

    // The end of a road, a round 100 units from its middle to its rim, in the ink
    // and in each road's color: a road's strips are blocks, in `road_view.rs`.
    for (name, key) in [
        ("end_ink", 'I'),
        ("end_path", 'M'),
        ("end_lane", 'R'),
        ("end_street", 's'),
        ("end_ghost", 'B'),
    ] {
        let mut end = Sheet::default();
        let at = |k: usize| {
            let a = k as f64 / 36.0 * TAU;
            [100.0 * a.cos(), 100.0 * a.sin(), 0.0]
        };
        end.plain(|piece| {
            piece.fan(&(0..36).map(at).collect::<Vec<V>>(), Paint(key, 0, 0));
        });
        write(name, &end, &mut text);
    }
    // What is drawn on a road, along x: a path's worn line and its pebbles, a lane's
    // ruts, and the setts of a street.
    let mut rng = Rng(5);
    let mut path = Sheet::default();
    for (x, y, l) in [(-38.0, -4.0, 34.0), (6.0, 5.0, 30.0)] {
        path.line(
            &[[x, y, 0.0], [x + l / 2.0, y + 1.6, 0.0], [x + l, y, 0.0]],
            "v 1.3 fine",
        );
    }
    for (x, y) in [(-16.0, 10.0), (22.0, -11.0), (38.0, 12.0)] {
        path.line(&[[x, y, 0.0], [x + 3.5, y - 1.5, 0.0]], "v 2.2 fine");
    }
    write("marks_path", &path, &mut text);
    let mut lane = Sheet::default();
    for (k, y) in [-24.0, 21.0, -29.0, 27.0].into_iter().enumerate() {
        let x = -54.0 + 27.0 * k as f64 + rng.range(-5.0, 5.0);
        let l = rng.range(28.0, 50.0);
        lane.line(
            &[[x, y, 0.0], [x + l / 2.0, y + 1.5, 0.0], [x + l, y, 0.0]],
            "M 1.4 fine",
        );
    }
    write("marks_lane", &lane, &mut text);
    let mut street = Sheet::default();
    for row in 0..3 {
        for column in 0..7 {
            // Some setts are worn smooth, and are not drawn.
            if rng.f() < 0.45 {
                continue;
            }
            let x = -22.0 + 21.0 * f64::from(row) + rng.range(-2.0, 2.0);
            let y = -63.0 + 21.0 * f64::from(column) + if row % 2 == 0 { 0.0 } else { 9.0 };
            let bow = rng.range(3.0, 5.0);
            street.line(
                &[[x, y - 7.5, 0.0], [x + bow, y, 0.0], [x, y + 7.5, 0.0]],
                "2 1.6 fine",
            );
        }
    }
    write("marks_street", &street, &mut text);

    let mut grass = Sheet::default();
    let mut rng = Rng(77);
    for k in 0..15 {
        let (x, y) = (rng.range(-110.0, 110.0), rng.range(-60.0, 60.0));
        for lean in [-5.0, 0.5, 6.0] {
            let tip = [
                x + lean,
                y - rng.range(2.0, 4.0),
                0.6 + rng.range(6.0, 10.0),
            ];
            grass.line(&[[x + lean * 0.3, y, 0.6], tip], "f 1.5 fine");
        }
        if k % 4 == 0 {
            let paint = [Paint('t', -6, 0), Paint('P', 0, 3), Paint('b', 0, 6)][k / 4 % 3];
            let petal = |i: usize| {
                let a = i as f64 / 6.0 * TAU;
                [x + 16.0 + 4.5 * a.cos(), y + 4.5 * a.sin(), 1.0]
            };
            grass.edged("I 1", |piece| {
                piece.fan(&(0..6).map(petal).collect::<Vec<V>>(), paint)
            });
        }
    }
    write("grass", &grass, &mut text);
    text
}

fn main() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let save = |name: &str, about: &str, text: &str| {
        let path = folder.join(name);
        let head = "# Written by `cargo run -q --example meshes`.";
        if let Err(error) = std::fs::write(&path, format!("# {about}\n{head}\n{text}")) {
            eprintln!("{}: {error}", path.display());
            std::process::exit(1);
        }
        println!(
            "{name}: {} KB, {} lines",
            text.len() / 1000,
            text.lines().count()
        );
    };
    for kind in &KINDS {
        let it = house(kind);
        let mut text = String::new();
        write(&format!("{}_base", kind.name), &it.base, &mut text);
        write(&format!("{}_skin", kind.name), &it.skin, &mut text);
        write(&format!("{}_rest", kind.name), &it.rest, &mut text);
        save(
            &format!("{}.mesh", kind.name),
            "A house, its front to +y.",
            &text,
        );
    }
    save(
        "tree.mesh",
        "Trees: clumps of leaves, near and far, and a trunk.",
        &trees(),
    );
    save(
        "ground.mesh",
        "The green, the parts of roads and some grass.",
        &ground(),
    );
}
