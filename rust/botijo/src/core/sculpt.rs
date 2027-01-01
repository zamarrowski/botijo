use std::sync::LazyLock;

use super::geometry::{Point, TAU, clamp, lerp};

/// A ball, or a neck between two balls. The body is around 100 units wide and
/// `0, 0` is its centre.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(untagged))]
pub enum Part {
    /// A ball: `[x, y, radius]`.
    Ball([f64; 3]),
    /// Two balls and what is between them: `[x, y, radius, x, y, radius]`.
    Neck([f64; 6]),
}

impl From<[f64; 3]> for Part {
    fn from(ball: [f64; 3]) -> Self {
        Self::Ball(ball)
    }
}

impl From<[f64; 6]> for Part {
    fn from(neck: [f64; 6]) -> Self {
        Self::Neck(neck)
    }
}

/// How far a point is from an edge, below zero inside of it.
pub(crate) type Field = Box<dyn Fn(f64, f64) -> f64 + Send + Sync>;

pub(crate) const RAYS: usize = 72;

/// Clockwise from the right, one unit vector per point of the outline.
pub(crate) static DIRECTIONS: LazyLock<[Point; RAYS]> = LazyLock::new(|| {
    std::array::from_fn(|ray| {
        let angle = (ray as f64 / RAYS as f64) * TAU;

        [angle.cos(), angle.sin()]
    })
});

const REACH: f64 = 200.0;
const STRIDES: usize = 60;
const CLOSE: f64 = 0.004;

/// How far a point is from the edge of a part, below zero inside of it.
pub(crate) fn field_of(part: Part) -> Field {
    let [from_x, from_y, from, to_x, to_y, to] = match part {
        Part::Ball([x, y, radius]) => [x, y, radius, x, y, radius],
        Part::Neck(neck) => neck,
    };
    let length = (to_x - from_x).hypot(to_y - from_y);

    if length <= (from - to).abs() {
        let [x, y] = if from > to { [from_x, from_y] } else { [to_x, to_y] };
        let radius = from.max(to);

        return Box::new(move |at_x, at_y| (at_x - x).hypot(at_y - y) - radius);
    }

    let axis_x = (to_x - from_x) / length;
    let axis_y = (to_y - from_y) / length;
    let taper = (to - from) / length;
    let slant = taper / (1.0 - taper * taper).sqrt();

    Box::new(move |x, y| {
        let along = (x - from_x) * axis_x + (y - from_y) * axis_y;
        let across = ((x - from_x) * axis_y - (y - from_y) * axis_x).abs();
        let step = clamp((along + across * slant) / length, 0.0, 1.0);

        (along - step * length).hypot(across) - lerp(from, to, step)
    })
}

pub(crate) fn nearest(fields: Vec<Field>) -> Field {
    Box::new(move |x, y| fields.iter().map(|field| field(x, y)).fold(f64::INFINITY, f64::min))
}

/// The nearest field, or the farthest one when the softness is negative.
pub(crate) fn melt(fields: Vec<Field>, softness: f64) -> Field {
    Box::new(move |x, y| {
        let sum: f64 = fields.iter().map(|field| (-field(x, y) / softness).exp()).sum();

        -softness * sum.ln()
    })
}

pub(crate) fn blend(parts: impl IntoIterator<Item = Part>, softness: f64) -> Field {
    melt(parts.into_iter().map(field_of).collect(), softness)
}

pub(crate) fn facets(sides: u32, size: f64, softness: f64, turn: f64) -> Field {
    let planes = (0..sides).map(|side| -> Field {
        let angle = ((f64::from(side) + turn) / f64::from(sides)) * TAU;
        let normal_x = angle.sin();
        let normal_y = -angle.cos();

        Box::new(move |x, y| x * normal_x + y * normal_y - size)
    });

    melt(planes.collect(), -softness)
}

/// Measures a body from its middle, every five degrees. Each ray walks in from
/// afar, as long a stride as the field allows, up to the first edge it meets.
pub(crate) fn cast(field: &Field) -> [f64; RAYS] {
    DIRECTIONS.map(|[cos, sin]| {
        let mut reach = REACH;

        for _ in 0..STRIDES {
            let gap = field(cos * reach, sin * reach);

            if gap < CLOSE {
                break;
            }

            reach -= gap;
        }

        reach
    })
}
