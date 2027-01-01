use crate::{
    core::geometry::{Point, clamp},
    motion::{
        pose::Pose,
        springs::{Spring, pull, substeps},
    },
    render::fur::{GRIP, SWING, slide_of},
};

/// Loose hair, which goes after the body as if a spring tied it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Trail {
    /// Where the body was when the hair last moved.
    root: Point,
    /// How far from there its tip is.
    pub(crate) lag: Point,
    speed: Point,
}

const HAIR: Spring = [240.0, 11.0];

/// Where hair grows, once the body has moved and the face has turned.
fn root_of(pose: &Pose, room: f64) -> Point {
    let [right, down] = slide_of(pose, room);

    [pose.x + right * GRIP, pose.y + pose.float + down * GRIP]
}

impl Trail {
    /// Hair that has nothing to go after.
    pub(crate) fn settled(pose: &Pose, room: f64) -> Self {
        Self { root: root_of(pose, room), lag: [0.0; 2], speed: [0.0; 2] }
    }

    pub(crate) fn follow(&mut self, pose: &Pose, room: f64, seconds: f64) {
        let next = root_of(pose, room);
        let count = substeps(seconds);
        let slice = seconds / f64::from(count);

        let axes = self.root.iter_mut().zip(&mut self.lag).zip(&mut self.speed).zip(next);

        for (((root, lag), speed), next) in axes {
            let mut at = *root + *lag - next;

            for _ in 0..count {
                *speed = pull(at, *speed, 0.0, HAIR, slice);
                at += *speed * slice;
            }

            *lag = clamp(at, -SWING, SWING);
            *root = next;
        }
    }
}
