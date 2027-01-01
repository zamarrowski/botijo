use std::sync::Arc;

use crate::{
    core::geometry::clamp,
    look::Look,
    motion::{
        gestures::{Gesture, GestureSpec, is_same, shine},
        states::{ROLL_STEP, State, StateSpec},
    },
    options::Options,
    render::rig::Rig,
};

/// Seconds after which each state can start over and nobody will notice.
const fn seconds_of(state: State) -> f64 {
    match state {
        State::Idle => 7.2,
        State::Listening => 3.9,
        State::Thinking => 5.2,
        State::Reading => 4.15,
        State::Searching => 4.4,
        State::Working => 4.0 * ROLL_STEP,
        State::Writing => 2.86,
        State::Speaking => 3.1,
        State::Waiting => 2.7,
        State::Confused => 4.5,
        State::Success => 2.6,
        State::Error => 4.0,
        State::Warning => 3.2,
        State::Sleeping => 9.2,
        State::Offline => 1.0,
        State::Happy => 3.0,
        State::Excited => 3.36,
        State::Laughing => 4.14,
        State::Love => 3.44,
        State::Shy => 6.3,
        State::Sad => 5.4,
        State::Scared => 3.3,
        State::Surprised => 2.4,
        State::Angry => 2.2,
        State::Dizzy => 4.8,
    }
}

/// What has to come once in every loop.
fn encore_of(state: State) -> Option<Arc<GestureSpec>> {
    match state {
        State::Success => Some(shine().into()),
        State::Excited => Some(Gesture::Spin.into()),
        State::Scared => Some(Gesture::Gasp.into()),
        State::Surprised => Some(Gesture::Hop.into()),
        _ => None,
    }
}

const USUAL: f64 = 6.0;
const SHORTEST: f64 = 2.0;
const LONGEST: f64 = 12.0;

/// Four steps can bring the outline back, but a fabric needs a full turn.
fn working_time(options: &Options) -> f64 {
    let Rig { finish, figure, .. } = Look::of(options).rig;
    let sides = figure.mold.sides;

    if finish.is_fabric() && sides > 2 {
        clamp(f64::from(sides) * ROLL_STEP, SHORTEST, LONGEST)
    } else {
        seconds_of(State::Working)
    }
}

/// What a bot does in a film of its state, and how long it lasts.
pub(super) struct Routine {
    pub(super) state: Arc<StateSpec>,
    pub(super) seconds: f64,
}

/// A state of your own lasts what it takes to repeat itself, if it does.
fn own_routine(options: &Options) -> Routine {
    let state = &options.state;
    let working = State::Working.spec();
    let period = match &state.every {
        Some((_, period)) => *period,
        None if is_same(state.motion.as_ref(), working.motion.as_ref()) => working_time(options),
        None => USUAL,
    };

    Routine { state: Arc::clone(state), seconds: clamp(period, SHORTEST, LONGEST) }
}

pub(super) fn routine_of(options: &Options) -> Routine {
    let Some(state) = State::ALL.iter().find(|state| *state.spec() == options.state) else {
        return own_routine(options);
    };
    let seconds = match state {
        State::Working => working_time(options),
        _ => seconds_of(*state),
    };
    let state = match encore_of(*state) {
        Some(encore) => StateSpec::from(*state).every(encore, seconds).into(),
        None => Arc::clone(&options.state),
    };

    Routine { state, seconds }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Channel, Finish, Shape};

    fn seconds(state: impl Into<Arc<StateSpec>>) -> f64 {
        routine_of(&Options::new("ada").state(state)).seconds
    }

    #[test]
    fn should_repeat_what_a_state_only_does_when_it_begins() {
        for state in [State::Success, State::Surprised, State::Excited, State::Scared] {
            let Routine { state, seconds } = routine_of(&Options::new("ada").state(state));
            let (_, period) = state.every.as_ref().expect("something to repeat");

            assert_eq!(*period, seconds);
        }

        assert_eq!(routine_of(&Options::new("ada")).state, State::Idle.into());
    }

    #[test]
    fn should_last_what_a_state_of_your_own_takes_to_repeat_itself() {
        let own = |period| StateSpec::new("own").every(Gesture::Hop, period);

        assert_eq!([3.5, 0.1, 500.0].map(|period| seconds(own(period))), [3.5, 2.0, 12.0]);
        assert_eq!(seconds(StateSpec::new("own")), 6.0);
        assert_eq!(seconds(StateSpec::from(State::Sad)), seconds(State::Sad));
    }

    #[test]
    fn should_give_a_fabric_that_rolls_time_for_a_full_turn() {
        let star = Options::new("ada").shape(Shape::Star).finish(Finish::Crochet);
        let own = StateSpec::from(State::Working).named("own").pose([(Channel::Open, 0.6)]);
        let lasts = |state: Arc<StateSpec>| routine_of(&star.clone().state(state)).seconds;

        assert_eq!(lasts(State::Working.into()), 3.5);
        assert_eq!(lasts(own.clone().into()), 3.5);
        assert_eq!(lasts(own.every(Gesture::Hop, 7.0).into()), 7.0);
        assert_eq!(seconds(State::Working), 2.8);
    }
}
