use super::{
    eyes::Gaze,
    finishes::Finish,
    tones::{Tones, tones_of},
};
use crate::{
    core::{
        color::{Rgb, coated},
        colors::Color,
        geometry::{Point, TAU, clamp, round, whole},
        sculpt::{DIRECTIONS, RAYS},
    },
    names::named,
};

named! {
    /// The corner of a body that a badge follows.
    pub enum BadgeCorner ("badge corner") {
        /// Up and to the right.
        TopRight = "top-right",
        /// Down and to the right.
        BottomRight = "bottom-right",
        /// Down and to the left.
        BottomLeft = "bottom-left",
        /// Up and to the left.
        TopLeft = "top-left",
    }
}

impl BadgeCorner {
    const fn direction(self) -> Point {
        match self {
            Self::TopRight => [1.0, -1.0],
            Self::BottomRight => [1.0, 1.0],
            Self::BottomLeft => [-1.0, 1.0],
            Self::TopLeft => [-1.0, -1.0],
        }
    }
}

#[expect(clippy::derivable_impls, reason = "`named!` has no room for `#[default]`")]
impl Default for BadgeCorner {
    fn default() -> Self {
        Self::TopRight
    }
}

named! {
    /// A dot or a sign in the corner of a bot, made of the same as its body.
    pub enum Badge ("badge") {
        /// Hides the badge that a state may have.
        Hidden = "none",
        /// A notification.
        Dot = "dot",
        /// `?`
        Question = "question",
        /// `!`
        Exclamation = "exclamation",
        /// A yellow `!`
        Warning = "warning",
        /// A cross.
        Error = "error",
        /// A tick.
        Success = "success",
        /// `i`
        Info = "info",
    }
}

/// Centre and radius.
type Ball = [f64; 3];

struct Sign {
    color: Color,
    /// Midpoint curves around the sign itself, in its own space.
    outline: Vec<Point>,
    /// Detached stop of a question mark, exclamation point or lowercase i.
    dot: Option<Ball>,
}

const QUESTION: &[Point] = &[
    [-5.0, -3.0],
    [-9.0, -2.0],
    [-11.5, -4.0],
    [-11.5, -7.5],
    [-10.0, -11.5],
    [-6.5, -14.0],
    [-2.5, -16.0],
    [1.5, -16.0],
    [6.0, -15.5],
    [9.5, -13.0],
    [11.5, -10.0],
    [12.5, -6.0],
    [11.5, -1.5],
    [9.0, 1.0],
    [5.0, 4.0],
    [2.5, 6.0],
    [-1.5, 5.5],
    [-3.5, 2.5],
    [-3.0, -1.0],
    [0.5, -3.0],
    [3.0, -5.5],
    [2.5, -8.0],
    [-2.0, -8.0],
    [-3.0, -5.5],
];

const EXCLAMATION: &[Point] = &[
    [-4.0, -3.5],
    [-4.0, -9.5],
    [-3.0, -14.0],
    [1.0, -16.0],
    [6.5, -15.0],
    [9.0, -12.0],
    [7.5, -6.5],
    [5.5, -1.0],
    [2.5, 4.0],
    [-1.5, 4.5],
    [-4.0, 3.0],
];

// Short arcs around the top keep the control points close to the ink when that
// end of the sign has to fit between an eye and the edge.
const WARNING: &[Point] = &[
    [-4.0, -3.5],
    [-4.5, -7.0],
    [-5.0, -10.0],
    [-5.0, -12.0],
    [-4.0, -13.5],
    [-1.5, -15.0],
    [1.0, -15.0],
    [3.5, -14.0],
    [5.0, -12.5],
    [5.5, -11.0],
    [5.0, -8.5],
    [4.5, -5.0],
    [3.5, 2.5],
    [0.5, 4.5],
    [-3.5, 3.0],
];

