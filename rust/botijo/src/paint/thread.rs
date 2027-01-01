use super::{
    contours::{Contours, on_quad},
    stencil::{SPARE, Stencil, cell_of, least, most},
    view::Spot,
};
use crate::render::fur::Stroke;

/// The lines of a fabric, before it is known what colour they are.
pub(super) enum Pen<'a> {
    /// Straight onto a stencil, one by one.
    Thin { on: &'a mut Stencil, thread: Thread },
    /// Wide ones are cut out all at once.
    Thick { lines: &'a mut Contours, half: f32 },
}

impl Pen<'_> {
    pub(super) fn line(&mut self, from: Spot, to: Spot) {
        match self {
            Self::Thin { on, thread } => on.sew(from, to, *thread),
            Self::Thick { lines, half } => lines.rod(from, to, *half),
        }
    }

    /// A line that bends towards the second of these places.
    pub(super) fn curve(&mut self, curve: [Spot; 3]) {
        let steps = steps_for(curve);

        if steps == 1 {
            return self.line(curve[0], curve[2]);
        }

        self.lines((0..=steps).map(|step| on_quad(curve, f32::from(step) / f32::from(steps))));
    }

    /// Some lines, each one from where the last one ends.
    pub(super) fn lines(&mut self, mut spots: impl Iterator<Item = Spot>) {
        let Some(mut from) = spots.next() else { return };

        for to in spots {
            self.line(from, to);
            from = to;
        }
    }

    /// A curve that ends in a round tip.
    pub(super) fn fibre(&mut self, [from, control, to]: [Spot; 3]) {
        let (right, down) = (to[0] - control[0], to[1] - control[1]);
        let share = 1.0 / most((right * right + down * down).sqrt(), f32::MIN_POSITIVE);
        let ahead = [right * share, down * share];

        match self {
            Self::Thin { thread, .. } => {
                let far = thread.half * ROUND;

                self.curve([from, control, [to[0] + ahead[0] * far, to[1] + ahead[1] * far]]);
            }
            Self::Thick { half, .. } => {
                let half = *half;

                self.curve([from, control, to]);

                if let Self::Thick { lines, .. } = self {
                    lines.tip(to, ahead, half);
                }
            }
        }
    }
}

/// A round tip covers as much as a flat one this many times as far, for half
/// of the width of a line.
const ROUND: f32 = 0.785;

/// How far a thread can be from the curve it stands for, in pixels. They are so
/// short and so many that nobody can tell.
const LOOSE: f32 = 0.5;
const MOST_STEPS: f32 = 16.0;

/// How many straight bits it takes to draw a curve.
fn steps_for([from, control, to]: [Spot; 3]) -> u16 {
    let [x, y] = [0, 1].map(|axis| from[axis] - 2.0 * control[axis] + to[axis]);
    // Four times as far as it gets from a straight line.
    let bend = x * x + y * y;

    if bend < (4.0 * LOOSE) * (4.0 * LOOSE) {
        1
    } else if bend < (16.0 * LOOSE) * (16.0 * LOOSE) {
        2
    } else {
        (bend.sqrt() / (4.0 * LOOSE)).sqrt().ceil().min(MOST_STEPS) as u16
    }
}

/// What it takes to draw lines.
#[derive(Clone, Debug, Default)]
pub(super) struct Needle {
    lines: Contours,
    stencil: Stencil,
}

/// Lines up to this many cells wide are sewn. Where a wider one ends, or where
/// it bends, its corners could be seen.
const WIDE: f32 = 3.0;

impl Needle {
    /// Draws some lines on a stencil. Their width is in cells.
    pub(super) fn stroke(
        &mut self,
        on: &mut Stencil,
        Stroke { width, opacity }: Stroke,
        draw: impl FnOnce(&mut Pen),
    ) {
        let (width, opacity) = (width as f32, opacity as f32);

        if width <= WIDE {
            let thread = Thread::of(width, on.pixel, opacity);

            return draw(&mut Pen::Thin { on, thread });
        }

        self.lines.clear();
        draw(&mut Pen::Thick { lines: &mut self.lines, half: width / 2.0 });
        self.stencil.cut(&self.lines, on.area());
        on.add(&self.stencil, opacity);
    }

