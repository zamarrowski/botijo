use crate::{
    core::geometry::{Point, mix_points},
    drawing::quads,
};

/// An eye as a polygon, with the box around it.
#[derive(Clone, Debug)]
struct Eye {
    points: Vec<Point>,
    low: Point,
    high: Point,
}

/// The eyes of a bot on a grid, be it of pixels or of dots, where each square
/// measures 1 each way.
#[derive(Clone, Debug, Default)]
pub(super) struct Eyes(Vec<Eye>);

/// Places checked in each dot, across and down.
const CHECKS: usize = 6;
/// How much of a dot has to be eye for all of it to be, next to the dot that
/// has the most. A thin line covers none of them, but it has to show.
const SHARE: f64 = 0.49;
/// The same for open eyes with fewer dots than `ROUND` across or down. Without
/// its corners, a round eye of 3 × 4 is a plus sign.
const OPEN_SHARE: f64 = 0.18;
const ROUND: i32 = 4;
/// How much of its box an open eye takes. An oval takes 0.79, and a smile or a
/// frown less than this.
const OPEN: f64 = 0.72;
/// How far apart the same dot of two eyes can be if they are meant to be equal.
const ALIKE: f64 = 0.4;

fn eye_of(outline: &[Point], place: impl Fn(Point) -> Point) -> Option<Eye> {
    let (start, curves) = quads(outline)?;
    let mut points = Vec::with_capacity(outline.len() * 2);
    let mut from = start;

    for [control, end] in curves {
        let middle = mix_points(mix_points(from, control, 0.5), mix_points(control, end, 0.5), 0.5);

        points.extend([place(middle), place(end)]);
        from = end;
    }

    let pick = |choose: fn(f64, f64) -> f64, from: f64| {
        [0, 1].map(|axis| points.iter().map(|point| point[axis]).fold(from, choose))
    };
    let (low, high) = (pick(f64::min, f64::INFINITY), pick(f64::max, f64::NEG_INFINITY));

    Some(Eye { points, low, high })
}

impl Eye {
    fn size(&self) -> Point {
        [self.high[0] - self.low[0], self.high[1] - self.low[1]]
    }

    fn middle(&self) -> Point {
        mix_points(self.low, self.high, 0.5)
    }

    /// Makes it some times larger, across and down, without moving its middle.
    fn stretch(&mut self, share: Point) {
        let middle = self.middle();
        let place = |point: Point| {
            [0, 1].map(|axis| middle[axis] + (point[axis] - middle[axis]) * share[axis])
        };

        self.low = place(self.low);
        self.high = place(self.high);

        for point in &mut self.points {
            *point = place(*point);
        }
    }

    /// Whether a point is in the box around it, so it is worth looking further.
    fn is_near(&self, [x, y]: Point) -> bool {
        (self.low[0]..=self.high[0]).contains(&x) && (self.low[1]..=self.high[1]).contains(&y)
    }

    /// Whether a point is inside: a line from it crosses the edge an odd number
    /// of times.
    fn has(&self, [x, y]: Point) -> bool {
        let mut from = self.points[self.points.len() - 1];
        let mut is_inside = false;

        for to in &self.points {
            if (from[1] > y) != (to[1] > y)
                && x < (to[0] - from[0]) * (y - from[1]) / (to[1] - from[1]) + from[0]
            {
                is_inside = !is_inside;
            }

            from = *to;
        }

        is_inside
    }

    /// How much of each dot it covers once it is stretched to fill them, row by
    /// row.
    fn shares(&self, [columns, rows]: [i32; 2]) -> Vec<f64> {
        let size = self.size();
        let at = |axis: usize, dot: i32, check: usize, count: i32| {
            let share = f64::from(dot) + (check as f64 + 0.5) / CHECKS as f64;

            self.low[axis] + share / f64::from(count) * size[axis]
        };
        let share = |column: i32, row: i32| {
            let hits = (0..CHECKS * CHECKS).filter(|check| {
                self.has([at(0, column, check % CHECKS, columns), at(1, row, check / CHECKS, rows)])
            });

            hits.count() as f64 / (CHECKS * CHECKS) as f64
        };

        (0..rows)
            .flat_map(|row| (0..columns).map(move |column| (column, row)))
            .map(|(column, row)| share(column, row))
            .collect()
    }
}

