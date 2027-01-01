use super::pose::{Channel, Pose};
use crate::core::geometry::is_sound;

/// Stiffness and damping.
pub(crate) type Spring = [f64; 2];

const STEP: f64 = 1.0 / 120.0;
const GRAVITY: f64 = 640.0;
const BOUNCE: f64 = 0.3;
const DIVE: f64 = 45.0;
const IMPACT: f64 = 0.018;
const SPLASH: f64 = 0.05;
const CALM: f64 = 0.004;
/// The longest step that takes any spring closer to its target. With a longer
/// one some would go past it, farther each time.
pub(crate) const SAFE_STEP: f64 = 0.08;

const EYES: Spring = [420.0, 32.0];
const LOOK: Spring = [130.0, 17.0];
const BODY: Spring = [150.0, 13.0];
const JELLY: Spring = [120.0, 9.0];

/// Every channel but `y`, which gravity moves.
const SPRINGS: [(Channel, Spring); 20] = [
    (Channel::X, [260.0, 17.0]),
    (Channel::Float, BODY),
    (Channel::Tilt, BODY),
    (Channel::Roll, [230.0, 17.0]),
    (Channel::Squash, [270.0, 13.0]),
    (Channel::Puff, [260.0, 15.0]),
    (Channel::Sag, JELLY),
    (Channel::Melt, JELLY),
    (Channel::Ripple, [80.0, 7.0]),
    (Channel::Sway, [210.0, 8.0]),
    (Channel::Yaw, LOOK),
    (Channel::Pitch, LOOK),
    (Channel::Open, EYES),
    (Channel::Wink, [700.0, 45.0]),
    (Channel::Wide, EYES),
    (Channel::Slant, EYES),
    (Channel::Arc, EYES),
    (Channel::Grow, [300.0, 17.0]),
    (Channel::Glint, EYES),
    (Channel::Glow, [120.0, 20.0]),
];

fn fall(pose: &mut Pose, speed: &mut Pose, seconds: f64) {
    if pose.y >= 0.0 && speed.y >= 0.0 {
        return;
    }

    speed.y += GRAVITY * seconds;
    pose.y += speed.y * seconds;

    if pose.y < 0.0 {
        return;
    }

    speed.squash += speed.y * IMPACT;
    speed.ripple += speed.y * SPLASH;
    speed.y = if speed.y > DIVE { speed.y * -BOUNCE } else { 0.0 };
    pose.y = 0.0;
}

/// The speed of something that a spring pulls to its target, a moment later.
pub(crate) fn pull(value: f64, speed: f64, target: f64, spring: Spring, seconds: f64) -> f64 {
    let [stiffness, damping] = spring;

    speed + (stiffness * (target - value) - damping * speed) * seconds
}

pub(crate) fn substeps(seconds: f64) -> u32 {
    ((seconds / STEP).ceil() as u32).max(1)
}

/// `hurry` is how many times faster than the rest the eyes turn.
pub(crate) fn integrate(
    pose: &mut Pose,
    speed: &mut Pose,
    target: &Pose,
    seconds: f64,
    hurry: f64,
) {
    let count = substeps(seconds);
    let slice = seconds / f64::from(count);

    for _ in 0..count {
        for (channel, spring) in SPRINGS {
            if !is_sound(target[channel]) {
                continue;
            }

            let step = if spring == LOOK { SAFE_STEP.min(slice * hurry) } else { slice };
            let next = pull(pose[channel], speed[channel], target[channel], spring, step);

            speed[channel] = next;
            pose[channel] += next * step;
        }

        pose.puff = pose.puff.max(0.0);
        fall(pose, speed, slice);
    }
}

pub(crate) fn is_calm(pose: &Pose, speed: &Pose, target: &Pose) -> bool {
    pose.y == 0.0
        && SPRINGS.iter().all(|(channel, _)| {
            (pose[*channel] - target[*channel]).abs() < CALM && speed[*channel].abs() < CALM * 10.0
        })
}
