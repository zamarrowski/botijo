//! What a plush is made of, as plain data: whoever draws it turns it into SVG
//! or into pixels.

use std::sync::LazyLock;

use super::tones::Tones;
use crate::{
    core::{
        color::{Rgb, coated},
        geometry::{Point, TAU, clamp, lerp, mix_points, whole},
        sculpt::RAYS,
    },
    motion::pose::Pose,
};

/// How wide a line is, in the units it is drawn in, and how much it covers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stroke {
    pub(crate) width: f64,
    pub(crate) opacity: f64,
}

/// Hairs that grow together on an edge, as an outline to fill. The edge goes
/// through the origin, to the right, and hair grows upwards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tuft {
    pub(crate) outline: &'static [Point],
    pub(crate) scale: f64,
    pub(crate) opacity: f64,
}

/// How far the longest hairs stick out of a body, and how far they swing.
pub(crate) const FLUFF: f64 = 4.8;
pub(crate) const SWING: f64 = 2.0;

const TUFT: &[Point] = &[
    [-2.7, 2.0],
    [-2.9, -1.8],
    [-2.1, 0.3],
    [-1.9, -2.0],
    [-1.5, -0.1],
    [-1.6, -1.4],
    [-0.9, 0.6],
    [-0.3, -1.6],
    [-0.3, 0.0],
    [0.0, -1.5],
    [0.3, 0.4],
    [0.7, -1.4],
    [0.9, 0.6],
    [0.9, -1.6],
    [1.5, 0.3],
    [1.4, -2.2],
    [2.1, -0.2],
    [2.4, -2.0],
    [2.7, 2.0],
];

/// Long hair, which swings loose. A small bot has none.
pub(crate) const WISP: Tuft = Tuft {
    outline: &[
        [-4.0, 2.0],
        [-4.6, -3.7],
        [-3.5, 0.3],
        [-4.1, -4.5],
        [-3.0, 0.2],
        [-2.7, -3.7],
        [-2.5, 0.1],
        [-2.6, -3.2],
        [-2.0, -0.1],
        [-2.4, -3.6],
        [-1.5, 0.0],
        [-0.7, -3.6],
        [-1.0, 0.5],
        [-1.3, -4.3],
        [-0.5, 0.0],
        [-0.2, -3.8],
        [0.0, 0.4],
        [-0.1, -4.4],
        [0.5, 0.6],
        [0.2, -4.0],
        [1.0, -0.1],
        [0.4, -3.6],
        [1.5, -0.3],
        [1.8, -3.0],
        [2.0, 0.0],
        [3.1, -3.4],
        [2.5, -0.3],
        [1.9, -4.2],
        [3.0, -0.2],
        [4.1, -3.4],
        [3.5, 0.4],
        [4.3, -4.7],
        [4.0, 2.0],
    ],
    scale: 1.0,
    opacity: 0.5,
};

/// Short hair for every point of the edge. It is larger on a small bot, to be
/// seen.
pub(crate) const fn tuft_of(small: bool) -> Tuft {
    if small {
        Tuft { outline: TUFT, scale: 1.7, opacity: 0.75 }
    } else {
        Tuft { outline: TUFT, scale: 1.0, opacity: 1.0 }
    }
}

/// How much of the way of the face the edge goes along with it.
pub(crate) const GRIP: f64 = 0.32;

/// The same for each patch of hair, from the one below to the one on top. What
/// is in front goes along with the face more than what is near the edge, as on
/// a ball that turns.
pub(crate) const GRIPS: [f64; 3] = [GRIP, 0.72, 0.95];

/// How much of it the light on the hair covers.
pub(crate) const SHEEN: f64 = 0.4;
/// How much darker the skin is than the hair that grows on it.
const SHADE: f64 = 0.25;

/// The colours of the skin that can be seen under the hair.
pub(crate) fn skin_of(tones: &Tones) -> Tones {
    let [lit, base, deep] =
        [tones.lit, tones.base, tones.deep].map(|tone| coated(tone, tones.dark, SHADE));

    Tones { lit, base, deep, ..*tones }
}

/// Short strokes with round ends that go along the edge of a sign, and look
/// like what sticks out of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Hem {
    /// How long each stroke and each gap is, over and over.
    pub(crate) dashes: &'static [f64],
    pub(crate) stroke: Stroke,
}

pub(crate) const HEM: Hem = Hem {
    dashes: &[0.15, 0.53, 0.14, 0.12, 0.08, 0.5],
    stroke: Stroke { width: 1.84, opacity: 0.85 },
};

/// A sign wears the same coat, only finer and in the light.
pub(crate) const FINE: f64 = 0.33;
pub(crate) const FINE_SHEEN: f64 = 0.48;

pub(crate) fn fine_hair_of(colors: &Tones) -> Rgb {
    coated(colors.lit, Rgb::WHITE, 0.35)
}

/// A coat drawn over and over, each time turned a bit more.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Patch {
    /// Hair is drawn larger than it is, so no number needs decimals.
    pub(crate) scale: f64,
    /// How wide a hair is before that.
    pub(crate) thick: f64,
    /// Degrees that each layer is turned.
    pub(crate) turns: Vec<f64>,
}

/// Scale, thickness and layers. Thin hairs are far quicker to draw.
const PATCHES: [(f64, f64, u32); 3] = [(0.2, 1.75, 4), (0.174, 1.943, 3), (0.076, 3.616, 1)];
/// How much each layer of hair is turned from the one below.
const LAYER_TURN: u32 = 256;
/// A small bot has less hair, but thicker, or it would look shaved.
const SMALL_HAIR: f64 = 2.3;