/// Makes two eyes equal if they nearly are, or if each one is the other in a
/// mirror. Otherwise one may have a dot more, which is a lot for a small eye.
fn match_eyes(one: &mut [f64], other: &mut [f64], columns: usize) {
    let same = |at: usize| at;
    let mirror = |at: usize| at / columns * columns + columns - 1 - at % columns;
    let is_alike = |twin: &dyn Fn(usize) -> usize| {
        one.iter().enumerate().all(|(at, share)| (share - other[twin(at)]).abs() < ALIKE)
    };
    let twin: &dyn Fn(usize) -> usize = match () {
        () if is_alike(&same) => &same,
        () if is_alike(&mirror) => &mirror,
        () => return,
    };

    for (at, share) in one.iter_mut().enumerate() {
        *share = f64::midpoint(*share, other[twin(at)]);
        other[twin(at)] = *share;
    }
}

/// No eye is this large when it needs whole dots.
const LARGEST: f64 = 64.0;
/// How much larger the eyes that are a sign can get, in squares.
const DETAIL: f64 = 0.35;
/// The fewest squares each way where a cross looks like one.
const DRAWN: f64 = 3.0;
/// Eyes whose sizes are closer than this are meant to be the same.
const TWINS: f64 = 1.3;
/// From this lean on, a bot is turning over and its eyes go with it.
const LEANING: f64 = 30.0;

/// An eye without the lean of its body, in degrees. Small ones are easier to
/// read upright, as letters are.
pub(super) fn upright(eye: &[Point], lean: f64) -> Vec<Point> {
    let lean = (lean + 180.0).rem_euclid(360.0) - 180.0;

    if eye.is_empty() || lean.abs() > LEANING {
        return eye.to_vec();
    }

    let [cos, sin] = [lean.to_radians().cos(), lean.to_radians().sin()];
    let count = eye.len() as f64;
    let middle = [0, 1].map(|axis| eye.iter().map(|point| point[axis]).sum::<f64>() / count);

    eye.iter()
        .map(|[x, y]| {
            let [across, down] = [x - middle[0], y - middle[1]];

            [middle[0] + across * cos + down * sin, middle[1] - across * sin + down * cos]
        })
        .collect()
}

/// How many squares a sign takes, or none if there are too few to draw it. Signs
/// are the same on both sides, so they have a middle that needs squares of its
/// own: a heart with an even width has no notch.
fn size_of_sign(size: Point) -> Option<Point> {
    let richer = size.map(|length| length + DETAIL);
    let odd = richer.map(|length| (length / 2.0).floor() * 2.0 + 1.0);
    let is_square = (size[0] - size[1]).abs() < 1.0;
    let can_be_drawn = richer.iter().all(|length| length.round() >= DRAWN);

    can_be_drawn.then_some(if is_square { [odd[0].max(odd[1]); 2] } else { odd })
}

/// Which squares of an eye to fill, given how much of each one it covers.
fn filled(
    shares: &[f64],
    [columns, rows]: [i32; 2],
    is_sign: bool,
) -> impl Iterator<Item = [i32; 2]> {
    let most = |shares: &[f64]| shares.iter().copied().fold(0.0, f64::max);
    let is_open = shares.iter().sum::<f64>() >= OPEN * shares.len() as f64;
    let is_small = columns.min(rows) < ROUND;
    let least = most(shares) * if is_open && is_small { OPEN_SHARE } else { SHARE };

    (0..).zip(shares.chunks(columns.max(1) as usize)).flat_map(move |(row, shares)| {
        // The tip of a heart covers little of its square, but it has to be there.
        let least = if is_sign { least.min(most(shares)) } else { least };
        let squares = (0..).zip(shares);

        squares
            .filter(move |(_, share)| **share > 0.0 && **share >= least)
            .map(move |(column, _)| [column, row])
    })
}

