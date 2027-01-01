use super::{
    contour::{resample, trace_contour},
    geometry::{Point, clamp, is_sound},
    mold::{Mold, fit_radii, pour},
    sculpt::{Field, Part, RAYS, field_of, melt, nearest},
};

/// The three ways to describe a body of your own.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(untagged))]
#[non_exhaustive]
pub enum ShapeDefinition {
    /// Balls and necks that melt into a single body.
    Parts {
        /// Neither the place nor the scale matter: the result is always
        /// fitted. A part that touches nothing stretches until it does.
        parts: Vec<Part>,
        /// How much the parts melt together, from 1 to 12.
        #[cfg_attr(feature = "serde", serde(default = "usual_softness"))]
        softness: f64,
    },
    /// A closed outline, such as a logo.
    Contour {
        /// Ordered vertices in either direction. The last joins the first.
        contour: Vec<Point>,
        /// Where to measure from. The centroid is used when it can see the
        /// outline.
        #[cfg_attr(feature = "serde", serde(default))]
        center: Option<Point>,
    },
    /// A body measured from the inside out.
    Radii {
        /// Positive distances at equal angles, clockwise from the right.
        radii: Vec<f64>,
    },
}

impl ShapeDefinition {
    /// Balls `[x, y, radius]` and necks `[x, y, radius, x, y, radius]` that
    /// melt into a body. See [`softness`](Self::softness).
    pub fn parts(parts: impl IntoIterator<Item = impl Into<Part>>) -> Self {
        Self::Parts { parts: parts.into_iter().map(Into::into).collect(), softness: SOFTNESS }
    }

    /// A closed outline, such as a logo.
    pub fn contour(contour: impl IntoIterator<Item = Point>) -> Self {
        Self::Contour { contour: contour.into_iter().collect(), center: None }
    }

    /// Distances from the middle to the edge at equal angles, clockwise from
    /// the right.
    pub fn radii(radii: impl IntoIterator<Item = f64>) -> Self {
        Self::Radii { radii: radii.into_iter().collect() }
    }

    /// How much parts melt together, from 1 to 12. It is 3 by default, and
    /// nothing else melts.
    pub fn softness(mut self, amount: f64) -> Self {
        if let Self::Parts { softness, .. } = &mut self {
            *softness = amount;
        }

        self
    }

    /// Where to measure a contour from.
    pub fn center(mut self, point: Point) -> Self {
        if let Self::Contour { center, .. } = &mut self {
            *center = Some(point);
        }

        self
    }
}

const BALL: Part = Part::Ball([0.0, 0.0, 1.0]);
const SPREAD: f64 = 52.0;
const SOFTNESS: f64 = 3.0;
const HARDEST: f64 = 0.5;
const SOFTEST: f64 = 40.0;
const NECK: f64 = 0.6;
const THINNEST: f64 = 0.2;

#[cfg(feature = "serde")]
fn usual_softness() -> f64 {
    SOFTNESS
}

type Ball = [f64; 3];

fn balls_of(part: Part) -> (Ball, Option<Ball>) {
    match part {
        Part::Ball(ball) => (ball, None),
        Part::Neck([x, y, radius, end_x, end_y, end]) => {
            ([x, y, radius], Some([end_x, end_y, end]))
        }
    }
}

fn is_solid(part: Part) -> bool {
    let (start, end) = balls_of(part);

    [Some(start), end]
        .into_iter()
        .flatten()
        .all(|ball| ball[2] > 0.0 && ball.iter().all(|value| is_sound(*value)))
}

fn heart_of(balls: &[Ball]) -> Point {
    let [x, y, total] = balls.iter().fold([0.0; 3], |[x, y, total], [ball_x, ball_y, radius]| {
        let weight = radius.powi(4);

        [x + ball_x * weight, y + ball_y * weight, total + weight]
    });

    [x / total, y / total]
}

/// Ties a part to the heart, so the body is always in one piece.
fn limb_of(part: Part, heart: Point, scale: f64) -> Field {
    let placed = |[ball_x, ball_y, radius]: Ball| -> Ball {
        let x = (ball_x - heart[0]) * scale;
        let y = (ball_y - heart[1]) * scale;

        [x, y, (radius * scale).max(x.hypot(y) * THINNEST)]
    };
    let neck = |[x, y, radius]: Ball| Part::Neck([0.0, 0.0, radius * NECK, x, y, radius]);
    let (start, end) = balls_of(part);
    let start = placed(start);
    let mut limb = vec![field_of(neck(start))];

    if let Some(end) = end.map(placed) {
        limb.push(field_of(neck(end)));
        limb.push(field_of(Part::Neck([start[0], start[1], start[2], end[0], end[1], end[2]])));
    }

    nearest(limb)
}

fn sculpt(parts: &[Part], softness: f64) -> Mold {
    let mut solid: Vec<Part> = parts.iter().copied().filter(|part| is_solid(*part)).collect();

    if solid.is_empty() {
        solid.push(BALL);
    }

    let balls: Vec<Ball> = solid
        .iter()
        .flat_map(|part| {
            let (start, end) = balls_of(*part);

            [Some(start), end]
        })
        .flatten()
        .collect();
    let heart = heart_of(&balls);
    let reach = balls
        .iter()
        .map(|[x, y, radius]| (x - heart[0]).hypot(y - heart[1]) + radius)
        .fold(0.0, f64::max);
    let scale = SPREAD / reach;
    let limbs = solid.iter().map(|part| limb_of(*part, heart, scale)).collect();
    let softness = if softness.is_nan() { 0.0 } else { softness };

    pour(&melt(limbs, clamp(softness, HARDEST, SOFTEST)), 1)
}

/// Builds a body from parts, a polygon or evenly spaced radii. It takes a
/// moment, so define it once and give it to every bot that wears it. A contour
/// keeps its outermost edge in each direction. Unusable measurements give a
/// circle.
///
/// ```
/// use botijo::{Options, ShapeDefinition, define_shape};
///
/// let mouse = define_shape(
///     &ShapeDefinition::parts([[0.0, 8.0, 28.0], [-26.0, -20.0, 17.0], [26.0, -20.0, 17.0]])
///         .softness(4.0),
/// );
/// let kite =
///     define_shape(&ShapeDefinition::contour([[0.0, -4.0], [3.0, 0.0], [0.0, 6.0], [-3.0, 0.0]]));
/// let flower = define_shape(&ShapeDefinition::radii([4.0, 3.0, 4.0, 3.0, 4.0, 3.0, 4.0, 3.0]));
///
/// let bot = Options::new("ada").shape(mouse);
/// # let _ = (bot, kite, flower);
/// ```
pub fn define_shape(shape: &ShapeDefinition) -> Mold {
    let radii = match shape {
        ShapeDefinition::Parts { parts, softness } => return sculpt(parts, *softness),
        ShapeDefinition::Contour { contour, center } => trace_contour(contour, *center),
        ShapeDefinition::Radii { radii } => resample(radii),
    };
    let is_usable = |radii: &[f64; RAYS]| radii.iter().all(|r| r.is_finite() && *r > f64::EPSILON);

    match radii.filter(is_usable) {
        Some(radii) => fit_radii(&radii, 1),
        None => sculpt(&[BALL], SOFTNESS),
    }
}
