use super::dots::Scale;
use crate::{
    core::geometry::{Point, clamp, lerp},
    drawing::Shapes,
};

/// Where something starts and ends, along an axis.
type Span = [f64; 2];

/// The box around a body: across and down.
pub(super) type Extent = [Span; 2];

/// Side of the canvas of a bot, in its own units.
const CANVAS: f64 = 100.0;
/// A bot this small, in widths of a cell, takes all the room there is.
const TIGHT: f64 = 8.0;
/// And from this size on it keeps the air around it that it has on the web.
const AIRY: f64 = 24.0;
/// A body that hits the edge of its area gives way, but no more than this.
const FLATTEST: f64 = 0.86;

/// Where the canvas of a bot goes in an area of the terminal. Everything is in
/// widths of a cell, so that both axes measure the same.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Fit {
    /// The top left corner of the canvas.
    pub(super) corner: Point,
    /// How much a unit of the canvas takes, across and down.
    pub(super) unit: Point,
}

/// The box around the body, with the line of a body that is only a line.
pub(super) fn extent_of(shapes: &Shapes) -> Extent {
    let edge = shapes.line_width / 2.0;

    [0, 1].map(|axis| {
        let places = shapes.body.iter().map(|point| point[axis]);

        [
            places.clone().fold(f64::INFINITY, f64::min) - edge,
            places.fold(f64::NEG_INFINITY, f64::max) + edge,
        ]
    })
}

/// How far something goes when it wants to go further than there is room for.
/// It slows down as it gets closer to the end, so it never hits it.
fn eased(wish: f64, room: f64) -> f64 {
    match (wish > 0.0, room > 0.0) {
        (false, _) => wish,
        (true, false) => 0.0,
        (true, true) => room * (wish / room).tanh(),
    }
}

/// Where a body ends up along an axis, given where it is at rest, where it
/// wants to be and how long the area is.
fn settle(rest: Span, now: Span, length: f64) -> Span {
    let low = rest[0] - eased(rest[0] - now[0], rest[0]);
    let high = rest[1] + eased(now[1] - rest[1], length - rest[1]);
    let least = (now[1] - now[0]) * FLATTEST;

    match (high - low < least, low < length - high) {
        (false, _) => [low, high],
        (true, true) => [low, low + least],
        (true, false) => [high - least, high],
    }
}

impl Fit {
    /// Puts a bot at rest in the middle of an area, as large as it can be.
    pub(super) fn at_rest(rest: Extent, area: Point) -> Self {
        let size = rest.map(|[low, high]| high - low);
        let largest = (area[0] / size[0]).min(area[1] / size[1]);
        let side = area[0].min(area[1]);
        let air = clamp((side - TIGHT) / (AIRY - TIGHT), 0.0, 1.0);
        let unit = largest.min(lerp(largest, side / CANVAS, air));
        let corner = [0, 1].map(|axis| {
            let [low, high] = rest[axis];

            (area[axis] - (low + high) * unit) / 2.0
        });

        Self { corner, unit: [unit, unit] }
    }

    fn place(&self, axis: usize, span: Span) -> Span {
        span.map(|at| self.corner[axis] + at * self.unit[axis])
    }

    /// Follows a body that jumps, leans or slumps without letting it out of its
    /// area. The less room there is, the lower it jumps.
    pub(super) fn following(&self, rest: Extent, now: Extent, area: Point) -> Self {
        let mut fit = *self;

        for axis in [0, 1] {
            let wish = self.place(axis, now[axis]);
            let place = settle(self.place(axis, rest[axis]), wish, area[axis]);
            let share = (place[1] - place[0]) / (wish[1] - wish[0]);

            if share.is_finite() {
                fit.unit[axis] = self.unit[axis] * share;
                fit.corner[axis] = place[0] - now[axis][0] * fit.unit[axis];
            }
        }

        fit
    }

    /// Side of the canvas, in widths of a cell. When a body is squeezed, the one
    /// that is not.
    pub(super) fn side(&self) -> f64 {
        self.unit[0].max(self.unit[1]) * CANVAS
    }