    /// Takes what some lines enclose out of a stencil.
    pub(super) fn clear(&mut self, on: &mut Stencil, draw: impl FnOnce(&mut Contours)) {
        self.lines.clear();
        draw(&mut self.lines);
        self.stencil.cut(&self.lines, on.area());
        on.overlap(&self.stencil, |cover, other| cover * (1.0 - other));
    }

    /// Counts what some lines enclose once more on a stencil.
    pub(super) fn pile(&mut self, on: &mut Stencil, draw: impl FnOnce(&mut Contours)) {
        self.lines.clear();
        draw(&mut self.lines);
        self.stencil.cut(&self.lines, on.area());
        on.pile(&self.stencil);
    }

    /// Adds what some lines enclose to a stencil.
    pub(super) fn fill(
        &mut self,
        on: &mut Stencil,
        opacity: f64,
        draw: impl FnOnce(&mut Contours),
    ) {
        self.lines.clear();
        draw(&mut self.lines);
        self.stencil.cut(&self.lines, on.area());
        on.add(&self.stencil, opacity as f32);
    }
}

/// What a line looks like when it is sewn.
#[derive(Clone, Copy, Debug)]
pub(super) struct Thread {
    /// Half of its width, in pixels.
    half: f32,
    /// How much it hides.
    strength: f32,
}

/// How much stronger a line looks when it is a pixel wide from side to side
/// instead of across.
const LEAN: f32 = 1.09;

impl Thread {
    /// Anything thinner than a pixel is a pixel wide, but it hides less.
    fn of(width: f32, pixel: f32, opacity: f32) -> Self {
        Self { half: most(width, pixel) / 2.0, strength: opacity * least(width / pixel, 1.0) }
    }
}

/// How a line goes through a stencil, in steps of a cell along the axis that it
/// follows the most.
struct Way {
    /// Where it starts and where it ends along that axis.
    from: f32,
    to: f32,
    /// Where its next step is.
    next: f32,
    step: Step,
    /// How much its place changes in each step.
    slope: f32,
    /// How many cells there are across.
    limit: usize,
    /// How far it is from a cell to the one of the next step, and to the one
    /// beside it.
    along: usize,
    across: usize,
}

#[derive(Clone, Copy)]
struct Step {
    /// How much of it the line goes through.
    amount: f32,
    /// Where the line is on the other axis, from the middle of the first cell.
    place: f32,
    /// That first cell.
    line: usize,
}

impl Iterator for Way {
    type Item = Step;

    fn next(&mut self) -> Option<Step> {
        let Self { from, to, next, slope, along, .. } = *self;

        if next >= to {
            return None;
        }

        let step = Step { amount: least(next + 1.0, to) - most(next, from), ..self.step };

        self.next = next + 1.0;
        self.step.place += slope;
        self.step.line += along;

        Some(step)
    }
}

fn cover(cell: Option<&mut f32>, amount: f32) {
    if let Some(cell) = cell {
        *cell += (1.0 - *cell) * amount;
    }
}

impl Stencil {
    fn way(&self, from: Spot, to: Spot) -> Way {
        let area = self.area();
        let stride = area.width + SPARE;
        let (left, top) = (area.left as f32, area.top as f32);
        let (right, down) = (to[0] - from[0], to[1] - from[1]);
        let ([start, side], end, slope, [along, across], [count, limit]) =
            if down.abs() >= right.abs() {
                let start = [from[1] - top, from[0] - left];

                (start, to[1] - top, right / down, [stride, 1], [area.height, area.width])
            } else {
                let start = [from[0] - left, from[1] - top];

                (start, to[0] - left, down / right, [1, stride], [area.width, area.height])
            };
        let (from, to) = (most(least(start, end), 0.0), least(most(start, end), count as f32));
        let (first, _) = cell_of(from);
        let next = first as f32;
        let place = side + (next + 0.5 - start) * slope - 0.5;
        let step = Step { amount: 0.0, place, line: first * along };

        Way { from, to, next, step, slope, limit, along, across }
    }

