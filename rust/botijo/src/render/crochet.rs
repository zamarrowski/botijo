//! What a knitted body is made of, as plain data: whoever draws it turns it
//! into SVG or into pixels.

use std::f64::consts::PI;

use super::{
    body::sag_at,
    fur::{Hem, Stroke, shifted},
    rig::Rig,
};
use crate::{
    core::{
        geometry::{Point, TAU, clamp, lerp},
        mold::Mold,
        sculpt::{DIRECTIONS, RAYS},
    },
    motion::pose::Pose,
};

/// What stitches are drawn for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Take {
    /// A picture of its own. Rounds with as many stitches share them, so each
    /// one is only written once.
    Still,
    /// One of the frames of a film, which has to have the same stitches as the
    /// others.
    Film,
    /// A bot that is drawn over and over while it moves. Each round has its own
    /// stitches, which fit those around it.
    #[cfg_attr(not(feature = "paint"), allow(dead_code, reason = "only pixels need it"))]
    Live,
}

/// A stitch is a V of two strands. These are the corners of the right one, and
/// the line that its fibres follow, in parts of a stitch.
const STRAND: [Point; 4] = [[0.05, 0.96], [-0.02, -0.18], [0.45, -1.0], [0.52, 0.14]];
const FIBRE: [Point; 2] = [[0.13, 0.48], [0.39, -0.52]];

/// How many stitches fit in half a round. The rest only vary in size.
pub(crate) const COUNTS: [usize; 3] = [13, 8, 5];
/// Of a stitch, in [tenths](TENTH), so that no number needs decimals.
pub(crate) const WIDTH: f64 = 108.0;
pub(crate) const HEIGHT: f64 = 83.0;
pub(crate) const TENTH: f64 = 0.1;
/// On a small bot they are larger, or nobody would see them.
const LARGE: f64 = 1.55;

const QUARTER: f64 = TAU / 4.0;

/// Rounds look flatter the closer they are to the top and to the bottom.
const BEND: f64 = 0.85;
const SLOPE: f64 = 1.3;

const fn scale_of(small: bool) -> f64 {
    if small { LARGE * TENTH } else { TENTH }
}

/// A round of stitches, and the place it takes on the body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Round {
    /// How many stitches it has in half a turn.
    pub(crate) count: usize,
    pub(crate) middle: Point,
    /// Half of its width.
    pub(crate) half: f64,
    pub(crate) tall: f64,
    /// How much wider it gets on its way down, and how far to the right.
    flare: Point,
}

/// A corner of a strand before its round gives it a place: how far across and
/// down it is, from -1 to 1, and where it is in its own stitch.
type Spot = [f64; 3];

impl Round {
    /// A round around the origin, with stitches as large as they are made.
    pub(crate) fn plain(count: usize) -> Self {
        let half = (WIDTH * count as f64) / PI;

        Self { count, middle: [0.0; 2], half, tall: HEIGHT, flare: [0.0; 2] }
    }

    fn place(&self, [across, down, level]: Spot) -> Point {
        let Self { middle: [x, y], half, tall, flare: [wider, aside], .. } = self;

        [x + aside * level + across * (half + wider * level), y + down * tall]
    }
}

/// The yarn of some rounds.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Yarn {
    /// Outlines of both strands of each stitch. Their corners bend them, as
    /// [`quads`](crate::quads) says.
    pub(crate) strands: Vec<[Point; 4]>,
    /// The lines that the fibres of each strand follow. See [`TWIST`]. A small
    /// bot has none.
    pub(crate) fibres: Vec<[Point; 2]>,
}

/// A stitch of a round that goes around a ball.
struct Stitch {
    /// How far around it is from the front.
    middle: f64,
    width: f64,
    /// How far down the front of its round goes.
    tip: f64,
}

impl Stitch {
    fn spot(&self, [aside, down]: Point) -> Spot {
        let angle = clamp(self.middle + aside * self.width, -QUARTER, QUARTER);
        // What is behind the body lies flat on its edge, where it does not show.
        let is_hidden = self.middle.abs() > QUARTER + self.width / 2.0;
        let bent = if is_hidden { 0.0 } else { down + angle.cos() * self.tip };

        [angle.sin(), bent, down]
    }