    /// Where the dots of an area fall on a picture of the bot. `density` is how
    /// many there are in the width of a cell and `count` how many in all, across
    /// and down. The picture has some pixels before the canvas, its `margin`, and
    /// some in each `unit` of it.
    pub(super) fn scales(
        &self,
        density: Point,
        count: [usize; 2],
        margin: f64,
        unit: f64,
    ) -> [Scale; 2] {
        [0, 1].map(|axis| Scale {
            from: margin - self.corner[axis] / self.unit[axis] * unit,
            step: unit / (self.unit[axis] * density[axis]),
            count: count[axis],
        })
    }

    /// The place on the canvas that is at some point of the area.
    pub(super) fn canvas_at(&self, point: Point) -> Point {
        [0, 1].map(|axis| (point[axis] - self.corner[axis]) / self.unit[axis])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CIRCLE: Extent = [[10.0, 90.0]; 2];

    fn moved([across, down]: Point) -> Extent {
        [CIRCLE[0].map(|x| x + across), CIRCLE[1].map(|y| y + down)]
    }

    fn ends(fit: &Fit, extent: Extent) -> [Span; 2] {
        [fit.place(0, extent[0]), fit.place(1, extent[1])]
    }

    #[test]
    fn should_fill_a_small_area_and_leave_air_in_a_large_one() {
        let small = Fit::at_rest(CIRCLE, [8.0, 8.0]);
        let large = Fit::at_rest(CIRCLE, [40.0, 40.0]);

        assert_eq!(ends(&small, CIRCLE), [[0.0, 8.0]; 2]);
        assert_eq!(ends(&large, CIRCLE), [[4.0, 36.0]; 2]);
    }

    #[test]
    fn should_stay_in_the_middle_and_round_in_odd_areas() {
        for area in [[100.0, 8.0], [3.0, 50.0], [1.0, 2.0]] {
            let fit = Fit::at_rest(CIRCLE, area);
            let [across, down] = ends(&fit, CIRCLE);

            assert!((across[0] + across[1] - area[0]).abs() < 1e-9, "{area:?}");
            assert!((down[0] + down[1] - area[1]).abs() < 1e-9, "{area:?}");
            assert_eq!(fit.unit[0], fit.unit[1], "{area:?}");
            assert!(across[0] > -1e-9 && down[0] > -1e-9, "{area:?}");
        }
    }

    #[test]
    fn should_never_leave_its_area_however_high_it_jumps() {
        for side in [4.0, 8.0, 12.0, 24.0, 60.0] {
            let rest = Fit::at_rest(CIRCLE, [side, side]);
            let mut last = rest.place(1, CIRCLE[1])[1];

            for height in 1..=40 {
                let now = moved([0.0, -f64::from(height)]);
                let fit = rest.following(CIRCLE, now, [side, side]);
                let [top, bottom] = fit.place(1, now[1]);

                assert!(top > -1e-9, "it goes {top} away at {height} of {side}");
                assert!(bottom <= last + 1e-9, "it goes down at {height} of {side}");
                last = bottom;
            }

            assert!(last < side * 0.95, "its jump does not show in {side}");
        }
    }

    #[test]
    fn should_not_touch_a_body_that_has_room() {
        let rest = Fit::at_rest(CIRCLE, [40.0, 80.0]);
        let now = moved([0.0, -12.0]);
        let fit = rest.following(CIRCLE, now, [40.0, 80.0]);

        assert!((fit.unit[1] - rest.unit[1]).abs() < 0.01);
        assert!((fit.corner[1] - rest.corner[1]).abs() < 0.2);
    }

    #[test]
    fn should_survive_an_area_without_room() {
        let fit = Fit::at_rest(CIRCLE, [0.0, 0.0]).following(CIRCLE, CIRCLE, [0.0, 0.0]);

        assert!(fit.corner.iter().chain(&fit.unit).all(|value| value.is_finite()));
    }
}
