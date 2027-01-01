use std::{iter, ops::Range};

use super::dots::Dot;

/// Dots of a line that are next to each other, without any other at its ends.
type Run = Range<usize>;

/// The top of a curve has to be at least this long, next to the line under it.
/// Otherwise it is a bump.
const BUMP: f64 = 0.45;
/// A line this long looks straight, and a single dot on it looks like dirt.
const STRAIGHT: usize = 4;
/// Unless the body fills most of it. This is how many times more solid than any
/// other dot it has to be.
const SURE: f32 = 1.6;

/// Makes the edge of a body as clean as if somebody had placed its dots by hand:
/// each one is there or it is not, and none of them sticks out. A dot is there if
/// it is at least that `solid`.
pub(super) fn sharpen(dots: &mut [Dot], [columns, rows]: [usize; 2], solid: f32) {
    for dot in dots.iter_mut().filter(|dot| dot[3] < solid) {
        *dot = [0.0; 4];
    }

    trim(dots, [columns, rows], solid * SURE, |line, at| line * columns + at);
    trim(dots, [rows, columns], solid * SURE, |line, at| at * columns + line);
    fill(dots, columns);
}

/// Takes away the bumps of some lines of dots, where `place` tells where each
/// dot of a line is. Single dots that are `sure` enough stay.
fn trim(
    dots: &mut [Dot],
    [length, count]: [usize; 2],
    sure: f32,
    place: impl Fn(usize, usize) -> usize,
) {
    let runs: Vec<Vec<Run>> = (0..count)
        .map(|line| runs_of(length, |at| dots[place(line, at)][3] > 0.0).collect())
        .collect();
    let none = Vec::new();

    for (line, own) in runs.iter().enumerate() {
        let before = line.checked_sub(1).map_or(&none, |before| &runs[before]);
        let after = runs.get(line + 1).unwrap_or(&none);

        for run in own {
            let is_sure = dots[place(line, run.start)][3] >= sure;
            let sticks_out = |outside: &[Run], inside: &[Run]| {
                base_of(run, own, outside, inside)
                    .is_some_and(|base| is_bump(run, base) || (!is_sure && is_dirt(run, base)))
            };

            if sticks_out(before, after) || sticks_out(after, before) {
                run.clone().for_each(|at| dots[place(line, at)] = [0.0; 4]);
            }
        }
    }
}

fn runs_of(length: usize, is_there: impl Fn(usize) -> bool) -> impl Iterator<Item = Run> {
    let mut next = 0;

    iter::from_fn(move || {
        let start = (next..length).find(|at| is_there(*at))?;
        let end = (start..length).find(|at| !is_there(*at)).unwrap_or(length);

        next = end;
        Some(start..end)
    })
}

/// The run that another one stands on, if it is the last one on that side and the
/// only one there. Two ears or some waves are not alone.
fn base_of<'a>(run: &Run, own: &[Run], outside: &[Run], inside: &'a [Run]) -> Option<&'a Run> {
    let touches = |one: &Run, other: &Run| other.start < one.end && one.start < other.end;
    let base = inside.iter().find(|base| base.start <= run.start && run.end <= base.end)?;
    let is_alone = own.iter().filter(|run| touches(run, base)).count() == 1;

    (is_alone && !outside.iter().any(|other| touches(run, other))).then_some(base)
}

/// Whether a run is the top of a curve, but too short to look like one. An ear is
/// not in the middle.
fn is_bump(run: &Run, base: &Run) -> bool {
    let sides = [run.start - base.start, base.end - run.end];
    let [short, long] = [sides[0].min(sides[1]), sides[0].max(sides[1])];

    (run.len() as f64) < base.len() as f64 * BUMP && short > 0 && short * 2 >= long
}

/// Whether a run is a single dot on a straight line.
fn is_dirt(run: &Run, base: &Run) -> bool {
    run.len() == 1 && base.len() >= STRAIGHT
}

