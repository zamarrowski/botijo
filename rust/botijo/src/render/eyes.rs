use super::{
    body::Body,
    finishes::Finish,
    glyphs::{EYE_POINTS, Glyph, glyph_outline},
    rig::Rig,
};
use crate::{
    core::{
        color::Rgb,
        geometry::{Point, TAU, clamp, lerp, sign},
        traits::Eyes,
    },
    motion::pose::Pose,
};

/// Left and right.
pub(crate) type Gaze = [Vec<Point>; 2];

/// An ellipse on the canvas of a drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub struct Ellipse {
    /// Its centre, across.
    pub cx: f64,
    /// Its centre, down.
    pub cy: f64,
    /// Its horizontal radius.
    pub rx: f64,
    /// Its vertical radius.
    pub ry: f64,
}

/// What the eyes are painted with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ink {
    Color(Rgb),
    /// That of the text around the bot, which shows through glass.
    Text,
}

#[derive(Clone, Debug)]
pub(crate) struct Face {
    pub(crate) eyes: Gaze,
    pub(crate) ink: Ink,
    pub(crate) glints: Vec<Ellipse>,
}

const SIDES: [f64; 2] = [-1.0, 1.0];
const GAP: f64 = 9.9;
const LIFT: f64 = 2.6;
const ROOMY: f64 = 38.0;
const GLYPH_SIZE: f64 = 6.6;
const LINE: f64 = 3.7;
const BOW: f64 = 11.6;
const RISE: f64 = 4.8;
const LID: f64 = 0.62;
const APART: f64 = 1.4;
const BEHIND: f64 = 0.06;
const SLIT: f64 = 0.17;
const SMALL_BOOST: f64 = 1.2;
const WHIRL: f64 = TAU / 1.6;
const FAINT: f64 = 0.15;
const TALL: f64 = 6.6;
const THINNEST: f64 = 0.1;

/// Width, height and radius of the corners.
fn lens_of(eyes: Eyes) -> [f64; 3] {
    match eyes {
        Eyes::Pill => [7.4, 13.2, 9.0],
        Eyes::Oval => [9.8, 13.4, 9.0],
        Eyes::Dot => [8.0, 8.0, 9.0],
        Eyes::Tall => [5.4, 16.0, 9.0],
        Eyes::Block => [8.6, 10.8, 2.6],
        Eyes::Big => [13.4, 16.4, 9.0],
    }
}

fn boxed(angle: f64, [half_width, half_height]: Point, corner: f64) -> Point {
    let bend = corner.min(half_width).min(half_height);
    let across = angle.cos();
    let down = angle.sin();

    [
        sign(across) * (half_width - bend) + across * bend,
        sign(down) * (half_height - bend) + down * bend,
    ]
}

fn bowed(angle: f64, half_width: f64, rise: f64) -> Point {
    let thick = LINE / 2.0;
    let straight = half_width - thick;
    let x = angle.cos() * half_width;
    let base = clamp(x, -straight, straight);
    let past = x - base;
    let y = sign(angle.sin()) * (thick.powi(2) - past.powi(2)).sqrt();
    let turn = ((2.0 * rise * base) / half_width.powi(2)).atan();

    [
        base + past * turn.cos() - y * turn.sin(),
        rise * ((base / half_width).powi(2) - 0.4) + past * turn.sin() + y * turn.cos(),
    ]
}

fn eye_outline(eyes: Eyes, pose: &Pose, side: f64) -> Vec<Point> {
    let [width, height, corner] = lens_of(eyes);
    let winking = clamp(side * pose.wink, 0.0, 1.0);
    let open = clamp(pose.open * (1.0 - winking), SLIT, 1.3);
    let bend = clamp(pose.arc.abs(), 0.0, 1.0);
    let half_width = THINNEST.max(width * pose.wide) / 2.0;
    let half_height = (height * open) / 2.0;
    let bow_width = (width * 1.24).max(BOW) / 2.0;
    let lid = LID * pose.slant.abs() - 1.0;

    (0..EYE_POINTS)
        .map(|index| {
            let angle = ((index as f64 + 0.5) / EYE_POINTS as f64) * TAU;
            let [x, y] = boxed(angle, [half_width, half_height], corner);
            let brow = lid - (pose.slant * side * x * LID) / half_width;
            let shut = y.max(brow * half_height);

            if bend == 0.0 {
                return [x, shut];
            }

            let [bow_x, bow_y] = bowed(angle, bow_width, sign(pose.arc) * RISE);

            [lerp(x, bow_x, bend), lerp(shut, bow_y, bend)]
        })
        .collect()
}

fn spun(outline: &[Point], angle: f64) -> Vec<Point> {
    let [cos, sin] = [angle.cos(), angle.sin()];

    outline.iter().map(|[x, y]| [x * cos - y * sin, x * sin + y * cos]).collect()
}

fn glyph_eye(glyph: Glyph, time: f64, side: f64) -> Vec<Point> {
    let outline = glyph_outline(glyph, GLYPH_SIZE, side);

    if glyph == Glyph::Swirl { spun(&outline, time * -WHIRL) } else { outline }
}

/// Both eyes around their own middle, before they are put on a face.
pub(crate) fn gaze_of(eyes: Eyes, pose: &Pose, time: f64, glyph: Option<Glyph>) -> Gaze {
    SIDES.map(|side| match glyph {
        Some(glyph) => glyph_eye(glyph, time, side),
        None => eye_outline(eyes, pose, side),
    })
}

