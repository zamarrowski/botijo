use super::rig::Rig;
use crate::{
    core::geometry::{Point, clamp, round},
    motion::pose::Pose,
};

/// Leaves room below the body for the shadow.
pub(crate) const INSET: Point = [6.0, 1.0];
pub(crate) const SCALE: f64 = 0.88;
const GAP: f64 = 7.0;

/// What a bot casts on the floor: an ellipse as dark as its opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub struct Shadow {
    /// Its centre, across.
    pub cx: f64,
    /// Its centre, down.
    pub cy: f64,
    /// Its horizontal radius.
    pub rx: f64,
    /// Its vertical radius.
    pub ry: f64,
    /// From 0 to 1.
    pub opacity: f64,
}

pub(crate) fn shadow_of(rig: &Rig, pose: &Pose) -> Shadow {
    let mold = &rig.figure.mold;
    let near = clamp(1.0 + (pose.y + pose.float) / 60.0, 0.3, 1.1);

    Shadow {
        cx: round(50.0 + mold.shift[0] + pose.x),
        cy: round(50.0 + mold.shift[1] + mold.floor + GAP),
        rx: round(mold.size * 0.7 * near * pose.puff * (1.0 + pose.squash * 0.5)),
        ry: 4.4,
        opacity: round(near * 0.55),
    }
}