    /// The right strand and the left one, which is the same seen in a mirror.
    fn strands<const N: usize>(&self, corners: &[Point; N]) -> [[Spot; N]; 2] {
        let right = corners.map(|corner| self.spot(corner));
        let mut left = corners.map(|[aside, down]| self.spot([-aside, down]));

        // Both have to go around the same way, or they would cancel out.
        left.reverse();

        [right, left]
    }
}

/// How the stitches of a body go around, turned and tipped along with its face.
/// As long as it stays the same, so do they.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Weave {
    take: Take,
    small: bool,
    /// How far stitches go around the body.
    turn: f64,
    /// How far down the front of a round goes, in rounds.
    tip: f64,
    melt: f64,
    sag: f64,
    /// The same as `tip`, for where rounds go instead of for how they bend.
    nod: f64,
    /// How soon a round makes room for a wider part of the body.
    slope: f64,
    /// Rounds out of sight, above and below, that show up when the body tips
    /// over.
    spare: [f64; 2],
}

/// Stitches keep up with the eyes, which go around a smaller ball.
const PACE: f64 = 0.65;
/// We see every bot a bit from above.
const ABOVE: f64 = 0.1;
/// A film has to draw at once all that it shows at some time.
const FILM_SPARE: f64 = 3.0;
/// How far a film turns the stitches, at most.
const SWAY: f64 = 0.7;

/// How far to the side a bot looks, also when it has its back to us. The rest of
/// a turn goes around its body, or one that has rolled would go head over heels.
fn aside_of(yaw: f64) -> f64 {
    if yaw.abs() > QUARTER { yaw.sin().asin() } else { yaw }
}

/// The rounds that a body needs out of sight to tip over that much.
fn spare_for(nod: f64) -> f64 {
    1.0 + nod.max(0.0).ceil()
}

/// Rounds to each side of the middle, at most. No body needs nearly as many, but
/// one that melts out of all proportion would never end.
const MOST: f64 = 60.0;

/// What rounds have to cover, and how they are spread over it.
struct Front {
    edge: [Point; RAYS],
    top: f64,
    /// Half of its height.
    high: f64,
    /// How much of a turn each round takes, seen as if it were a ball.
    angle: f64,
    /// How many rounds there are from the middle to each end.
    most: f64,
    /// How far it tips over.
    lean: f64,
}

impl Front {
    fn of(mold: &Mold, weave: &Weave) -> Self {
        let edge: [Point; RAYS] = std::array::from_fn(|ray| {
            DIRECTIONS[ray].map(|axis| axis * lerp(mold.radii[ray], mold.size, weave.melt))
        });
        let top = edge.iter().map(|point| point[1]).fold(f64::INFINITY, f64::min);
        let bottom = edge.iter().map(|point| point[1]).fold(f64::NEG_INFINITY, f64::max);
        let high = (bottom - top) / 2.0;
        let angle = (HEIGHT * scale_of(weave.small) * BEND.sin()) / high;

        Self {
            edge,
            top,
            high,
            angle,
            most: (BEND / angle).ceil().min(MOST),
            lean: clamp(weave.nod * angle, -1.0, 1.0).asin(),
        }
    }

    /// How far down a round begins, on a body that leans that much.
    fn level_of(&self, row: f64, lean: f64) -> f64 {
        self.top + self.high * (1.0 + (row * self.angle + lean).sin() / BEND.sin())
    }

    /// Where a round begins and ends from side to side. It covers the widest
    /// part between two levels, and makes room for what comes near them.
    fn sides_between(&self, from: f64, to: f64, slope: f64) -> [f64; 2] {
        self.edge.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[left, right], [x, down]| {
            let away = (from - down).max(down - to).max(0.0) * slope;

            [left.min(x + away), right.max(x - away)]
        })
    }
}

