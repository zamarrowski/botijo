//! How a fabric covers a body, whatever it is made of.

use super::{
    body::Body,
    crochet::{Take, looped},
    fur::{self, GRIP, MESS, Stroke, evenly, slide_of},
    fuzz::{self, fuzz_edge},
    rig::Rig,
};
use crate::{
    core::{
        geometry::Point,
        matrix::{ORIGIN, middle_of},
        sculpt::RAYS,
    },
    motion::pose::Pose,
    render::finishes::Finish,
};

/// The fabric of a body at a moment of its life. It turns and stretches with
/// its body, and slides with the face.
///
/// Its threads are drawn around the origin. From there, what takes them to the
/// body is, in the order it is written in SVG: a move to [`middle`], its
/// [`stretch`] and its [`turn`]. Hair and fluff come in three layers, and each
/// one goes to its place in [`layers`] before all that.
///
/// [`middle`]: Self::middle
/// [`stretch`]: Self::stretch
/// [`turn`]: Self::turn
/// [`layers`]: Self::layers
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Fabric {
    /// Where it is cut: the edge of the body, with a point where each loop is,
    /// or between the places where tufts and fibres grow.
    pub(crate) edge: [Point; RAYS],
    pub(crate) middle: Point,
    /// Across and down.
    pub(crate) stretch: Point,
    /// In radians.
    pub(crate) turn: f64,
    /// Where the layers of hair of a plush or those of fluff go, from the one
    /// below to the one on top. Stitches have no layers.
    pub(crate) layers: [Point; 3],
    /// Where the middle of the felt goes, which is under the fluff. It turns
    /// with the body, but it never stretches.
    pub(crate) felt: Point,
}

/// Strokes along the edge that add up to a soft shadow, without the cost of a
/// blur.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Folds {
    pub(crate) widths: &'static [f64],
    /// How much each one of them covers.
    pub(crate) opacity: f64,
}

pub(crate) const fn folds_of(finish: Finish, small: bool) -> Folds {
    match (small, finish) {
        (true, _) => Folds { widths: &[24.0, 9.0], opacity: 0.4 },
        (false, Finish::Fuzz) => Folds { widths: &[29.0, 20.0, 11.0], opacity: 0.15 },
        _ => Folds { widths: &[27.0, 18.0, 10.0, 4.0], opacity: 0.23 },
    }
}

/// Where the eyes sink into a fabric, it gets darker around them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Hollow {
    /// It goes along the edge of each eye.
    pub(crate) stroke: Stroke,
    /// How far it blurs. Nobody would see it on a small bot.
    pub(crate) blur: Option<f64>,
}

pub(crate) const fn hollow_of(small: bool) -> Hollow {
    if small {
        Hollow { stroke: Stroke { width: 2.0, opacity: 0.2 }, blur: None }
    } else {
        Hollow { stroke: Stroke { width: 3.6, opacity: 0.45 }, blur: Some(1.1) }
    }
}

/// How much of the way of the face the felt goes along with it.
const FELT_GRIP: f64 = 0.5;

impl Fabric {
    pub(crate) fn of(rig: &Rig, body: &Body, pose: &Pose, take: Take) -> Self {
        let mold = &rig.figure.mold;
        let [cos, sin] = [pose.roll.cos(), pose.roll.sin()];
        let [right, down] = slide_of(pose, mold.room);
        // The face stays upright, however much the body rolls under it.
        let upright = |[x, y]: Point| [x * cos + y * sin, y * cos - x * sin];
        let shift = upright([right * GRIP, down * GRIP]);
        let cut = |shift: Point, mess: f64| evenly(&body.outline, &mold.radii, shift, mess);
        let (edge, middle, face, grips) = match rig.finish {
            // In a film the edge gives the way, and it would not go along with
            // the body.
            Finish::Crochet => {
                let still = if take == Take::Film { ORIGIN } else { shift };

                (looped(&cut(still, 0.0)), body.middle, ORIGIN, [0.0; 3])
            }
            // Fluff grows all the same everywhere, so it can cover a lopsided
            // shape.
            Finish::Fuzz => {
                let tufts = cut(shift, MESS);

                (fuzz_edge(&tufts), middle_of(&tufts), ORIGIN, fuzz::GRIPS)
            }
            _ => (cut(shift, MESS), body.middle, mold.face, fur::GRIPS),
        };

        Self {
            edge,
            middle,
            stretch: body.stretch(),
            turn: body.turn,
            layers: grips.map(|grip| upright([(face[0] + right) * grip, (face[1] + down) * grip])),
            felt: [middle[0] + right * FELT_GRIP, middle[1] + down * FELT_GRIP],
        }
    }
}
