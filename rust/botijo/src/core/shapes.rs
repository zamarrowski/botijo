use std::sync::{Arc, OnceLock};

use super::{
    geometry::TAU,
    mold::{Mold, pour},
    sculpt::{Field, Part, blend, facets},
};
use crate::names::named;

named! {
    /// Every built-in body.
    pub enum Shape ("shape") {
        /// A plain ball.
        Circle = "circle",
        /// A square that is almost round.
        Squircle = "squircle",
        /// A ball that is not quite round.
        Pebble = "pebble",
        /// A ball stretched sideways.
        Pill = "pill",
        /// Narrower at the top.
        Egg = "egg",
        /// A drop about to fall.
        Drop = "drop",
        /// Three soft corners, one up.
        Triangle = "triangle",
        /// Four soft corners, one up.
        Diamond = "diamond",
        /// Six soft corners.
        Hexagon = "hexagon",
        /// Five soft points.
        Star = "star",
        /// Eight petals.
        Flower = "flower",
        /// Four leaves.
        Clover = "clover",
        /// A heart.
        Heart = "heart",
        /// A flat-bottomed cloud.
        Cloud = "cloud",
        /// A ghost with a wavy hem.
        Ghost = "ghost",
        /// Pointed ears.
        Cat = "cat",
        /// Round ears.
        Bear = "bear",
        /// Long ears.
        Bunny = "bunny",
    }
}

fn ring(count: u32, distance: f64, radius: f64) -> impl Iterator<Item = [f64; 3]> {
    (0..count).map(move |index| {
        let angle = (f64::from(index) / f64::from(count)) * TAU;

        [angle.sin() * distance, -angle.cos() * distance, radius]
    })
}

fn arms(count: u32, length: f64, from: f64, to: f64) -> impl Iterator<Item = Part> {
    ring(count, length, to).map(move |[x, y, radius]| [0.0, 0.0, from, x, y, radius].into())
}

fn balls<const N: usize>(balls: [[f64; 3]; N], softness: f64) -> Field {
    blend(balls.map(Part::from), softness)
}

/// What each body is made of, and how many times it looks the same in a roll.
fn recipe_of(shape: Shape) -> (Field, u32) {
    match shape {
        Shape::Circle => (balls([[0.0, 0.0, 40.0]], 1.0), 1),
        Shape::Squircle => (facets(4, 36.0, 7.0, 0.0), 4),
        Shape::Pebble => {
            (balls([[-14.0, 8.0, 30.0], [12.0, 6.0, 33.0], [6.0, -10.0, 27.0]], 9.0), 1)
        }
        Shape::Pill => (blend([Part::Neck([-17.0, 0.0, 30.0, 17.0, 0.0, 30.0])], 1.0), 2),
        Shape::Egg => (blend([Part::Neck([0.0, 6.0, 36.0, 0.0, -15.0, 27.0])], 1.0), 1),
        Shape::Drop => {
            let tip = Part::Neck([0.0, 4.0, 24.0, 0.0, -36.0, 4.0]);

            (blend([Part::Ball([0.0, 12.0, 32.0]), tip], 7.0), 1)
        }
        Shape::Triangle => (facets(3, 23.0, 6.5, 0.5), 3),
        Shape::Diamond => (facets(4, 34.0, 5.0, 0.5), 4),
        Shape::Hexagon => (facets(6, 37.0, 3.6, 0.5), 6),
        Shape::Star => (blend(arms(5, 39.0, 20.0, 8.5), 5.0), 5),
        Shape::Flower => {
            let petals = ring(8, 30.0, 11.0).map(Part::from);

            (blend([Part::Ball([0.0, 0.0, 28.0])].into_iter().chain(petals), 3.0), 8)
        }
        Shape::Clover => {
            let leaves = [[-17.7, -17.7], [17.7, -17.7], [-17.7, 17.7], [17.7, 17.7]];

            (balls(leaves.map(|[x, y]| [x, y, 20.0]), 3.4), 4)
        }
        Shape::Heart => (blend(mirrored([-17.0, -12.0, 23.0, -1.0, 27.0, 7.0]), 3.0), 1),
        Shape::Cloud => {
            let puffs =
                [[-28.0, 12.0, 16.0], [29.0, 13.0, 15.0], [-11.0, -10.0, 23.0], [17.0, -3.0, 19.0]];
            let base = Part::Neck([-18.0, 14.0, 14.0, 18.0, 14.0, 14.0]);

            (blend(puffs.map(Part::from).into_iter().chain([base]), 2.2), 1)
        }
        Shape::Ghost => {
            let hem = [[-21.0, 30.0, 11.0], [0.0, 31.0, 11.0], [21.0, 30.0, 11.0]];
            let body = Part::Neck([0.0, -8.0, 32.0, 0.0, 8.0, 32.0]);

            (blend([body].into_iter().chain(hem.map(Part::from)), 2.0), 1)
        }
        Shape::Cat => (eared([0.0, 5.0, 35.0], [-20.0, -10.0, 16.0, -27.0, -34.0, 3.6], 4.0), 1),
        Shape::Bear => {
            (balls([[0.0, 5.0, 35.0], [-25.0, -24.0, 12.5], [25.0, -24.0, 12.5]], 3.0), 1)
        }
        Shape::Bunny => (eared([0.0, 12.0, 31.0], [-13.0, -12.0, 10.0, -16.0, -34.0, 9.0], 3.4), 1),
    }
}

/// A part and the same one on the other side.
fn mirrored([x, y, radius, end_x, end_y, end]: [f64; 6]) -> [Part; 2] {
    [Part::Neck([x, y, radius, end_x, end_y, end]), Part::Neck([-x, y, radius, -end_x, end_y, end])]
}

fn eared(head: [f64; 3], ear: [f64; 6], softness: f64) -> Field {
    blend([Part::Ball(head)].into_iter().chain(mirrored(ear)), softness)
}

/// Casting a shape takes a moment, so it is done once.
pub(crate) fn mold_of(shape: Shape) -> Arc<Mold> {
    static MOLDS: [OnceLock<Arc<Mold>>; Shape::ALL.len()] =
        [const { OnceLock::new() }; Shape::ALL.len()];

    let mold = MOLDS[shape as usize].get_or_init(|| {
        let (field, sides) = recipe_of(shape);

        Arc::new(pour(&field, sides))
    });

    Arc::clone(mold)
}