/// No terminal has a square as far as this, whatever the bot does.
const FAR: f64 = 1e6;

/// The square that is closest to a place.
fn square_at(place: f64) -> i32 {
    place.round().clamp(-FAR, FAR) as i32
}

/// How far the eyes have to go to the side to be within the body.
fn inwards(corners: &[[i32; 2]], sizes: &[[i32; 2]], [low, high]: [f64; 2]) -> i32 {
    let start = corners.iter().map(|corner| corner[0]).min().unwrap_or_default();
    let end = corners.iter().zip(sizes).map(|(corner, size)| corner[0] + size[0]).max();
    let [low, high] = [low, high].map(square_at);
    let [before, after] = [low - start, end.unwrap_or_default() - high];

    // When they do not fit, neither side is better than the other.
    if before > 0 && after > 0 { 0 } else { before.max(0) - after.max(0) }
}

impl Eyes {
    /// Puts them on a grid. `place` says where a point of the canvas goes.
    pub(super) fn placed(eyes: &[Vec<Point>; 2], place: impl Fn(Point) -> Point) -> Self {
        Self(eyes.iter().filter_map(|eye| eye_of(eye, &place)).collect())
    }

    /// The same eyes, larger by some squares on each side.
    pub(super) fn grown(mut self, by: f64) -> Self {
        for eye in &mut self.0 {
            let share = eye.size().map(|size| 1.0 + by * 2.0 / size.max(f64::MIN_POSITIVE));

            eye.stretch(share);
        }

        self
    }

    /// Whether the middle of a square is in an eye.
    pub(super) fn cover(&self, x: u32, y: u32) -> bool {
        let point = [x, y].map(|at| f64::from(at) + 0.5);

        self.0.iter().any(|eye| eye.is_near(point) && eye.has(point))
    }

    /// The squares to fill so that each eye is made of whole ones, as letters
    /// are on a screen with few pixels. Otherwise they would be a blur, and a
    /// bot is as good as its eyes. Those that are a sign, such as a heart, need
    /// some more of them. They stay within the `sides` of the body.
    pub(super) fn stamp(&self, is_sign: bool, sides: [f64; 2]) -> Vec<[i32; 2]> {
        let sizes = self.sizes(is_sign);
        let corners = self.corners(&sizes);
        let inwards = inwards(&corners, &sizes, sides);
        let mut shares: Vec<Vec<f64>> =
            self.0.iter().zip(&sizes).map(|(eye, size)| eye.shares(*size)).collect();

        if let ([one, other], [size, same]) = (shares.as_mut_slice(), sizes.as_slice())
            && size == same
        {
            match_eyes(one, other, size[0] as usize);
        }

        let eyes = shares.iter().zip(sizes).zip(corners);

        eyes.flat_map(|((shares, size), [left, top])| {
            filled(shares, size, is_sign)
                .map(move |[column, row]| [left + inwards + column, top + row])
        })
        .collect()
    }

    /// How many squares each eye takes, across and down.
    fn sizes(&self, is_sign: bool) -> Vec<[i32; 2]> {
        let mut sizes: Vec<Point> = self.0.iter().map(Eye::size).collect();

        if let [one, other] = sizes.as_mut_slice()
            && [0, 1]
                .iter()
                .all(|axis| one[*axis].max(other[*axis]) < one[*axis].min(other[*axis]) * TWINS)
        {
            *one = mix_points(*one, *other, 0.5);
            *other = *one;
        }

        sizes
            .into_iter()
            .map(|size| {
                let sign = if is_sign { size_of_sign(size) } else { None };

                sign.unwrap_or(size).map(|length| length.round().clamp(1.0, LARGEST) as i32)
            })
            .collect()
    }

