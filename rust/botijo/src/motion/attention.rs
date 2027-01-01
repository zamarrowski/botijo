use super::pose::Pose;
use crate::core::geometry::Point;

const NEAREST: f64 = 90.0;
const REACH: f64 = 1.4;
const YAW: f64 = 0.62;
const PITCH: f64 = 0.5;
const OWN: f64 = 0.25;
const LEAN: f64 = 5.0;
const SHIFT: f64 = 2.6;
const STRETCH: f64 = 0.08;
const EAGERNESS: f64 = 2.0;

/// How much a bot that wide turns to look at something that far from its
/// middle, from -1 to 1 each way. Nothing at all when that is nowhere, such as
/// `NaN` or infinity.
pub(crate) fn attention_of(width: f64, across: f64, down: f64) -> Option<Point> {
    let distance = across.hypot(down);
    let reach = NEAREST.max(width * REACH);
    let turn = (distance / reach).tanh() / if distance == 0.0 { 1.0 } else { distance };

    distance.is_finite().then_some([across * turn, down * turn])
}

/// How big a leap the eyes have ahead to get where the attention is. It grows
/// with the square of the distance, so that small ones hardly count.
pub(crate) fn leap_of(pose: &Pose, [x, y]: Point) -> f64 {
    EAGERNESS * ((x * YAW - pose.yaw).powi(2) + (y * PITCH + pose.pitch).powi(2))
}

/// Turns a pose to where the attention is. The eyes go there and keep a hint
/// of what they were doing, and the body leans after them.
pub(crate) fn attend(pose: &mut Pose, [x, y]: Point, eyes: Option<&Pose>) {
    pose.yaw = pose.yaw * OWN + x * YAW;
    pose.pitch = pose.pitch * OWN - y * PITCH;

    let [yaw, pitch] = eyes.map_or([pose.yaw, pose.pitch], |eyes| [eyes.yaw, eyes.pitch]);

    pose.tilt += yaw * LEAN;
    pose.x += yaw * SHIFT;
    pose.squash -= pitch * STRETCH;
}
