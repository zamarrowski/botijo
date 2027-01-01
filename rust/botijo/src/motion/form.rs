use std::sync::Arc;

use super::springs::{Spring, pull, substeps};
use crate::{
    core::{
        geometry::clamp,
        mold::{Mold, room_in},
        sculpt::RAYS,
    },
    render::rig::Figure,
};

const VALUES: usize = RAYS + 8;
const JELLY: Spring = [150.0, 10.5];
const SETTLED: f64 = 0.004;

type Values = [f64; VALUES];

/// A figure on its way to becoming another one.
#[derive(Clone, Debug)]
pub(crate) struct Form {
    values: Values,
    speeds: Values,
    pub(crate) figure: Figure,
}

fn flatten(Figure { mold, gap }: &Figure) -> Values {
    let mut values = [0.0; VALUES];
    let rest = [
        mold.size,
        mold.shift[0],
        mold.shift[1],
        mold.floor,
        mold.face[0],
        mold.face[1],
        mold.room,
        *gap,
    ];

    values[..RAYS].copy_from_slice(&mold.radii);
    values[RAYS..].copy_from_slice(&rest);
    values
}

fn inflate(values: &Values, sides: u32) -> Figure {
    let radii = std::array::from_fn(|ray| values[ray]);
    let [size, shift_x, shift_y, floor, face_x, face_y, room, gap] =
        std::array::from_fn(|index| values[RAYS + index]);
    let mold = Mold {
        radii,
        size,
        shift: [shift_x, shift_y],
        floor,
        face: [face_x, face_y],
        room: clamp(room_in(&radii)([face_x, face_y]), 1.0, room),
        sides,
    };

    Figure { mold: Arc::new(mold), gap }
}

impl Form {
    pub(crate) fn new(figure: Figure) -> Self {
        Self { values: flatten(&figure), speeds: [0.0; VALUES], figure }
    }

    /// Moves a form towards a figure. Returns `false` once it has arrived.
    pub(crate) fn morph(&mut self, goal: &Figure, seconds: f64) -> bool {
        if self.figure.is(goal) {
            return false;
        }

        let target = flatten(goal);
        let count = substeps(seconds);
        let slice = seconds / f64::from(count);
        let mut moving = false;

        for ((value, speed), end) in self.values.iter_mut().zip(&mut self.speeds).zip(target) {
            for _ in 0..count {
                *speed = pull(*value, *speed, end, JELLY, slice);
                *value += *speed * slice;
            }

            moving |= (*value - end).abs() > SETTLED || speed.abs() > SETTLED * 10.0;
        }

        self.figure = if moving { inflate(&self.values, goal.mold.sides) } else { goal.clone() };

        moving
    }
}
