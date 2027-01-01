use std::sync::Arc;

use crate::{
    core::geometry::clamp,
    motion::{
        gestures::GestureSpec,
        life::{ease, trace},
        pose::Pose,
    },
};

/// A gesture that is being performed.
#[derive(Clone, Debug)]
pub(crate) struct Act {
    pub(crate) spec: Arc<GestureSpec>,
    /// Second of the life of the bot when it began.
    pub(crate) start: f64,
}

impl Act {
    pub(crate) fn is_over(&self, time: f64) -> bool {
        time - self.start >= self.spec.seconds
    }

    /// Whether it is that gesture, even if it was written again.
    pub(crate) fn is(&self, spec: &Arc<GestureSpec>) -> bool {
        Arc::ptr_eq(&self.spec, spec) || self.spec.is_like(spec)
    }

    fn progress(&self, time: f64) -> f64 {
        (time - self.start) / self.spec.seconds
    }
}

/// Adds what the gestures do to where the bot is heading to.
pub(crate) fn perform(acts: &[Act], time: f64, pose: &mut Pose) {
    for act in acts {
        for (channel, values) in act.spec.tracks.iter().filter(|(_, values)| !values.is_empty()) {
            pose[*channel] += trace(values, act.progress(time)) - Pose::REST[*channel];
        }

        if let Some(motion) = &act.spec.motion {
            motion(pose, time - act.start);
        }
    }
}

/// Whole turns that no spring knows of, such as its spins or its flips.
pub(crate) fn turns_of(acts: &[Act], time: f64, kind: impl Fn(&GestureSpec) -> i32) -> f64 {
    acts.iter().map(|act| f64::from(kind(&act.spec)) * ease(act.progress(time))).sum()
}

pub(crate) fn gleam_of(acts: &[Act], time: f64) -> f64 {
    acts.iter().find(|act| act.spec.gleams).map_or(0.0, |act| clamp(act.progress(time), 0.0, 1.0))
}
