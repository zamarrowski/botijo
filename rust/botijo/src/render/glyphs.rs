use std::f64::consts::PI;

use crate::{
    core::geometry::{Point, TAU, sign},
    names::named,
};

named! {
    /// Shapes the eyes can turn into.
    pub enum Glyph ("glyph") {
        /// Two hearts.
        Heart = "heart",
        /// Two stars.
        Star = "star",
        /// Two crosses.
        Cross = "cross",
        /// Two spirals that go round.
        Swirl = "swirl",
        /// `> <`.
        Chevron = "chevron",
    }
}

pub(crate) const EYE_POINTS: usize = 32;

fn heart(step: f64) -> Point {
    let turn = step * TAU + PI / 2.0;
    let y = 13.0 * turn.cos()
        - 5.0 * (2.0 * turn).cos()
        - 2.0 * (3.0 * turn).cos()
        - (4.0 * turn).cos();

    [1.12 * turn.sin().powi(3), 0.04 - y / 15.0]
}

fn star(step: f64) -> Point {
    let turn = step * TAU;
    let radius = 0.82 + 0.34 * (5.0 * (turn + PI / 2.0)).cos();

    [turn.cos() * radius, turn.sin() * radius]
}

fn cross(step: f64) -> Point {
    let turn = step * TAU;
    let spoke = (2.0 * (turn - TAU / 8.0)).cos().abs();
    let radius = 0.34 + 0.86 * spoke.powi(5);

    [turn.cos() * radius, turn.sin() * radius]
}

fn swirl(step: f64) -> Point {
    let outwards = step < 0.5;
    let along = if outwards { step * 2.0 } else { 2.0 - step * 2.0 };
    let turn = along * PI * 3.1;
    let radius = 0.16 + along * 0.92 + if outwards { 0.0 } else { 0.24 };

    [turn.cos() * radius, turn.sin() * radius]
}

fn chevron(step: f64, side: f64) -> Point {
    let turn = step * TAU;
    let y = turn.sin();

    [side * (y.abs() - 0.5) * 1.15 + sign(turn.cos()) * 0.36, y * 0.95]
}

/// `side` is -1 for the left eye and 1 for the right one.
pub(crate) fn glyph_outline(glyph: Glyph, size: f64, side: f64) -> Vec<Point> {
    (0..EYE_POINTS)
        .map(|index| {
            let step = index as f64 / EYE_POINTS as f64;
            let point = match glyph {
                Glyph::Heart => heart(step),
                Glyph::Star => star(step),
                Glyph::Cross => cross(step),
                Glyph::Swirl => swirl(step),
                Glyph::Chevron => chevron(step, side),
            };

            point.map(|axis| axis * size)
        })
        .collect()
}