/// Half its width and half its height.
fn extent_of(outline: &[Point]) -> Point {
    outline
        .iter()
        .fold([0.0; 2], |[width, height], [x, y]| [width.max(x.abs()), height.max(y.abs())])
}

/// Where the glint of an eye goes, and its radius.
fn spark_of([width, height]: Point, pose: &Pose, glyph: Option<Glyph>) -> [f64; 3] {
    if let Some(glyph) = glyph {
        return [-0.46, -0.42, if glyph == Glyph::Heart { 1.45 } else { 0.0 }];
    }

    let awake = clamp((height / width) * 2.0 - 1.0, 0.0, 1.0);
    let straight = clamp(1.0 - pose.arc.abs() * 2.0, 0.0, 1.0);

    [-0.26, -0.47, width.min(height) * 0.4 * awake * straight * pose.glint]
}

/// How far the eyes can go to either side from where they look. The edge
/// counts less the farther up or down it is, and `blur` rounds its corners
/// off, so the eyes never slide in jerks.
fn reach_from(edge: &[Point], [x, y]: Point, height: f64, blur: f64) -> f64 {
    let sum: f64 = edge
        .iter()
        .map(|[edge_x, edge_y]| {
            let away = (edge_y - y).abs();
            let cost = (edge_x - x).abs() + (away.powi(3) * 0.4) / height.powi(2);

            (-cost / blur).exp()
        })
        .sum();

    // A very thin logo can make every weight round to zero. In that case let
    // the measured room set the spacing, as it does for a closed gap.
    if sum == 0.0 { 0.0 } else { -sum.ln() * blur }
}

/// How the eyes are laid out on a body.
struct Layout {
    /// Middle of the face.
    face: Point,
    room: f64,
    /// How far the eyes go to either side.
    reach: f64,
    /// How far each of them is from the middle.
    apart: f64,
    /// How many times bigger than drawn they are.
    size: f64,
}

/// How many times bigger than drawn the eyes of a body are, before they grow.
pub(crate) fn scale_of(rig: &Rig) -> f64 {
    let boost = if rig.small { SMALL_BOOST } else { 1.0 };

    (rig.figure.mold.room + ROOMY) / (ROOMY * 2.0) * boost
}

impl Layout {
    fn of(rig: &Rig, body: &Body, pose: &Pose, extents: [Point; 2]) -> Self {
        let mold = &rig.figure.mold;
        let room = mold.room;
        let scale = scale_of(rig);
        let turn = (f64::from(mold.sides) * pose.roll).cos();
        let face = [mold.face[0], mold.face[1] * turn - LIFT * scale];
        let width = extents[0][0].max(extents[1][0]);
        let height = extents[0][1].max(extents[1][1]).max(TALL) * scale;
        let line = [face[0], face[1] - pose.pitch.sin() * room];
        let free = reach_from(&body.edge, line, (height * pose.grow).max(1.0), room * 0.08);
        let reach = free.max(room * 0.4);
        // As big as they can be while both of them fit.
        let grow = pose.grow.min((reach * 0.5) / (width * scale));

        Self {
            face,
            room,
            reach,
            apart: (GAP * rig.figure.gap).max(width * grow + APART) * scale,
            size: scale * grow,
        }
    }

    fn place(&self, body: &Body, pose: &Pose, [x, y]: Point) -> Point {
        let Self { face, room, reach, .. } = self;

        body.carry([
            face[0] + (x / reach + pose.yaw).sin() * reach,
            face[1] + (y / room - pose.pitch).sin() * room,
        ])
    }
}

fn ink_for(rig: &Rig) -> Ink {
    match rig.finish {
        Finish::Line => Ink::Color(rig.tones.base),
        Finish::Glass => Ink::Text,
        _ => Ink::Color(rig.tones.ink),
    }
}

/// Projects both eyes onto the moving body before choosing how to draw them.
pub(crate) fn face_of(
    rig: &Rig,
    body: &Body,
    pose: &Pose,
    gaze: &Gaze,
    glyph: Option<Glyph>,
) -> Face {
    let extents = [extent_of(&gaze[0]), extent_of(&gaze[1])];
    let layout = Layout::of(rig, body, pose, extents);
    let mut glints = Vec::new();
    let eyes = [0, 1].map(|eye| {
        let middle = SIDES[eye] * layout.apart.min(layout.reach);
        let facing = (middle / layout.reach + pose.yaw).cos();

        // An eye turned away from you.
        if facing < BEHIND {
            return Vec::new();
        }

        let size = layout.size;
        let [width, height] = extents[eye];
        let [spark_x, spark_y, spark] = spark_of(extents[eye], pose, glyph);
        let radius = spark * size * pose.puff;

        if radius >= FAINT {
            let at = [middle + width * spark_x * size, height * spark_y * size];
            let [cx, cy] = layout.place(body, pose, at);

            glints.push(Ellipse { cx, cy, rx: radius * facing, ry: radius });
        }

        gaze[eye]
            .iter()
            .map(|[x, y]| layout.place(body, pose, [middle + x * size, y * size]))
            .collect()
    });

    Face { eyes, ink: ink_for(rig), glints }
}