const ERROR: &[Point] = &[
    [-13.5, 8.0],
    [-10.5, 3.0],
    [-7.0, 0.0],
    [-10.5, -3.0],
    [-13.5, -8.0],
    [-12.25, -12.25],
    [-8.0, -13.5],
    [-3.0, -10.5],
    [0.0, -7.0],
    [3.0, -10.5],
    [8.0, -13.5],
    [12.25, -12.25],
    [13.5, -8.0],
    [10.5, -3.0],
    [7.0, 0.0],
    [10.5, 3.0],
    [13.5, 8.0],
    [12.25, 12.25],
    [8.0, 13.5],
    [3.0, 10.5],
    [0.0, 7.0],
    [-3.0, 10.5],
    [-8.0, 13.5],
    [-12.25, 12.25],
];

const SUCCESS: &[Point] = &[
    [-8.5, 10.0],
    [-12.0, 3.5],
    [-14.5, -3.0],
    [-13.5, -6.5],
    [-9.0, -8.0],
    [-3.5, -3.0],
    [-4.0, -2.0],
    [3.5, -8.5],
    [8.5, -12.5],
    [13.0, -13.5],
    [16.0, -9.0],
    [13.0, -4.5],
    [8.5, 1.0],
    [4.5, 6.0],
    [-0.5, 12.0],
    [-5.0, 13.0],
];

const INFO: &[Point] = &[
    [-5.5, 10.0],
    [-5.0, 2.5],
    [-5.0, -2.0],
    [0.0, -4.0],
    [4.5, -2.0],
    [5.0, 3.0],
    [6.0, 10.5],
    [5.0, 14.5],
    [0.0, 16.5],
    [-5.0, 14.0],
];

impl Sign {
    fn of(kind: Badge) -> Option<Self> {
        let (color, outline, dot) = match kind {
            Badge::Hidden => return None,
            Badge::Dot => {
                let outline = DIRECTIONS.map(|[x, y]| [10.0 * x, 10.0 * y]);

                return Some(Self { color: Color::Cherry, outline: outline.into(), dot: None });
            }
            Badge::Question => (Color::Cobalt, QUESTION, Some([0.2, 11.6, 4.5])),
            Badge::Exclamation => (Color::Grape, EXCLAMATION, Some([-3.6, 11.0, 4.7])),
            Badge::Warning => (Color::Honey, WARNING, Some([0.1, 10.5, 4.2])),
            Badge::Error => (Color::Cherry, ERROR, None),
            Badge::Success => (Color::Leaf, SUCCESS, None),
            Badge::Info => (Color::Sky, INFO, Some([-0.7, -10.8, 5.1])),
        };

        Some(Self { color, outline: outline.to_vec(), dot })
    }
}

/// A badge with all that stays the same while the bot moves.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Pin {
    pub(crate) kind: Badge,
    pub(crate) corner: BadgeCorner,
    /// Encloses both the main outline and any detached dot.
    pub(crate) radius: f64,
    /// Chosen dye before light and shading.
    pub(crate) color: Rgb,
    pub(crate) colors: Tones,
    /// The main shape of the sign, drawn like the body.
    pub(crate) outline: Vec<Point>,
    pub(crate) dot: Option<Ball>,
    /// Space to cut out of a flat or outlined body around the badge.
    pub(crate) gap: f64,
    /// Width of the outline for the line finish. Zero for a filled badge.
    pub(crate) border_width: f64,
    edges: Vec<[f64; 3]>,
}

fn furthest(points: &[Point], [x, y]: Point) -> f64 {
    points.iter().map(|[a, b]| x * a + y * b).fold(f64::NEG_INFINITY, f64::max)
}

/// The eye-facing side of the pin, bounded by tangents every 15 degrees. Each
/// normal is scaled so moving one step towards the corner adds one step of
/// clearance. These lines stay the same as the bot moves.
fn edges_of(sign: &Sign, [dx, dy]: Point, gap: f64) -> Vec<[f64; 3]> {
    (0..11)
        .map(|index| {
            let slope = (((f64::from(index) - 5.0) * TAU) / 24.0).tan();
            let x = (dx * (1.0 + slope)) / 2.0;
            let y = (dy * (1.0 - slope)) / 2.0;
            let length = x.hypot(y);
            let end = sign.dot.map_or(f64::NEG_INFINITY, |[dot_x, dot_y, radius]| {
                radius * length - dot_x * x - dot_y * y
            });

            [x, y, furthest(&sign.outline, [-x, -y]).max(end) + gap * length]
        })
        .collect()
}