/// Gives the dots that were only partly there what they lack, so that they are
/// as opaque as the ones next to them.
fn fill(dots: &mut [Dot], columns: usize) {
    let alphas: Vec<f32> = dots.iter().map(|dot| dot[3]).collect();
    let alpha_at = |at: Option<usize>| at.and_then(|at| alphas.get(at)).copied().unwrap_or(0.0);

    for (at, dot) in dots.iter_mut().enumerate().filter(|(_, dot)| dot[3] > 0.0) {
        let column = at % columns;
        let around = [
            alpha_at((column > 0).then(|| at - 1)),
            alpha_at((column + 1 < columns).then_some(at + 1)),
            alpha_at(at.checked_sub(columns)),
            alpha_at(Some(at + columns)),
        ];

        if around.contains(&0.0) {
            let whole = around.into_iter().fold(dot[3], f32::max);

            *dot = dot.map(|channel| channel * whole / alphas[at]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a picture of some dots looks like once they are sharp: `#` is there,
    /// `+` is a bit more than half there and `.` is hardly there.
    fn sharpened(lines: &[&str]) -> Vec<String> {
        let alpha = |sign| match sign {
            '#' => 1.0,
            '+' => 0.6,
            '.' => 0.3,
            _ => 0.0,
        };
        let columns = lines[0].len();
        let mut dots: Vec<Dot> =
            lines.iter().flat_map(|line| line.chars()).map(|sign| [alpha(sign); 4]).collect();

        sharpen(&mut dots, [columns, lines.len()], 0.5);

        let sign = |dot: &Dot| match dot[3] {
            0.0 => ' ',
            1.0 => '#',
            _ => '?',
        };

        dots.chunks(columns).map(|line| line.iter().map(sign).collect()).collect()
    }

    #[test]
    fn should_make_each_dot_be_there_or_not() {
        let soft = ["  .+##+.  ", ".+######+.", "+########+", "+########+", ".+######+."];
        let crisp = ["   ####   ", " ######## ", "##########", "##########", " ######## "];

        assert_eq!(sharpened(&soft), crisp);
    }

    #[test]
    fn should_take_away_what_sticks_out_of_a_curve() {
        let bumpy = [
            "     ##     ",
            "   ######   ",
            "  ########  ",
            " ########## ",
            " ###########",
            " ########## ",
            " ########## ",
            "  ########  ",
            "   ######   ",
        ];
        let round = [
            "            ",
            "   ######   ",
            "  ########  ",
            " ########## ",
            " ########## ",
            " ########## ",
            " ########## ",
            "  ########  ",
            "   ######   ",
        ];

        assert_eq!(sharpened(&bumpy), round);
    }

    #[test]
    fn should_take_away_single_dots_unless_they_are_almost_whole() {
        let dirty = [
            "        +   ",
            " ########## ",
            " ########## ",
            " ########## ",
            " ########## ",
            "+########## ",
            "  #         ",
        ];
        let clean = [
            "            ",
            " ########## ",
            " ########## ",
            " ########## ",
            " ########## ",
            " ########## ",
            "  #         ",
        ];

        assert_eq!(sharpened(&dirty), clean);
    }

    #[test]
    fn should_leave_corners_ears_and_waves() {
        let corner = ["   ##   ", "  ####  ", " ###### ", "########"];
        let ears = [" ##    ## ", "##########", "##########", "##########"];
        let waves = ["###########", "###########", "###########", "## ## ## ##"];

        for shape in [corner, ears, waves] {
            assert_eq!(sharpened(&shape), shape);
        }
    }

    #[test]
    fn should_keep_what_is_behind_a_body_that_can_be_seen_through() {
        let glass = [0.25, 0.125, 0.5, 0.5];
        let mut dots = [glass.map(|channel| channel / 2.0), glass, glass, [0.1; 4]];

        sharpen(&mut dots, [4, 1], 0.2);
        assert_eq!(dots, [glass, glass, glass, [0.0; 4]]);
    }

    #[test]
    fn should_not_need_any_dots() {
        sharpen(&mut [], [0, 0], 0.5);
        sharpen(&mut [[1.0; 4]], [1, 1], 0.5);
    }
}
