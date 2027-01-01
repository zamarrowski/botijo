use std::{f64::consts::PI, sync::LazyLock};

use super::body::Body;
use crate::core::{
    geometry::{Point, TAU, lerp, mix_points},
    sculpt::RAYS,
};

const STEPS: usize = 9;
const FROM: f64 = -2.74;
const TO: f64 = -1.74;
const OUTER: f64 = 0.86;
const INNER: f64 = 0.69;
const SPOT_ANGLE: f64 = -2.96;
const SPOT_REACH: f64 = 0.79;

static SLOPE: LazyLock<f64> = LazyLock::new(|| ((TAU / RAYS as f64) * 0.7).exp());
/// How much the rays around one count, and how far from it they are.
static KERNEL: LazyLock<[[f64; 2]; 5]> = LazyLock::new(|| {
    [-6.0, -3.0, 0.0, 3.0, 6.0_f64].map(|offset| [offset, (-(offset / 4.4).powi(2)).exp()])
});

/// The outline of a body without its bumps, so that the light on it is calm.
pub(crate) struct Soft {
    outline: [Point; RAYS],
    turn: f64,
    middle: Point,
}

fn turned(ray: f64) -> usize {
    ray.rem_euclid(RAYS as f64) as usize % RAYS
}

impl Soft {
    /// The same body without its bumps: the edge only moves away from the
    /// middle little by little. Reflections follow this one, because on the
    /// real one they would bend around every ear.
    pub(crate) fn of(body: &Body) -> Self {
        let Body { outline, turn, middle, .. } = body;
        let reaches = outline.map(|[x, y]| (x - middle[0]).hypot(y - middle[1]));
        let mut calm = reaches;

        for turn in [1, RAYS - 1] {
            for step in 0..RAYS * 2 {
                let ray = (step * turn) % RAYS;
                let next = (ray + turn) % RAYS;

                calm[next] = calm[next].min(calm[ray] * *SLOPE);
            }
        }

        let outline = std::array::from_fn(|ray| {
            let share = calm[ray] / reaches[ray];

            mix_points(*middle, outline[ray], if share.is_nan() { 0.0 } else { share })
        });

        Self { outline, turn: *turn, middle: *middle }
    }

    fn edge_at(&self, angle: f64) -> Point {
        let ray = ((angle - self.turn) / TAU) * RAYS as f64;
        let first = ray.floor();
        let mut edge = [0.0; 2];
        let mut total = 0.0;

        for [offset, weight] in *KERNEL {
            let from = self.outline[turned(first + offset)];
            let to = self.outline[turned(first + offset + 1.0)];
            let [x, y] = mix_points(from, to, ray - first);

            edge = [edge[0] + x * weight, edge[1] + y * weight];
            total += weight;
        }

        edge.map(|axis| axis / total)
    }

    /// Reflection that follows the edge of the body from the inside.
    pub(crate) fn streak(&self) -> Vec<Point> {
        let middle = f64::midpoint(OUTER, INNER);
        let half = (OUTER - INNER) / 2.0;
        let mut far = Vec::with_capacity(STEPS * 2 + 2);
        let mut near = Vec::with_capacity(STEPS + 1);

        for step in 0..=STEPS {
            let step = step as f64;
            let edge = self.edge_at(lerp(FROM, TO, step / STEPS as f64));
            let bulge = ((PI * (step + 0.35)) / (STEPS as f64 + 0.7)).sin();
            let fat = half * bulge.sqrt();

            far.push(mix_points(self.middle, edge, middle + fat));
            near.push(mix_points(self.middle, edge, middle - fat));
        }

        far.extend(near.into_iter().rev());
        far
    }

    /// Small reflection right below the streak.
    pub(crate) fn spot(&self) -> Point {
        mix_points(self.middle, self.edge_at(SPOT_ANGLE), SPOT_REACH)
    }
}