pub(crate) fn pin_of(
    kind: Badge,
    corner: BadgeCorner,
    color: Option<Rgb>,
    finish: Finish,
) -> Option<Pin> {
    let sign = Sign::of(kind)?;
    let color = color.unwrap_or_else(|| sign.color.rgb());
    let around = sign.dot.map_or(0.0, |[x, y, radius]| x.hypot(y) + radius);
    let radius = sign.outline.iter().map(|[x, y]| x.hypot(*y)).fold(around, f64::max);
    let tones = tones_of([color, color], finish);
    // Keep enough dye in the heart of a pearl for a red dot to read as red.
    let base = if finish == Finish::Pearl { coated(color, tones.base, 0.45) } else { color };
    let border_width = if finish == Finish::Line { 2.15 } else { 0.0 };
    let edges = edges_of(&sign, corner.direction(), 1.3 + border_width / 2.0);

    Some(Pin {
        kind,
        corner,
        radius,
        color,
        colors: Tones { base, ink: base, ..tones },
        outline: sign.outline,
        dot: sign.dot,
        gap: if finish.recipe().rim > 0.0 { 0.0 } else { 1.4 },
        border_width,
        edges,
    })
}

impl Pin {
    /// Includes the raised edge and the little shadow where it touches the
    /// body.
    pub(crate) fn reach(&self) -> f64 {
        self.radius + 1.5
    }

    /// Averages the directions of nearby points and follows that part of the
    /// outline. Averaging their positions could leave a dot in the empty space
    /// between two lobes. Moves out just enough to clear both eyes.
    pub(crate) fn place(&self, outline: &[Point; RAYS], eyes: &Gaze) -> Point {
        let corner = self.corner.direction();
        let spot = spot_near(outline, corner, self.reach() + 1.0);
        let push = eyes.iter().map(|eye| self.clearance(eye, spot)).fold(0.0, f64::max);

        [spot[0] + push * corner[0], spot[1] + push * corner[1]]
    }

    /// How far from a place the pin has to go for an eye to be seen. A line
    /// between the two outlines also separates their curved edges.
    fn clearance(&self, eye: &[Point], [left, top]: Point) -> f64 {
        self.edges
            .iter()
            .map(|[x, y, reach]| furthest(eye, [*x, *y]) - left * x - top * y + reach)
            .fold(f64::INFINITY, f64::min)
    }
}

/// The place of the edge that is nearest to a corner of the canvas.
fn spot_near(outline: &[Point; RAYS], [dx, dy]: Point, margin: f64) -> Point {
    let corner = [50.0 + dx * 50.0, 50.0 + dy * 50.0];
    let mut across = 0.0;
    let mut down = 0.0;

    for ([x, y], [cos, sin]) in outline.iter().zip(DIRECTIONS.iter()) {
        let weight = (-((x - corner[0]).powi(2) + (y - corner[1]).powi(2)) / 300.0).exp();

        across += cos * weight;
        down += sin * weight;
    }

    // Sample the quadratic between the two neighbouring midpoints.
    let ray = (1.0 + down.atan2(across) / TAU) * RAYS as f64;
    let at = whole(ray);
    let t = ray - at + 0.5;
    let [before, middle, after] =
        [RAYS - 1, 0, 1].map(|offset| outline[(at as usize + offset) % RAYS]);
    let edge = |axis: usize, sign: f64| {
        let ends = [before[axis] * (1.0 - t).powi(2), after[axis] * t.powi(2)];
        let point = f64::midpoint(ends[0], ends[1]) + middle[axis] * (0.5 + t * (1.0 - t));

        // Keep the sign in the canvas while the body itself fits there.
        clamp(point + sign * 2.5, point.min(margin), point.max(100.0 - margin))
    };

    [edge(0, dx), edge(1, dy)]
}

/// Fades with a body that is popping into view.
pub(crate) fn badge_opacity(puff: f64) -> f64 {
    round(clamp(puff * 2.0, 0.0, 1.0))
}
