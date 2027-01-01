use crate::core::{
    geometry::{Point, clamp},
    matrix::{Matrix, inverse, multiply},
};

/// A place on a grid of pixels, across and down. The first pixel goes from 0
/// to 1.
pub(super) type Spot = [f32; 2];

/// Nothing that is this many pixels away can be seen, so there is no need to
/// tell it from what is even farther.
const FAR: f64 = 1e6;

/// What says where things go on a grid of pixels.
pub(super) trait Place {
    fn place(&self, point: Point) -> Spot;
}

/// Where a drawing goes on a grid of pixels.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct View {
    /// Pixels that a unit of the drawing takes.
    pub(super) scale: f64,
    /// Pixel where the corner of its canvas goes.
    pub(super) corner: Point,
}

impl Place for View {
    fn place(&self, [x, y]: Point) -> Spot {
        let Self { scale, corner } = self;

        [corner[0] + x * scale, corner[1] + y * scale].map(|axis| clamp(axis, -FAR, FAR) as f32)
    }
}

impl View {
    /// The place of the drawing where a pixel is.
    pub(super) fn point(&self, [x, y]: Point) -> Point {
        [(x - self.corner[0]) / self.scale, (y - self.corner[1]) / self.scale]
    }

    /// For a part of the drawing that has its own corner and its own size.
    pub(super) fn of_part(&self, [x, y]: Point, scale: f64) -> Self {
        let Self { scale: outer, corner } = self;

        Self { scale: outer * scale, corner: [corner[0] + x * outer, corner[1] + y * outer] }
    }
}

/// Where something that turns and stretches goes on a grid of pixels. It takes
/// 32 bits for each number, since thousands of threads go through it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Turned {
    matrix: [f32; 4],
    /// Pixel where its origin goes.
    pub(super) origin: Spot,
}

/// What turns things, for an angle in radians.
pub(super) fn turn_by(angle: f64) -> Matrix {
    let (sin, cos) = angle.sin_cos();

    [cos, sin, -sin, cos]
}

impl View {
    /// For a part of the drawing that turns and stretches around a place.
    pub(super) fn turned(&self, [x, y]: Point, matrix: Matrix) -> Turned {
        Turned {
            matrix: narrow(matrix.map(|share| share * self.scale)),
            origin: self.place([x, y]),
        }
    }
}

fn narrow<const N: usize>(numbers: [f64; N]) -> [f32; N] {
    numbers.map(|number| clamp(number, -FAR, FAR) as f32)
}

impl Turned {
    /// For a part of it that turns and stretches on its own.
    pub(super) fn part(&self, at: Point, matrix: Matrix) -> Self {
        let whole = self.matrix.map(f64::from);

        Self { matrix: narrow(multiply(whole, matrix)), origin: self.place(at) }
    }

    /// What turns pixels from there back into its units.
    pub(super) fn back(&self) -> [f32; 4] {
        narrow(inverse(self.matrix.map(f64::from)))
    }

    /// How many pixels a unit takes, give or take.
    pub(super) fn size(&self) -> f64 {
        let [a, b, c, d] = self.matrix;

        f64::from((a * d - b * c).abs().sqrt())
    }
}

impl Place for Turned {
    fn place(&self, [x, y]: Point) -> Spot {
        let Self { matrix: [a, b, c, d], origin } = self;
        let (x, y) = (x as f32, y as f32);

        [origin[0] + a * x + c * y, origin[1] + b * x + d * y]
    }
}
