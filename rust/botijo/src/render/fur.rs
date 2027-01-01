use crate::{
    core::geometry::{Point, clamp},
    motion::pose::Pose,
};

/// How far the longest hairs swing.
pub(crate) const SWING: f64 = 2.0;

/// How much of the way of the face the edge goes along with it.
pub(crate) const GRIP: f64 = 0.32;

/// How far a coat can slide before it leaves part of the body bald.
const SLIDE: f64 = 22.0;

/// How far the face goes over the body as it turns.
pub(crate) fn slide_of(pose: &Pose, room: f64) -> Point {
    [clamp(pose.yaw.sin() * room, -SLIDE, SLIDE), clamp(-pose.pitch.sin() * room, -SLIDE, SLIDE)]
}
