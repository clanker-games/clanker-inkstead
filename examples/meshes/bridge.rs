//! What stands at a bridge's sides, a length of each along x with the water at +y: a
//! wall of stone with a slab on it and an arch at its foot, and a rail of oak.

use crate::kit::*;

/// How long one is, from its middle.
const HALF: f64 = 36.0;

/// The wall by a lane or a street.
pub fn parapet() -> Sheet {
    let mut out = Sheet::default();
    out.edged(EDGE, |piece| {
        piece.walls([-HALF, -5.0, 0.0], [HALF, 5.0, 26.0], Paint('s', 0, -2));
    });
    out.edged("I 1.4", |piece| {
        piece.cuboid([-HALF - 0.4, -8.0, 26.0], [HALF + 0.4, 8.0, 32.0], Paint('4', 0, 0));
    });
    out.line(&[[2.0, -8.2, 26.5], [2.0, -8.2, 31.5], [2.0, 7.5, 32.3]], "2 1.2 fine");
    let on = Wall([0.0, 5.3, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let inner = Wall([0.0, -5.3, 0.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
    // The arch that the water goes under.
    let bow: Vec<P> = (0..=10)
        .map(|k| {
            let (sin, cos) = (f64::from(k) / 10.0 * std::f64::consts::PI).sin_cos();
            [cos * 25.0, sin * 17.0]
        })
        .collect();
    out.card(&on, &bow, 0.2, Paint('B', 0, -14), "I 1.4");
    for (x, z) in [(-29.0, 10.0), (-20.0, 20.0), (14.0, 21.5), (30.0, 13.0)] {
        out.line(&on.all(&[[x - 5.0, z], [x + 5.0, z + 0.6]], 0.3), "2 1.2 fine");
    }
    for (x, z) in [(-24.0, 9.0), (-4.0, 17.0), (17.0, 8.0), (27.0, 18.0)] {
        out.line(&inner.all(&[[x - 7.0, z], [x + 7.0, z + 0.5]], 0.3), "2 1.2 fine");
    }
    out
}

/// The rail by a footpath.
pub fn rail() -> Sheet {
    let mut out = Sheet::default();
    let oak = Paint('w', 0, 0);
    for x in [-HALF + 4.0, 4.0] {
        out.edged(EDGE, |piece| piece.cuboid([x - 3.0, -3.0, 0.0], [x + 3.0, 3.0, 30.0], oak));
    }
    out.edged(EDGE, |piece| {
        piece.cuboid([-HALF, -4.0, 26.0], [HALF, 1.0, 31.0], Paint('w', 0, 6));
    });
    out.edged("I 0.9", |piece| {
        piece.cuboid([-HALF, -1.0, 12.0], [HALF, 1.0, 15.0], oak);
    });
    // The beam the planks lie on.
    out.edged(EDGE, |piece| {
        piece.cuboid([-HALF, 1.5, 0.0], [HALF, 6.0, 7.0], Paint('u', 0, 6));
    });
    out
}
