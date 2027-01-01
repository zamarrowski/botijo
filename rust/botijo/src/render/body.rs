use crate::{
    core::{
        geometry::{Point, TAU, lerp},
        mold::Mold,
        sculpt::RAYS,
    },
    motion::pose::Pose,
};

/// A finger pressed into the edge of the body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Dent {
    pub(crate) angle: f64,
    pub(crate) depth: f64,
}

pub(crate) const INTACT: Dent = Dent { angle: 0.0, depth: 0.0 };

/// How a body carries whatever is on it along with its movement.
#[derive(Clone, Copy, Debug)]
struct Carriage {
    /// Cosine and sine of its lean.
    lean: Point,
    /// Where the middle of the mould goes.
    shift: Point,
    floor: f64,
    sag: f64,
    sway: f64,
    /// Horizontal and vertical stretch of the material.
    stretch: Point,
}

#[derive(Clone, Debug)]
pub(crate) struct Body {
    /// Edge of the body, one point per ray, on the 100 × 100 canvas.
    pub(crate) outline: [Point; RAYS],
    /// The same edge before `carry`, which is where the face lives.
    pub(crate) edge: [Point; RAYS],
    /// Angle of the first ray.
    pub(crate) turn: f64,
    /// Middle of the body once everything has moved it.
    pub(crate) middle: Point,
    carriage: Carriage,
}

const CENTER: f64 = 50.0;
const DEGREE: f64 = TAU / 360.0;
const THINNEST: f64 = 0.16;
const DENT_WIDTH: f64 = 0.62;
const HALF_HEIGHT: f64 = 40.0;
const NEAREST: f64 = 1.0;

fn ripple_at(angle: f64, time: f64, height: f64) -> f64 {
    if height == 0.0 {
        return 0.0;
    }

    height
        * ((angle * 3.0 + time * 2.3).sin() * 0.034
            + (angle * 5.0 - time * 3.7).sin() * 0.016
            + (angle * 2.0 - time * 1.4).sin() * 0.022)
}

fn dent_at(angle: f64, dent: Dent) -> f64 {
    if dent.depth == 0.0 {
        return 0.0;
    }

    let away = (angle - dent.angle).cos();
    let near = ((away - 1.0) / DENT_WIDTH.powi(2)).exp();

    dent.depth * (near - 0.18)
}

/// How much wider a body gets at each height as it slumps.
pub(crate) fn sag_at(sag: f64, y: f64) -> f64 {
    let low = (y + HALF_HEIGHT) / (HALF_HEIGHT * 2.0);

    1.0 + sag * (low - 0.42) * 0.42
}

impl Carriage {
    fn of(mold: &Mold, pose: &Pose) -> Self {
        let flip = (f64::from(mold.sides) * pose.roll).cos();
        let lean = pose.tilt * DEGREE;
        let thin = 1.0 - THINNEST * pose.yaw.sin().powi(2);

        Self {
            lean: [lean.cos(), lean.sin()],
            shift: [CENTER + mold.shift[0], CENTER + mold.shift[1] * flip + mold.floor],
            floor: mold.floor,
            sag: pose.sag,
            sway: pose.sway,
            stretch: [
                pose.puff * (1.0 + pose.squash * 0.7) * thin,
                pose.puff * (1.0 - pose.squash) * (1.0 - pose.sag * 0.07),
            ],
        }
    }

    fn settle(&self, [x, y]: Point) -> Point {
        let above = self.floor - y;
        let [width, height] = self.stretch;

        [
            self.shift[0] + x * width * sag_at(self.sag, y) + (self.sway * above) / HALF_HEIGHT,
            self.shift[1] - above * height,
        ]
    }

    fn carry(&self, [x, y]: Point) -> Point {
        let [cos, sin] = self.lean;

        self.settle([x * cos - y * sin, x * sin + y * cos])
    }
}

impl Body {
    pub(crate) fn new(mold: &Mold, pose: &Pose, time: f64, dent: Dent) -> Self {
        let carriage = Carriage::of(mold, pose);
        let lean = pose.tilt * DEGREE;
        let edge: [Point; RAYS] = std::array::from_fn(|ray| {
            let angle = (ray as f64 / RAYS as f64) * TAU + pose.roll;
            let wave =
                1.0 + ripple_at(angle + lean, time, pose.ripple) - dent_at(angle + lean, dent);
            let reach = NEAREST.max(lerp(mold.radii[ray], mold.size, pose.melt) * wave);

            [angle.cos() * reach, angle.sin() * reach]
        });

        Self {
            outline: edge.map(|point| carriage.carry(point)),
            edge,
            turn: pose.roll + lean,
            middle: carriage.settle([0.0, 0.0]),
            carriage,
        }
    }

    /// Carries a point of the resting body along with it.
    pub(crate) fn carry(&self, point: Point) -> Point {
        self.carriage.carry(point)
    }

    /// Horizontal and vertical stretch of the material.
    pub(crate) fn stretch(&self) -> Point {
        self.carriage.stretch
    }
}
