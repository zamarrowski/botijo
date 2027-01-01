//! Paths as short as they can be.

use super::numbers::{write_cents, write_whole};
use crate::{
    core::geometry::{Point, middle_of, whole},
    drawing::quads,
};

fn write_point(text: &mut String, point: Point) {
    let [x, y] = point.map(|axis| whole(axis * 100.0) as i64);

    write_cents(text, x);
    text.push(' ');
    write_cents(text, y);
}

/// A closed outline, where each point bends the line between the middles of its
/// two sides.
pub(super) fn write_outline(text: &mut String, outline: &[Point], close: &str) {
    let Some((start, curves)) = quads(outline) else { return };

    text.reserve(outline.len() * 14);
    text.push('M');
    write_point(text, start);

    for (index, [bend, end]) in curves.enumerate() {
        if index == 0 {
            text.push('Q');
            write_point(text, bend);
            text.push(' ');
        } else {
            text.push('T');
        }

        write_point(text, end);
    }

    text.push_str(close);
}

/// Writes points without decimals one after another. A minus sign is enough to
/// tell a number from the one before.
pub(super) fn write_all(text: &mut String, points: &[Point]) {
    for (index, number) in points.as_flattened().iter().enumerate() {
        let number = *number as i64;

        if index > 0 && number >= 0 {
            text.push(' ');
        }

        write_whole(text, number);
    }
}

/// How far a point is from another one.
pub(super) fn from_to([x, y]: Point, [to_x, to_y]: Point) -> Point {
    [to_x - x, to_y - y]
}

/// Halfway between two points, without decimals.
pub(super) fn amid(from: Point, to: Point) -> Point {
    middle_of(from, to).map(whole)
}
