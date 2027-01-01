use crate::{
    core::geometry::lerp,
    engine::Bot,
    motion::pose::{Channel, Pose},
};

/// How far a unit of each channel takes the drawing, more or less.
const REACHES: Pose = Pose {
    x: 1.0,
    y: 1.0,
    float: 1.0,
    tilt: 0.7,
    roll: 40.0,
    squash: 30.0,
    puff: 40.0,
    sag: 8.0,
    melt: 8.0,
    ripple: 2.5,
    sway: 2.0,
    yaw: 35.0,
    pitch: 35.0,
    open: 7.0,
    wink: 7.0,
    wide: 6.0,
    slant: 5.0,
    arc: 5.0,
    grow: 8.0,
    glint: 2.0,
    glow: 3.0,
};
const LID: f64 = 6.0;
const TOLERANCE: f64 = 0.08;

/// Whether a bot starts or ends a gesture, or whirls around itself.
fn is_busy(from: &Bot, to: &Bot) -> bool {
    let acts = &to.posture.acts;

    from.posture.acts.len() != acts.len()
        || acts.iter().any(|act| act.spec.spins != 0 || act.spec.flips != 0)
}

/// Whether a bot is, at a moment between two others, right where a straight
/// line would put it. Then there is no need to draw it.
pub(super) fn is_straight(from: &Bot, at: &Bot, to: &Bot, amount: f64) -> bool {
    if is_busy(from, to) {
        return false;
    }

    let [from, at, to] = [from, at, to].map(|bot| &bot.posture);
    let is_near = |from: f64, at: f64, to: f64, reach: f64| {
        (at - lerp(from, to, amount)).abs() * reach < TOLERANCE
    };

    is_near(from.lid, at.lid, to.lid, LID)
        && Channel::ALL.iter().all(|channel| {
            is_near(from.pose[*channel], at.pose[*channel], to.pose[*channel], REACHES[*channel])
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Gesture, Options};

    fn bot(change: impl FnOnce(&mut Bot)) -> Bot {
        let mut bot = Bot::new(Options::new("ada"));

        change(&mut bot);
        bot
    }

    fn at(x: f64) -> Bot {
        bot(|bot| bot.posture.pose.x = x)
    }

    #[test]
    fn should_know_when_a_bot_goes_straight_from_one_pose_to_another() {
        assert!(is_straight(&at(0.0), &at(2.0), &at(8.0), 0.25));
        assert!(!is_straight(&at(0.0), &at(2.0), &at(8.0), 0.5));
    }

    #[test]
    fn should_notice_a_blink() {
        let blinking = bot(|bot| bot.posture.lid = 1.0);

        assert!(!is_straight(&at(0.0), &blinking, &at(0.0), 0.5));
    }

    #[test]
    fn should_never_skip_a_turn_nor_the_start_of_a_gesture() {
        let hopping = bot(|bot| bot.play(Gesture::Hop));
        let spinning = bot(|bot| bot.play(Gesture::Spin));
        let started = bot(|bot| bot.posture.acts = hopping.posture.acts.clone());

        assert!(!is_straight(&at(0.0), &at(0.0), &started, 0.5));
        assert!(!is_straight(&spinning, &spinning, &spinning, 0.5));
        assert!(is_straight(&hopping, &hopping, &hopping, 0.5));
    }
}
