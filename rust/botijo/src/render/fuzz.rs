//! What needle-felted wool is made of, as plain data: whoever draws it turns it
//! into SVG or into pixels.

use std::sync::LazyLock;

use super::fur::{Random, Stroke, shifted, step};
use crate::core::{
    geometry::{Point, TAU, lerp, whole},
    sculpt::RAYS,
};

/// A fine fibre that curls on its way out: where it starts, the point that
/// bends it and where it ends. Fluff is drawn in [tenths](TENTH).
pub(crate) type Fibre = [Point; 3];

/// Fluff is drawn in tenths, so that no number needs decimals.
pub(crate) const TENTH: f64 = 0.1;
/// On a small bot it is larger, or nobody would see it.
const LARGE: f64 = 0.17;

const CURL: f64 = 0.8;

fn fibre_of(any: &mut Random, root: Point, way: f64, length: f64) -> Fibre {
    let bend = step(way + any.between(-CURL, CURL), length * 0.58);
    let tip = step(way, length);

    [root, [root[0] + bend[0], root[1] + bend[1]], [root[0] + tip[0], root[1] + tip[1]]]
}

/// How far the fibres of a patch are from its middle, at most.
const REACH: f64 = 165.0;
/// Nobody would tell so many apart on a small bot: it has half of them.
const FIBRES: usize = 200;

fn tangle(count: usize) -> Vec<Fibre> {
    let mut any = Random::new(3);

    (0..count)
        .map(|index| {
            let root = step(index as f64, any.between(0.0, 1.0).sqrt() * REACH);
            let way = any.between(0.0, TAU);
            let length = any.between(14.0, 34.0);

            fibre_of(&mut any, root, way, length)
        })
        .collect()
}

/// The fibres of a patch, around its middle. Every bot is covered with the same
/// one, so it is only tangled once.
pub(crate) fn patch_of(small: bool) -> &'static [Fibre] {
    static PATCH: LazyLock<Vec<Fibre>> = LazyLock::new(|| tangle(FIBRES));
    static SMALL_PATCH: LazyLock<Vec<Fibre>> = LazyLock::new(|| tangle(FIBRES / 2));

    if small { &SMALL_PATCH } else { &PATCH }
}

fn loosen(count: usize, longest: f64) -> Vec<Fibre> {
    let mut any = Random::new(11);

    (0..count)
        .map(|index| {
            let side = ((index as f64 + any.between(0.0, 1.0)) * 2.0) / count as f64 - 1.0;
            // Both sides grow deeper, or they would stick out where the edge bends.
            let depth = any.between(1.0, 12.0) + side.powi(2) * 8.0;
            let way = any.between(-0.9, 0.9) - TAU / 4.0;
            // Long enough to come out, or nobody would see it.
            let length = lerp(depth * 0.5 + 8.0, longest, any.between(0.0, 1.0).powi(2));

            fibre_of(&mut any, [whole(side * 30.0), whole(depth)], way, length)
        })
        .collect()
}

/// Loose fibres that stand on end on every point of an edge, which goes through
/// the origin, to the right. Only a few of them are long.
pub(crate) fn fluff_of(small: bool) -> &'static [Fibre] {
    static FLUFF: LazyLock<Vec<Fibre>> = LazyLock::new(|| loosen(48, 52.0));
    static SMALL_FLUFF: LazyLock<Vec<Fibre>> = LazyLock::new(|| loosen(12, 40.0));

    if small { &SMALL_FLUFF } else { &FLUFF }
}

/// How those fibres are drawn, with round ends.
pub(crate) const fn fluff_stroke(small: bool) -> Stroke {
    Stroke { width: if small { 5.0 } else { 1.9 }, opacity: 0.75 }
}

/// The side of a square of felt. Its patches join those of the next one.
pub(crate) const TILE: f64 = 22.0;
/// The felt under the fluff is made of dark fibres...
pub(crate) const FELT_SHADE: Stroke = Stroke { width: 5.5, opacity: 0.15 };
/// ...under others in the light. Those are the same a quarter of a turn away,
/// so that they still join on all sides, but no fibre covers another.
pub(crate) const FELT_SHINE: Stroke = Stroke { width: 3.6, opacity: 0.28 };

/// Where the patches of a square of felt go, in tenths: one in the middle and
/// one around it in each direction, for the fibres that come from there.
pub(crate) fn tiles() -> impl Iterator<Item = Point> {
    const AROUND: [f64; 3] = [-TILE / TENTH, 0.0, TILE / TENTH];

    AROUND.into_iter().flat_map(|x| AROUND.map(|y| [x, y]))
}

/// The body is a bit smaller, so that with its fluff it is as large as others.
const TRIM: f64 = 1.4;
/// Its edge is a bit uneven, so no two tufts grow quite the same way.
const MESS: f64 = 0.3;

pub(crate) fn fuzz_edge(edge: &[Point; RAYS]) -> [Point; RAYS] {
    shifted(edge, |index| MESS * ((index * index) as f64 * 1.7).sin() - TRIM)
}