/// How many stitches a round has, if that many would fit in it.
fn count_for(fit: f64) -> usize {
    let [many, some, few] = COUNTS;
    let is_past = |count: usize, next: usize| ((count * next) as f64) < fit.powi(2);

    if is_past(many, some) {
        many
    } else if is_past(some, few) {
        some
    } else {
        few
    }
}

/// Each round ends where the next one begins, or there would be a step.
fn join(rounds: &mut [Round]) {
    let apart = rounds.to_vec();

    for (row, round) in rounds.iter_mut().enumerate() {
        let above = row.checked_sub(1).map_or(&apart[row], |above| &apart[above]);
        let below = apart.get(row + 1).unwrap_or(&apart[row]);

        round.flare = [(below.half - above.half) / 2.0, (below.middle[0] - above.middle[0]) / 2.0];
    }
}

impl Weave {
    pub(crate) fn of(rig: &Rig, pose: &Pose, take: Take) -> Self {
        let Pose { roll, yaw, pitch, melt, sag, .. } = *pose;
        let sway = yaw.sin() * PACE;
        let aside = aside_of(yaw);
        let (spin, around) = match take {
            Take::Film => (sway, 0.0),
            _ => (aside - yaw.sin() + sway, yaw - aside),
        };
        let rise = ABOVE - pitch.sin();
        let in_rounds = rig.figure.mold.room / HEIGHT / scale_of(rig.small);
        // The face stays upright, however much the body rolls under it.
        let turn = around + spin * roll.cos() + rise * roll.sin();
        let tip = (rise * roll.cos() - spin * roll.sin()) * in_rounds;
        // Rounds that share their stitches never tip over, but get in each
        // other's way, so that nothing shows between them.
        let (nod, slope) = match take {
            Take::Still => (ABOVE * in_rounds, SLOPE / (1.0 + tip.abs())),
            Take::Film => (ABOVE * in_rounds, SLOPE / 2.0),
            Take::Live => (tip, SLOPE),
        };
        let spare = if take == Take::Film { [FILM_SPARE; 2] } else { [tip, -tip].map(spare_for) };

        Self { take, small: rig.small, turn, tip, melt, sag, nod, slope, spare }
    }

    /// The rounds that cover a body, however much it melts or sags. They go on
    /// its fabric, before it stretches and turns with the body.
    pub(crate) fn rounds(&self, mold: &Mold) -> Vec<Round> {
        let front = Front::of(mold, self);
        let [over, under] = self.spare;
        let first = (-front.most - over).max(-MOST);
        let last = (front.most + under).min(MOST);
        let mut rounds: Vec<Round> = (first as i32..last as i32)
            .filter_map(|row| self.round_at(&front, f64::from(row)))
            .collect();

        join(&mut rounds);
        rounds
    }

    fn round_at(&self, front: &Front, row: f64) -> Option<Round> {
        let inside = clamp(row, -front.most, front.most - 1.0);
        let [from, to] = [inside, inside + 1.0].map(|row| front.level_of(row, 0.0));
        let [left, right] = front.sides_between(from, to, self.slope);
        // What comes to the front as the body tips over looks taller there.
        let [above, below] = [row, row + 1.0].map(|row| front.level_of(row, front.lean));
        let tall = below - above;
        let y = f64::midpoint(above, below);
        let half = ((right - left) / 2.0) * sag_at(self.sag, y);
        let fit = (half * PI) / WIDTH / scale_of(self.small);

        (half > 0.0 && tall > 0.0).then(|| Round {
            count: count_for(fit),
            middle: [f64::midpoint(left, right), y - self.nod * tall],
            half,
            tall,
            flare: [0.0; 2],
        })
    }

    /// Both strands of each stitch that can be seen of a round with that many,
    /// or whatever goes along with them.
    fn spots<const N: usize>(&self, count: usize, corners: &[Point; N]) -> Vec<[Spot; N]> {
        let Self { turn, tip, .. } = *self;
        let width = PI / count as f64;
        let reach = QUARTER + width / 2.0;
        let [from, to] = if self.take == Take::Film {
            [-reach - SWAY, reach + SWAY]
        } else {
            [-reach - turn, reach - turn]
        };
        let first = (from / width).ceil();

        // There are always fewer of them than in a whole turn.
        (0..count * 2)
            .map(|index| (first + index as f64) * width)
            .take_while(|around| *around < to)
            .flat_map(|around| Stitch { middle: around + turn, width, tip }.strands(corners))
            .collect()
    }

