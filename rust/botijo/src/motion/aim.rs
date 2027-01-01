use super::{
    life::wave,
    pose::Pose,
    states::{Beat, StateSpec},
};
use crate::core::{geometry::sound, traits::Traits};

const BREATH: [f64; 2] = [0.014, 3.4];
const SIDE_YAW: f64 = 0.16;

/// The pose that a state asks for at a moment.
pub(crate) fn aim(spec: &StateSpec, traits: &Traits, beat: &Beat) -> Pose {
    let mut pose = Pose { yaw: traits.side * SIDE_YAW, ..Pose::REST };
    let [depth, period] = spec.breath.unwrap_or(BREATH);

    for (channel, value) in &spec.pose {
        pose[*channel] = *value;
    }

    // A breath that takes no time is not a number.
    pose.squash += sound(wave(beat.time, period) * depth);

    if let Some(motion) = &spec.motion {
        motion(&mut pose, beat);
    }

    pose
}