/// The edge fades away among the fluff that grows on it: each of these strokes
/// goes along it and covers a bit more.
pub(crate) const SOFT: [Stroke; 3] = [
    Stroke { width: 0.8, opacity: 0.5 },
    Stroke { width: 1.6, opacity: 0.35 },
    Stroke { width: 2.6, opacity: 0.2 },
];

/// Fluff has some light all around, too little to hide its fibres.
pub(crate) const HALO: [Stroke; 2] =
    [Stroke { width: 10.0, opacity: 0.05 }, Stroke { width: 4.5, opacity: 0.08 }];

/// Patches of fluff that go around a body together.
struct Ring {
    patches: usize,
    /// How many there are on a small bot, where each one is larger.
    few: usize,
    /// How far from the middle of the body they are.
    far: f64,
}

/// From near the edge to the front. Found by trying many: these leave no bald
/// spot, however it turns.
const RINGS: [Ring; 3] = [
    Ring { patches: 11, few: 5, far: 41.0 },
    Ring { patches: 6, few: 3, far: 23.0 },
    Ring { patches: 3, few: 1, far: 15.0 },
];

/// How much of the way of the face each ring goes along with it. What is in
/// front moves the most, as on a ball that turns.
pub(crate) const GRIPS: [f64; 3] = [0.34, 0.58, 0.87];

/// How much flatter fluff looks at the edge, as on the side of a ball.
const FLAT: f64 = 0.15;

/// Where a patch of fluff goes. The last one of its moves is the first that is
/// done to it: it spins, it is scaled, it moves to the right and then it goes
/// around the middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    /// Degrees around the middle of the body.
    pub(crate) around: f64,
    /// How far it is from there.
    pub(crate) far: f64,
    /// Its scale, away from the middle and across.
    pub(crate) scale: [f64; 2],
    /// Degrees around its own middle, so that no two look the same.
    pub(crate) spin: f64,
}

fn places(count: usize, far: f64, size: f64, first: usize) -> impl Iterator<Item = Place> {
    let flat = size * (1.0 - FLAT * (far / RINGS[0].far).powi(2));

    (0..count).map(move |index| Place {
        around: whole((index as f64 / count as f64) * 360.0 + first as f64 * 57.0),
        far,
        scale: [flat, size],
        spin: ((first + index) * 115) as f64,
    })
}

/// The patches of each ring, which goes where that part of the body goes.
pub(crate) fn rings_of(small: bool) -> [Vec<Place>; 3] {
    let size = if small { LARGE } else { TENTH };
    let mut first = 0;

    RINGS.map(|Ring { patches, few, far }| {
        let count = if small { few } else { patches };
        let ring = places(count, far, size, first).collect();

        first += count;
        ring
    })
}

/// The fibres of those patches catch the light.
pub(crate) const fn fuzz_stroke(small: bool) -> Stroke {
    if small { Stroke { width: 4.6, opacity: 0.4 } } else { Stroke { width: 1.9, opacity: 0.6 } }
}

/// The same fluff on a sign, only finer.
pub(crate) fn lint() -> impl Iterator<Item = Place> {
    places(6, 11.0, 0.06, 0).chain(places(3, 5.0, 0.06, 6))
}

/// On a sign there are dark fibres...
pub(crate) const LINT_SHADE: Stroke = Stroke { width: 6.0, opacity: 0.16 };
/// ...under the same ones in the light, [turned](LINT_TURN)...
pub(crate) const LINT_SHINE: Stroke = Stroke { width: 2.8, opacity: 0.55 };
/// ...this many degrees.
pub(crate) const LINT_TURN: f64 = 75.0;
/// A small sign only has those in the light.
pub(crate) const SMALL_LINT: Stroke = Stroke { width: 4.0, opacity: 0.42 };

/// How many fibres grow along each unit of the edge of a sign.
const DENSE: f64 = 2.2;
const SPARSE: f64 = 0.8;

/// Short fibres all along the edge of a sign, which goes around clockwise.
pub(crate) fn hem_of(edge: &[Point], small: bool) -> Vec<Fibre> {
    let density = if small { SPARSE } else { DENSE };
    let mut any = Random::new(5);
    let mut hem = Vec::new();
    let mut growing = 0.0;

    for (index, [x, y]) in edge.iter().enumerate() {
        let [to_x, to_y] = edge[(index + 1) % edge.len()];
        let [right, down] = [to_x - x, to_y - y];

        growing += right.hypot(down) * density;

        while growing >= 1.0 {
            let along = any.between(0.0, 1.0);
            let root = [whole((x + right * along) / TENTH), whole((y + down * along) / TENTH)];
            let way = (-right).atan2(down) + any.between(-1.0, 1.0);
            let length = lerp(6.0, 24.0, any.between(0.0, 1.0).powi(2));

            hem.push(fibre_of(&mut any, root, way, length));
            growing -= 1.0;
        }
    }

    hem
}

/// How those fibres are drawn, with round ends.
pub(crate) const fn hem_stroke(small: bool) -> Stroke {
    Stroke { width: if small { 3.2 } else { 2.0 }, opacity: 0.8 }
}
