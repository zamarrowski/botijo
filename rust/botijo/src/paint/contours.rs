use std::{fmt, iter};

use super::view::{Place, Spot, View};
use crate::{
    core::geometry::{Point, TAU, mix_points},
    drawing::quads,
    render::badge::Pin,
};

/// How far a straight bit can be from the curve it stands for, in pixels.
const FINE: f32 = 0.05;
const MOST_STEPS: f32 = 32.0;

/// Closed lines on a grid of pixels, made of straight bits so short that they
/// look like curves.
#[derive(Clone, Default)]
pub(super) struct Contours {
    spots: Vec<Spot>,
    /// Where each line ends in the list.
    ends: Vec<usize>,
}

impl fmt::Debug for Contours {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Contours").field("lines", &self.ends.len()).finish_non_exhaustive()
    }
}

/// How many straight bits it takes to go along a curve that gets this far from
/// a straight line.
fn steps_for(bend: f32) -> u16 {
    (bend / FINE).sqrt().ceil().clamp(1.0, MOST_STEPS) as u16
}

/// A place of a curve given by its control points: two for a straight line, and
/// no more than four.
fn along(curve: &[Point], way: f64) -> Point {
    let mut points = [[0.0; 2]; 4];
    let points = &mut points[..curve.len()];

    points.copy_from_slice(curve);

    for last in (1..points.len()).rev() {
        for index in 0..last {
            points[index] = mix_points(points[index], points[index + 1], way);
        }
    }

    points[0]
}

/// A place of a curve that bends towards the second of its points.
pub(super) fn on_quad([from, control, to]: [Spot; 3], way: f32) -> Spot {
    let back = 1.0 - way;
    let parts = [back * back, 2.0 * way * back, way * way];

    [0, 1].map(|axis| from[axis] * parts[0] + control[axis] * parts[1] + to[axis] * parts[2])
}

/// A place at some distance from a line, at the side it has on its right.
fn beside(line: &[Spot], [before, after]: [usize; 2], [x, y]: Spot, far: f32) -> Spot {
    let (from, to) = (line[before], line[after]);
    let (right, down) = (to[0] - from[0], to[1] - from[1]);
    let share = far / (right * right + down * down).sqrt().max(f32::MIN_POSITIVE);

    [x + down * share, y - right * share]
}

/// Places along a line that ends where it starts, each one as far from the one
/// before as a length says.
fn marks_on(line: &[Spot], mut lengths: impl Iterator<Item = f32>) -> Vec<Spot> {
    let mut marks = Vec::new();
    let mut left = 0.0;

    for (from, to) in line.last().into_iter().chain(line).zip(line) {
        let (right, down) = (to[0] - from[0], to[1] - from[1]);
        let whole = (right * right + down * down).sqrt();
        let mut way = left;

        while way < whole {
            let share = way / whole;

            marks.push([from[0] + right * share, from[1] + down * share]);
            way += lengths.next().unwrap_or(f32::MAX);
        }

        left = way - whole;
    }

    marks
}

impl Contours {
    pub(super) fn clear(&mut self) {
        self.spots.clear();
        self.ends.clear();
    }

    /// Ends a line. The next one starts apart from it.
    fn close(&mut self) {
        self.ends.push(self.spots.len());
    }

    /// The straight bits of all the lines.
    pub(super) fn edges(&self) -> impl Iterator<Item = [Spot; 2]> + '_ {
        let starts = iter::once(&0).chain(&self.ends);