    /// All the yarn of some rounds.
    pub(crate) fn knit(&self, rounds: &[Round]) -> Yarn {
        let mut yarn = Yarn::default();

        for count in COUNTS {
            let alike = || rounds.iter().filter(|round| round.count == count);

            if alike().next().is_none() {
                continue;
            }

            let strands = self.spots(count, &STRAND);
            let fibres = if self.small { Vec::new() } else { self.spots(count, &FIBRE) };

            for round in alike() {
                let place = |spot: Spot| round.place(spot);

                yarn.strands.extend(strands.iter().map(|strand| strand.map(place)));
                yarn.fibres.extend(fibres.iter().map(|fibre| fibre.map(place)));
            }
        }

        yarn
    }
}

/// Some of the fibres twisted into each strand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Twist {
    /// Whether they are in the light or in the shade.
    pub(crate) is_lit: bool,
    /// How far to the right of their line they go, once it is on the body.
    pub(crate) aside: f64,
    /// Its width is in [tenths](TENTH).
    pub(crate) stroke: Stroke,
}

/// From the one below to the one on top.
pub(crate) const TWIST: [Twist; 3] = [
    Twist { is_lit: false, aside: 1.05, stroke: Stroke { width: 2.8, opacity: 0.42 } },
    Twist { is_lit: false, aside: 0.1, stroke: Stroke { width: 2.8, opacity: 0.36 } },
    Twist { is_lit: true, aside: -0.9, stroke: Stroke { width: 4.5, opacity: 0.55 } },
];

/// How far the loops stick out of the edge of a body.
const BUMP: f64 = 0.8;

/// The outline of the loops, one bump for every other point.
pub(crate) fn looped(edge: &[Point; RAYS]) -> [Point; RAYS] {
    shifted(edge, |index| if index % 2 == 1 { BUMP } else { -BUMP })
}

/// The loops along the edge of a sign.
pub(crate) const HEM: Hem =
    Hem { dashes: &[0.64, 1.25], stroke: Stroke { width: 1.24, opacity: 0.85 } };

/// The lines that fibres follow in the stitch that covers a sign. It is flat,
/// as it is too small to go around, and it is as large as [`WIDTH`] and
/// [`HEIGHT`] say until [`FINE`] scales it. There is one next to the other.
pub(crate) const SWATCH: [[Point; 2]; 2] =
    [[[68.0, 81.0], [96.0, -2.0]], [[40.0, 81.0], [12.0, -2.0]]];