    /// Draws a line. Where lines cross, they hide more.
    pub(super) fn sew(&mut self, from: Spot, to: Spot, thread: Thread) {
        let way = self.way(from, to);

        if way.from >= way.to {
            return;
        }

        if thread.half > 0.5 {
            self.sew_wide(way, thread);
        } else {
            self.sew_thin(way, least(thread.strength * LEAN, 1.0));
        }
    }

    fn sew_thin(&mut self, way: Way, strength: f32) {
        let Way { limit, across, .. } = way;

        for Step { amount, place, line } in way {
            // The cell after the one where it is, which may be the first one.
            let (next, far) = cell_of(place + 1.0);

            if next > limit {
                continue;
            }

            let (index, amount) = (line + next * across, amount * strength);

            if next > 0 {
                cover(self.cells.get_mut(index - across), amount * (1.0 - far));
            }

            cover(self.cells.get_mut(index), amount * far);
        }
    }

    /// Each of its sides goes through more than a cell in each step if it
    /// leans, so that is how soft they are.
    fn sew_wide(&mut self, way: Way, Thread { half, strength }: Thread) {
        let Way { slope, limit, across, .. } = way;
        let sharp = 1.0 / (1.0 + slope.abs());
        let half = half * (1.0 + slope * slope).sqrt();
        let most_of_it = least(2.0 * half * sharp, 1.0);
        let reach = half + 0.5 / sharp;

        for Step { amount, place, line } in way {
            let (first, _) = cell_of(most(place - reach, -1.0) + 1.0);

            if first >= limit {
                continue;
            }

            let (mut index, end) = (line + first * across, line + limit * across);
            let (mut far, amount) = (first as f32 - place, amount * strength);

            while far < reach && index < end {
                let share = least(0.5 + (half - far.abs()) * sharp, most_of_it);

                cover(self.cells.get_mut(index), amount * most(share, 0.0));
                (far, index) = (far + 1.0, index + across);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::area::Area;

    const LENGTH: f32 = 20.0;

    /// How much a line covers, out of what it should, for some angle.
    fn share_of(width: f32, angle: f32) -> f32 {
        let mut on = Stencil::default();
        let (sin, cos) = angle.sin_cos();
        let end = [25.3 + cos * LENGTH, 25.8 + sin * LENGTH];

        on.choose(Area::new(50, 50), 0.0);
        Needle::default().stroke(&mut on, Stroke { width: width.into(), opacity: 1.0 }, |pen| {
            pen.line([25.3, 25.8], end);
        });

        on.rows().flatten().sum::<f32>() / (width * LENGTH)
    }

    #[test]
    fn should_draw_lines_as_wide_as_they_are() {
        for width in [0.2, 0.9, 1.6, 2.8, 4.5] {
            let shares = [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0].map(|angle| share_of(width, angle));
            let mean = shares.iter().sum::<f32>() / shares.len() as f32;

            assert!((mean - 1.0).abs() < 0.05, "{width}: {shares:?}");
        }
    }

    #[test]
    fn should_hide_more_where_lines_cross() {
        let mut needle = Needle::default();
        let mut on = Stencil::default();

        on.choose(Area::new(9, 9), 0.0);
        needle.stroke(&mut on, Stroke { width: 1.0, opacity: 0.5 }, |pen| {
            pen.line([0.0, 4.5], [9.0, 4.5]);
            pen.line([4.5, 0.0], [4.5, 9.0]);
        });

        let [alone, crossing] = [1, 4].map(|column| on.part(4, column, 1)[0]);

        assert!(alone > 0.45 && crossing > alone + 0.2 && crossing < 1.0);
    }
}
