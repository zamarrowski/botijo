use crate::{
    motion::springs::{Spring, pull},
    render::body::{Dent, INTACT},
};

/// How the edge of the body gives way to a finger.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Skin {
    pub(crate) dent: Dent,
    speed: f64,
}

const PRESS: f64 = 0.24;
const JELLY: Spring = [300.0, 10.0];

impl Skin {
    pub(crate) const SMOOTH: Self = Self { dent: INTACT, speed: 0.0 };

    pub(crate) fn is_calm(&self) -> bool {
        self.speed == 0.0
    }

    /// `pressed` is the direction of the finger, if there is one.
    pub(crate) fn give_way(&mut self, pressed: Option<f64>, seconds: f64) {
        let goal = if pressed.is_some() { PRESS } else { 0.0 };
        let speed = pull(self.dent.depth, self.speed, goal, JELLY, seconds);
        let depth = self.dent.depth + speed * seconds;
        let angle = pressed.unwrap_or(self.dent.angle);
        let is_settled = (depth - goal).abs() < 0.001 && speed.abs() < 0.01;

        *self = if is_settled {
            Self { dent: Dent { angle, depth: goal }, speed: 0.0 }
        } else {
            Self { dent: Dent { angle, depth }, speed }
        };
    }
}