/// The stitches of a sign are less than half as large as those of a body.
pub(crate) const FINE: f64 = 0.046;
/// How much wider than on a body its fibres are.
pub(crate) const BOLD: f64 = 1.5;
/// How dark it gets [between its strands](GAPS).
pub(crate) const GAP_SHADE: f64 = 0.8;
/// What is left between the strands of that stitch and those around it: three
/// outlines with straight sides.
#[cfg_attr(not(feature = "paint"), allow(dead_code, reason = "only pixels need it"))]
pub(crate) const GAPS: [&[Point]; 3] = [
    &[
        [50.0, 0.0],
        [43.0, 17.0],
        [52.0, 60.0],
        [50.0, 83.0],
        [58.0, 83.0],
        [56.0, 60.0],
        [65.0, 17.0],
        [58.0, 0.0],
    ],
    &[[0.0, 0.0], [3.0, 0.0], [2.0, 20.0], [11.0, 62.0], [4.0, 83.0], [0.0, 83.0]],
    &[[108.0, 0.0], [105.0, 0.0], [106.0, 20.0], [97.0, 62.0], [104.0, 83.0], [108.0, 83.0]],
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        core::{geometry::whole, shapes::Shape},
        drawing::Drawing,
        options::Options,
        render::finishes::Finish,
    };

    /// The yarn of a bear that moves: how many strands and how many lines of
    /// fibres there are, and in tenths, the first corner of the strands at each
    /// quarter of the way.
    fn knit_of(size: f64, change: impl FnOnce(&mut Pose)) -> (usize, usize, [Point; 3]) {
        let options = Options::new("ada").shape(Shape::Bear).finish(Finish::Crochet).size(size);
        let Drawing { rig, pose, .. } = Drawing::posed(&options, 0.0, |pose| {
            *pose = Pose::default();
            change(pose);
        });
        let weave = Weave::of(&rig, &pose, Take::Live);
        let Yarn { strands, fibres } = weave.knit(&weave.rounds(&rig.figure.mold));
        let corners = [1, 2, 3].map(|part| strands[strands.len() * part / 4][0]);

        (strands.len(), fibres.len(), corners.map(|corner| corner.map(|axis| whole(axis * 10.0))))
    }

    fn turn(pose: &mut Pose) {
        pose.yaw = 0.8;
        pose.pitch = -0.5;
    }

    fn roll(pose: &mut Pose) {
        pose.roll = 1.2;
        pose.yaw = -0.6;
        pose.pitch = 0.4;
        pose.sag = 0.5;
        pose.melt = 0.3;
    }

    /// Turns its back after it has rolled.
    fn spin(pose: &mut Pose) {
        pose.roll = 2.1;
        pose.yaw = 2.6;
    }

    /// All these numbers come from the web.
    #[test]
    fn should_knit_a_body_that_moves_as_the_web_does() {
        assert_eq!(
            [|_: &mut Pose| {}, turn, roll, spin].map(|change| knit_of(64.0, change)),
            [
                (318, 318, [[285.0, -150.0], [125.0, 185.0], [336.0, -27.0]]),
                (354, 354, [[-336.0, 151.0], [-16.0, -443.0], [-147.0, 102.0]]),
                (346, 346, [[-394.0, 81.0], [-352.0, 264.0], [-65.0, -298.0]]),
                (324, 324, [[343.0, -231.0], [292.0, 150.0], [-289.0, 286.0]]),
            ]
        );
    }

    #[test]
    fn should_knit_a_small_body_with_larger_stitches_and_no_fibres() {
        assert_eq!(
            [|_: &mut Pose| {}, turn, roll, spin].map(|change| knit_of(32.0, change)),
            [
                (180, 0, [[-72.0, -340.0], [-351.0, 78.0], [-70.0, 255.0]]),
                (198, 0, [[235.0, -342.0], [-19.0, 61.0], [-179.0, 448.0]]),
                (162, 0, [[-282.0, 152.0], [-86.0, 311.0], [-36.0, -285.0]]),
                (186, 0, [[164.0, -293.0], [-359.0, 74.0], [-178.0, 439.0]]),
            ]
        );
    }

    /// The strands of a round in a film, at some moment of it.
    fn film_of(yaw: f64) -> Vec<[Point; 4]> {
        let options = Options::new("ada").finish(Finish::Crochet);
        let Drawing { rig, pose, .. } = Drawing::posed(&options, 0.0, |pose| pose.yaw = yaw);

        Weave::of(&rig, &pose, Take::Film).knit(&[Round::plain(COUNTS[0])]).strands
    }

    /// There is no way to go from a frame to the next if they are not as many.
    #[test]
    fn should_have_as_many_stitches_in_every_frame_of_a_film() {
        let [front, aside] = [0.0, 0.8].map(film_of);
        let takes_no_room = |strand: &[Point; 4]| strand.iter().all(|corner| *corner == strand[0]);

        assert_eq!(front.len(), aside.len());
        assert!(aside.iter().any(takes_no_room));
    }

    #[test]
    fn should_leave_no_side_bare_when_a_film_turns() {
        let half = Round::plain(COUNTS[0]).half;
        let strands = film_of(1.2);
        let reaches = |side: f64| strands.as_flattened().iter().any(|[x, _]| *x == side * half);

        assert!(reaches(-1.0) && reaches(1.0));
    }
}
