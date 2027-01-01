use super::{
    geometry::{Point, TAU, clamp},
    sculpt::{DIRECTIONS, Field, RAYS, cast},
};

/// A body, measured and ready to use. [`define_shape`](crate::define_shape)
/// makes one. What is inside may change in any version.
#[derive(Clone, Debug, PartialEq)]
pub struct Mold {
    /// Distance from the middle to the edge, every five degrees.
    pub(crate) radii: [f64; RAYS],
    /// Radius of the circle that covers the same area.
    pub(crate) size: f64,
    /// From the middle of the canvas to the middle of the body.
    pub(crate) shift: Point,
    /// Lowest point of the body.
    pub(crate) floor: f64,
    /// Middle of the roomiest spot in the body: that is where the face goes.
    pub(crate) face: Point,
    /// Radius of that spot.
    pub(crate) room: f64,
    /// How many times it looks the same in one full roll.
    pub(crate) sides: u32,
}

const SIZE: f64 = 40.0;
const LIMIT: f64 = 46.0;
const ASIDE_COST: f64 = 0.3;

const COMPASS: [Point; 4] = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]];

/// Points of the edge of a body, one per ray.
fn edge_of(radii: &[f64; RAYS]) -> [Point; RAYS] {
    std::array::from_fn(|ray| DIRECTIONS[ray].map(|axis| axis * radii[ray]))
}

/// The middle of some values, and how far from it they get.
fn extent_of(values: impl Iterator<Item = f64> + Clone) -> [f64; 2] {
    let low = values.clone().fold(f64::INFINITY, f64::min);
    let high = values.fold(f64::NEG_INFINITY, f64::max);

    [f64::midpoint(low, high), (high - low) / 2.0]
}

fn distance_to([from, to]: [Point; 2], [x, y]: Point) -> f64 {
    let length = (to[0] - from[0]).hypot(to[1] - from[1]);
    let [right, down] = [x - from[0], y - from[1]];

    if length == 0.0 {
        return right.hypot(down);
    }

    let [axis_x, axis_y] = [(to[0] - from[0]) / length, (to[1] - from[1]) / length];
    let along = right * axis_x + down * axis_y;
    let across = right * axis_y - down * axis_x;

    (along - clamp(along, 0.0, length)).hypot(across)
}

/// How much room there is around a point, up to the edge of the body.
pub(crate) fn room_in(radii: &[f64; RAYS]) -> impl Fn(Point) -> f64 {
    let edge = edge_of(radii);

    move |point| {
        (0..RAYS)
            .map(|ray| distance_to([edge[ray], edge[(ray + 1) % RAYS]], point))
            .fold(f64::INFINITY, f64::min)
    }
}

fn holds(radii: &[f64; RAYS], [x, y]: Point) -> bool {
    let rays = RAYS as f64;
    let ray = ((y.atan2(x) / TAU) * rays + rays).round() as usize % RAYS;

    x.hypot(y) < radii[ray]
}

fn roomiest(radii: &[f64; RAYS], room_at: impl Fn(Point) -> f64) -> Point {
    let worth_of = |point: Point| room_at(point) - point[0].abs() * ASIDE_COST;
    let mut spot = [0.0, 0.0];
    let mut step = 8.0;

    while step > 0.2 {
        let enough = worth_of(spot) + 0.05;
        let better = COMPASS
            .map(|[aside, down]| [spot[0] + aside * step, spot[1] + down * step])
            .into_iter()
            .find(|point| holds(radii, *point) && worth_of(*point) > enough);

        match better {
            Some(better) => spot = better,
            None => step /= 2.0,
        }
    }

    spot
}

/// Fits one distance per ray to the canvas and finds room for the face.
pub(crate) fn fit_radii(rough: &[f64; RAYS], sides: u32) -> Mold {
    let outline = edge_of(rough);
    let [x, half_width] = extent_of(outline.iter().map(|point| point[0]));
    let [y, half_height] = extent_of(outline.iter().map(|point| point[1]));
    let squares: f64 = rough.iter().map(|radius| radius * radius).sum();
    let area = squares.sqrt() / (RAYS as f64).sqrt();
    let scale = (SIZE / area).min(LIMIT / half_width.max(half_height));
    let radii = rough.map(|radius| radius * scale);
    let room_at = room_in(&radii);
    let face = roomiest(&radii, &room_at);

    Mold {
        radii,
        size: area * scale,
        shift: [-x * scale, -y * scale],
        floor: (y + half_height) * scale,
        face,
        room: room_at(face),
        sides,
    }
}

/// Measures a body and fits it to the canvas.
pub(crate) fn pour(field: &Field, sides: u32) -> Mold {
    fit_radii(&cast(field), sides)
}