/// The same coat three times, smaller and smaller, as [`GRIPS`] are.
pub(crate) fn patches_of(small: bool) -> [Patch; 3] {
    let mut first = 0;

    PATCHES.map(|(scale, thick, layers)| {
        let layers = first..first + if small { layers.div_ceil(2) } else { layers };

        first = layers.end;

        Patch {
            scale,
            thick: if small { thick * SMALL_HAIR } else { thick },
            turns: layers.map(|layer| f64::from(layer * LAYER_TURN % 360)).collect(),
        }
    })
}

/// How far a coat can slide before it leaves part of the body bald.
const SLIDE: f64 = 22.0;

/// How far the face goes over the body as it turns.
pub(crate) fn slide_of(pose: &Pose, room: f64) -> Point {
    [clamp(pose.yaw.sin() * room, -SLIDE, SLIDE), clamp(-pose.pitch.sin() * room, -SLIDE, SLIDE)]
}

/// How uneven the distances between tufts are.
pub(crate) const MESS: f64 = 0.4;

/// The same edge with its points at like distances, so that hair grows all
/// around it, but not in rows. They run along the edge towards `shift`, as they
/// would on a ball that turns. They are measured on the resting body: when it
/// is squashed, every tuft stays where it was.
pub(crate) fn evenly(
    edge: &[Point; RAYS],
    radii: &[f64; RAYS],
    [right, down]: Point,
    mess: f64,
) -> [Point; RAYS] {
    let count = RAYS as f64;
    let angle = (TAU / count).cos();
    let lengths: [f64; RAYS] = std::array::from_fn(|ray| {
        let [radius, next] = [radii[ray], radii[(ray + 1) % RAYS]];

        (radius.powi(2) + next.powi(2) - 2.0 * radius * next * angle).sqrt()
    });
    let whole: f64 = lengths.iter().sum();
    let mut ray = 0;
    let mut start = 0.0;

    std::array::from_fn(|tuft| {
        let tuft = tuft as f64;
        let part = (tuft + 0.5 + mess * tuft.powi(2).sin()) / count;
        let way = part * TAU;
        let along = part * whole + down * way.cos() - right * way.sin();

        while along < start {
            ray = (ray + RAYS - 1) % RAYS;
            start -= lengths[ray];
        }

        while along > start + lengths[ray] {
            start += lengths[ray];
            ray = (ray + 1) % RAYS;
        }

        mix_points(edge[ray], edge[(ray + 1) % RAYS], (along - start) / lengths[ray])
    })
}

/// Moves every point of an edge outwards. They go around clockwise.
pub(crate) fn shifted(edge: &[Point; RAYS], amount_at: impl Fn(usize) -> f64) -> [Point; RAYS] {
    std::array::from_fn(|index| {
        let [x, y] = edge[index];
        let before = edge[(index + RAYS - 1) % RAYS];
        let after = edge[(index + 1) % RAYS];
        let [right, down] = [after[0] - before[0], after[1] - before[1]];
        let length = right.hypot(down);
        let amount = amount_at(index) / if length > 0.0 { length } else { 1.0 };

        [x + down * amount, y - right * amount]
    })
}

/// A sequence that looks random, and is the same wherever it is started.
pub(crate) struct Random(u64);

impl Random {
    const LARGEST: u64 = (1 << 31) - 1;

    pub(crate) const fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub(crate) fn between(&mut self, from: f64, to: f64) -> f64 {
        self.0 = self.0 * 16_807 % Self::LARGEST;

        lerp(from, to, self.0 as f64 / Self::LARGEST as f64)
    }
}

/// Where a step that long takes you, without decimals.
pub(crate) fn step(angle: f64, length: f64) -> Point {
    [whole(angle.cos() * length), whole(angle.sin() * length)]
}

/// Found by trying many: with these, the coat covers a body most evenly.
const SEED: u64 = 79;
const TURN: f64 = 4.587;
const LOCKS: usize = 100;
const FEW_LOCKS: usize = 48;
const HAIRS: usize = 4;
const REACH: f64 = 270.0;

/// A few hairs of a coat as a single line, which goes out to the tip of a hair
/// and back for the next.
pub(crate) type Lock = [Point; HAIRS * 2 + 1];

fn lock_of(any: &mut Random, root: Point, way: f64, out: f64) -> Lock {
    let mut lock = [root; HAIRS * 2 + 1];

    for hair in 0..HAIRS {
        let [x, y] = lock[hair * 2];
        let bend = (hair as f64 - 1.5) * 0.12 + any.between(-0.24, 0.24);
        let [right, down] = step(way + bend, lerp(43.0, 66.0, out) * any.between(0.6, 1.2));
        let [aside, along] = step(way + TAU / 4.0, any.between(2.0, 6.0));

        lock[hair * 2 + 1] = [x + right, y + down];
        lock[hair * 2 + 2] = [x + aside, y + along];
    }

    lock
}

/// Locks that lie away from the middle, longer and neater the farther they are.
fn comb(count: usize) -> Vec<Lock> {
    let mut any = Random::new(SEED);

    (0..count)
        .map(|index| {
            let index = index as f64;
            let out = ((index + any.between(0.0, 1.0)) / count as f64).sqrt();
            let angle = index * TURN;
            let mess = lerp(1.8, 0.3, out);
            let way = angle + any.between(-mess, mess);

            lock_of(&mut any, step(angle, out * REACH), way, out)
        })
        .collect()
}

/// The hair of a patch, before it is scaled. Every bot wears the same coat, so
/// it is only combed once.
pub(crate) fn coat_of(small: bool) -> &'static [Lock] {
    static COAT: LazyLock<Vec<Lock>> = LazyLock::new(|| comb(LOCKS));
    static SMALL_COAT: LazyLock<Vec<Lock>> = LazyLock::new(|| comb(FEW_LOCKS));

    if small { &SMALL_COAT } else { &COAT }
}