    /// The square where each eye starts. Both move at once, so a face does not
    /// change while a bot looks around, and there is always a gap between them.
    fn corners(&self, sizes: &[[i32; 2]]) -> Vec<[i32; 2]> {
        let halves: Vec<Point> =
            sizes.iter().map(|size| size.map(|length| f64::from(length) / 2.0)).collect();
        let mut middles: Vec<Point> = self.0.iter().map(Eye::middle).collect();

        if let ([left, right], [half, other]) = (middles.as_mut_slice(), halves.as_slice()) {
            let gaps = [(half[0] + other[0]).ceil() + 1.0, f64::NEG_INFINITY];

            for axis in [0, 1] {
                let apart = (right[axis] - left[axis]).round().max(gaps[axis]);
                let middle = f64::midpoint(left[axis], right[axis]);

                left[axis] = (middle - apart / 2.0 - half[axis]).round() + half[axis];
                right[axis] = left[axis] + apart;
            }
        }

        middles
            .iter()
            .zip(&halves)
            .map(|(middle, half)| [0, 1].map(|axis| square_at(middle[axis] - half[axis])))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An eye as the core draws them: a box with its corners cut by the curves.
    fn eye([x, y]: Point, [width, height]: Point) -> Vec<Point> {
        (0..32)
            .map(|index| {
                let turn = (f64::from(index) + 0.5) / 32.0 * std::f64::consts::TAU;

                [x + turn.cos() * width / 2.0, y + turn.sin() * height / 2.0]
            })
            .collect()
    }

    fn stamp(eyes: &[Vec<Point>; 2], dot: f64) -> Vec<[i32; 2]> {
        let mut dots =
            Eyes::placed(eyes, |point| point.map(|at| at / dot)).stamp(false, [0.0, 100.0 / dot]);

        dots.sort_unstable();
        dots
    }

    fn face(across: f64) -> [Vec<Point>; 2] {
        [-13.0, 13.0].map(|side| eye([50.0 + across + side, 50.0], [9.0, 13.0]))
    }

    #[test]
    fn should_make_both_eyes_the_same_wherever_they_look() {
        for across in -20..=20 {
            let dots = stamp(&face(f64::from(across) / 2.0), 6.0);
            let (left, right) = dots.split_at(dots.len() / 2);
            let gap = right[0][0] - left[0][0];

            assert_eq!(gap, 4, "at {across}");
            assert!(left.iter().zip(right).all(|(one, other)| [one[0] + gap, one[1]] == *other));
        }
    }

    #[test]
    fn should_only_cut_the_corners_of_an_eye_that_looks_round_without_them() {
        let count = |size: Point| {
            let eyes = [-25.0, 25.0].map(|side| eye([50.0 + side, 50.0], size));

            stamp(&eyes, 1.0).len() / 2
        };

        assert_eq!(count([3.0, 3.0]), 9);
        assert_eq!(count([3.0, 4.0]), 12);
        assert_eq!(count([3.0, 7.0]), 21);
        assert_eq!(count([4.0, 4.0]), 12);
        assert_eq!(count([5.0, 5.0]), 21);
    }

    #[test]
    fn should_draw_a_heart_with_its_notch_and_its_tip() {
        // A heart as the core draws it, but straight.
        let heart: Vec<Point> = (0..32)
            .map(|index| {
                let turn = f64::from(index) / 32.0 * std::f64::consts::TAU;
                let across = 16.0 * turn.sin().powi(3);
                let up = 13.0 * turn.cos()
                    - 5.0 * (2.0 * turn).cos()
                    - 2.0 * (3.0 * turn).cos()
                    - (4.0 * turn).cos();

                [50.0 + across, 50.0 - up]
            })
            .collect();
        let eyes = Eyes::placed(&[heart, Vec::new()], |point| point.map(|at| at / 7.5));
        let dots = eyes.stamp(true, [0.0, 20.0]);
        let left = dots.iter().map(|[column, _]| *column).min().unwrap_or_default();
        let top = dots.iter().map(|[_, row]| *row).min().unwrap_or_default();
        let rows: Vec<String> = (top..top + 5)
            .map(|row| {
                let mark = |column| if dots.contains(&[left + column, row]) { '#' } else { '.' };

                (0..5).map(mark).collect()
            })
            .collect();

        assert_eq!(rows, ["##.##", "#####", "#####", ".###.", "..#.."]);
    }

    #[test]
    fn should_not_change_a_round_eye_that_is_hardly_turned() {
        let round = |width: f64| {
            let eyes = [-13.0, 13.0].map(|side| eye([50.0 + side, 50.0], [width, 9.0]));

            stamp(&eyes, 3.0).len()
        };

        for width in [8.6, 8.8, 9.0, 9.2, 9.4] {
            assert_eq!(round(width), 18, "{width}");
        }
    }

    #[test]
    fn should_make_both_eyes_equal_if_they_nearly_are() {
        let eyes = [eye([30.0, 50.0], [9.0, 12.0]), eye([60.0, 50.0], [8.2, 11.2])];
        let dots = stamp(&eyes, 3.0);

        assert_eq!(dots.len() % 2, 0);

        let (left, right) = dots.split_at(dots.len() / 2);
        let gap = right[0][0] - left[0][0];

        assert!(left.iter().zip(right).all(|(one, other)| [one[0] + gap, one[1]] == *other));
    }

    #[test]
    fn should_mirror_eyes_that_lean_to_each_other() {
        let (mut one, mut other) = ([1.0, 0.6, 0.3, 1.0], [0.45, 1.0, 1.0, 0.1]);

        match_eyes(&mut one, &mut other, 2);
        assert_eq!([one[0], one[1]], [other[1], other[0]]);
        assert_eq!([one[2], one[3]], [other[3], other[2]]);
    }

    #[test]
    fn should_always_leave_a_gap_between_the_eyes() {
        for dot in [5.0, 8.0, 12.5, 20.0, 30.0] {
            let dots = stamp(&face(0.0), dot);
            let columns: Vec<i32> = dots.iter().map(|[column, _]| *column).collect();
            let (first, last) = (columns[0], columns[columns.len() - 1]);

            assert!((first..last).any(|column| !columns.contains(&column)), "with dots of {dot}");
        }
    }

    #[test]
    fn should_keep_the_eyes_within_the_body() {
        let dots = stamp(&face(40.0), 10.0);

        assert!(dots.iter().all(|[column, _]| (0..10).contains(column)), "{dots:?}");
    }

    #[test]
    fn should_show_an_eye_however_thin_it_is() {
        let closed = [eye([30.0, 50.0], [12.0, 0.4]), Vec::new()];

        assert_eq!(stamp(&closed, 10.0).len(), 1);
    }

    #[test]
    fn should_straighten_the_eyes_of_a_bot_that_leans_but_not_of_one_that_turns_over() {
        let (sin, cos) = 10_f64.to_radians().sin_cos();
        let straight = eye([0.0, 0.0], [4.0, 16.0]);
        let leaning: Vec<Point> =
            straight.iter().map(|[x, y]| [x * cos - y * sin, x * sin + y * cos]).collect();
        let is_close = |one: &[Point], other: &[Point]| {
            one.iter().zip(other).all(|([x, y], [u, v])| (x - u).abs() + (y - v).abs() < 1e-6)
        };

        assert!(is_close(&upright(&leaning, 10.0), &straight));
        assert!(is_close(&upright(&leaning, 370.0), &straight));
        assert!(is_close(&upright(&leaning, 100.0), &leaning));
        assert_eq!(upright(&[], 10.0), [] as [[f64; 2]; 0]);
    }
}