        starts.zip(&self.ends).flat_map(|(start, end)| {
            let line = &self.spots[*start..*end];

            line.last().into_iter().chain(line).zip(line).map(|(from, to)| [*from, *to])
        })
    }

    /// The corners of the smallest box around them.
    pub(super) fn bounds(&self) -> [Spot; 2] {
        self.spots.iter().fold([[f32::MAX; 2], [f32::MIN; 2]], |[low, high], [x, y]| {
            [[low[0].min(*x), low[1].min(*y)], [high[0].max(*x), high[1].max(*y)]]
        })
    }

    /// Draws them again on other cells.
    pub(super) fn change(&mut self, place: impl Fn(Spot) -> Spot) {
        for spot in &mut self.spots {
            *spot = place(*spot);
        }
    }

    fn bend(&mut self, outline: &[Point], on: &impl Place) {
        let Some((start, curves)) = quads(outline) else { return };
        let mut from = on.place(start);

        for [control, to] in curves {
            let curve = [from, on.place(control), on.place(to)];
            let [x, y] = [0, 1].map(|axis| curve[0][axis] - 2.0 * curve[1][axis] + curve[2][axis]);
            let steps = steps_for((x * x + y * y).sqrt() / 4.0);

            self.spots
                .extend((1..=steps).map(|step| on_quad(curve, f32::from(step) / f32::from(steps))));
            from = curve[2];
        }
    }

    /// The edge of a body, of an eye or of a sign.
    pub(super) fn outline(&mut self, outline: &[Point], on: &impl Place) {
        self.bend(outline, on);
        self.close();
    }

    /// A line of some width along an outline, half of it on each side. Its two
    /// edges go opposite ways, so there is nothing inside of it.
    pub(super) fn ring(&mut self, outline: &[Point], width: f64, view: &View) {
        let start = self.spots.len();

        self.bend(outline, view);

        let middle = self.spots.split_off(start);
        let count = middle.len();
        let half = (width * view.scale / 2.0) as f32;
        let side = |index: usize, far: f32| {
            let around = [(index + count - 1) % count, (index + 1) % count];

            beside(&middle, around, middle[index], far)
        };

        self.spots.extend((0..count).map(|index| side(index, half)));
        self.close();
        self.spots.extend((0..count).rev().map(|index| side(index, -half)));
        self.close();
    }

    /// A straight line of some width, with flat ends. All of them go around the
    /// same way.
    pub(super) fn rod(&mut self, from: Spot, to: Spot, half: f32) {
        let (right, down) = (to[0] - from[0], to[1] - from[1]);
        let share = half / (right * right + down * down).sqrt().max(f32::MIN_POSITIVE);
        let (x, y) = (down * share, -right * share);

        self.spots.extend([
            [from[0] + x, from[1] + y],
            [to[0] + x, to[1] + y],
            [to[0] - x, to[1] - y],
            [from[0] - x, from[1] - y],
        ]);
        self.close();
    }

    /// The round end of a line that goes some way, a pixel long.
    pub(super) fn tip(&mut self, [x, y]: Spot, [right, down]: Spot, half: f32) {
        let angle = (-right).atan2(down);

        self.arc([x, y], [half; 2], angle, TAU as f32 / 2.0);
        self.spots.push([x - down * half, y + right * half]);
        self.close();
    }

    /// An outline with straight sides. All of them go around the same way, or
    /// those that touch would cancel out.
    pub(super) fn sharp(&mut self, outline: impl IntoIterator<Item = Spot>) {
        let start = self.spots.len();

        self.spots.extend(outline);

        let line = &mut self.spots[start..];
        let turns: f32 = line
            .iter()
            .zip(line.iter().cycle().skip(1))
            .map(|([x, y], [to_x, to_y])| x * to_y - to_x * y)
            .sum();

        if turns < 0.0 {
            line.reverse();
        }

        self.close();
    }

    /// Short lines with round ends along an outline. Some lengths say how long
    /// each one is, and how far the next one is, over and over.
    pub(super) fn dashes(&mut self, outline: &[Point], lengths: &[f64], width: f64, view: &View) {
        let start = self.spots.len();

        self.bend(outline, view);

        let line = self.spots.split_off(start);
        let lengths = lengths.iter().map(|length| (length * view.scale) as f32);
        let half = (width * view.scale / 2.0) as f32;
        let mut marks = marks_on(&line, lengths.cycle());

        // The last one may have no room to end where it should.
        if marks.len() % 2 == 1 {
            marks.extend(line.last());
        }

        for [from, to] in marks.as_chunks().0 {
            let (right, down) = (to[0] - from[0], to[1] - from[1]);
            let share = 1.0 / (right * right + down * down).sqrt().max(f32::MIN_POSITIVE);
            let ahead = [right * share, down * share];

            self.rod(*from, *to, half);
            self.tip(*to, ahead, half);
            self.tip(*from, ahead.map(|axis| -axis), half);
        }
    }

    fn arc(&mut self, [x, y]: Spot, [across, down]: Spot, from: f32, turn: f32) {
        // A twentieth of a turn is this far from a straight line.
        let bend = across.abs().max(down.abs()) * 0.0123;
        let steps = f32::from(steps_for(bend)) * (turn.abs() * (20.0 / TAU as f32)).ceil();

        self.spots.extend((0..steps as u16).map(|step| {
            let (sin, cos) = (from + turn * f32::from(step) / steps).sin_cos();

            [x + cos * across, y + sin * down]
        }));
    }

    pub(super) fn ellipse(&mut self, middle: Point, radii: Point, view: &View) {
        let radii = radii.map(|radius| (radius * view.scale) as f32);

        self.arc(view.place(middle), radii, 0.0, TAU as f32);
        self.close();
    }

    /// A line of some width along an open curve, with round ends. See
    /// [`along`].
    pub(super) fn wire(&mut self, curve: &[Point], width: f64, view: &View) {
        let half = (width * view.scale / 2.0) as f32;
        let length: f64 = curve
            .windows(2)
            .map(|ends| (ends[1][0] - ends[0][0]).hypot(ends[1][1] - ends[0][1]))
            .sum();
        let last = usize::from(steps_for((length * view.scale / 8.0) as f32));
        let middle: Vec<Spot> =
            (0..=last).map(|step| view.place(along(curve, step as f64 / last as f64))).collect();
        let side = |index: usize, far: f32| {
            let around = [index.saturating_sub(1), (index + 1).min(last)];

            beside(&middle, around, middle[index], far)
        };
        let angle = |index: usize, far: f32| {
            let [x, y] = side(index, far);

            (y - middle[index][1]).atan2(x - middle[index][0])
        };
        let half_turn = TAU as f32 / 2.0;

        self.spots.extend((0..last).map(|index| side(index, half)));
        self.arc(middle[last], [half; 2], angle(last, half), half_turn);
        self.spots.extend((1..=last).rev().map(|index| side(index, -half)));
        self.arc(middle[0], [half; 2], angle(0, -half), half_turn);
        self.close();
    }

    /// A badge, with its dot.
    pub(super) fn sign(&mut self, pin: &Pin, view: &View) {
        self.outline(&pin.outline, view);

        if let Some([x, y, radius]) = pin.dot {
            self.ellipse([x, y], [radius; 2], view);
        }
    }

    /// A line of some width along the edge of a badge.
    pub(super) fn sign_edge(&mut self, pin: &Pin, width: f64, view: &View) {
        self.ring(&pin.outline, width, view);

        if let Some([x, y, radius]) = pin.dot {
            let start = self.spots.len();

            self.ellipse([x, y], [(radius - width / 2.0).max(0.0); 2], view);
            self.spots[start..].reverse();
            self.ellipse([x, y], [radius + width / 2.0; 2], view);
        }
    }
}
