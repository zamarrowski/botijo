use crate::{drawing::Drawing, motion::pose::Channel, render::eyes::scale_of};

/// How far each channel takes the point of a bot that it moves the most, in
/// units of its canvas and however stretched it is. The channels of the eyes
/// are not here: their outlines tell.
const REACH: [(Channel, f64); 16] = [
    (Channel::X, 1.0),
    (Channel::Y, 1.0),
    (Channel::Float, 1.0),
    (Channel::Tilt, 1.25),
    (Channel::Roll, 82.0),
    (Channel::Squash, 96.0),
    (Channel::Puff, 96.0),
    (Channel::Sag, 8.0),
    (Channel::Melt, 16.0),
    (Channel::Ripple, 3.2),
    (Channel::Sway, 2.3),
    (Channel::Yaw, 42.0),
    (Channel::Pitch, 45.0),
    (Channel::Grow, 13.0),
    (Channel::Glint, 3.0),
    (Channel::Glow, 10.0),
];

const DENT: f64 = 50.0;
/// How fast waves run along the edge, in units per second.
const WAVES: f64 = 8.0;

/// What a bot does not do little by little.
fn is_cut(before: &Drawing, after: &Drawing) -> bool {
    let (old, now) = (&before.rig, &after.rig);

    !old.figure.is(&now.figure)
        || old.tones != now.tones
        || old.finish != now.finish
        || old.badge != now.badge
        || (old.shadow, old.small) != (now.shadow, now.small)
        || before.moment.glyph != after.moment.glyph
        || before.moment.gleam != after.moment.gleam
        || before.moment.dent.angle != after.moment.dent.angle
}

impl Drawing {
    /// At most how far any point goes from one drawing to another, in units of
    /// their 100 × 100 canvas. It is infinity when something else changes,
    /// such as a colour. Painting a bot again is only worth it once it is a
    /// fraction of a pixel away from its last picture.
    pub fn drift(&self, before: &Self) -> f64 {
        if is_cut(before, self) {
            return f64::INFINITY;
        }

        let (old, now) = (&before.moment, &self.moment);
        let body = (now.dent.depth - old.dent.depth).abs() * DENT
            + (now.lag[0] - old.lag[0]).abs()
            + (now.lag[1] - old.lag[1]).abs()
            + (self.pose.ripple * (now.time - old.time)).abs() * WAVES;
        let pose: f64 = REACH
            .iter()
            .map(|(channel, reach)| (self.pose[*channel] - before.pose[*channel]).abs() * reach)
            .sum();
        let eyes = now
            .gaze
            .iter()
            .flatten()
            .zip(old.gaze.iter().flatten())
            .map(|([x, y], [old_x, old_y])| (x - old_x).abs() + (y - old_y).abs())
            .fold(0.0, f64::max);
        let zoom = self.pose.grow.max(before.pose.grow) * scale_of(&self.rig);

        body + pose + eyes * zoom
    }
}
