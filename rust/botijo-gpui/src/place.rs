use gpui::{Bounds, Pixels, Point, point, px, size};

/// gpui rounds corners down and sizes up, so whole pixels have to stay clear of
/// the edge, by a part of a pixel that nobody sees.
const HAIR: f32 = 0.01;

/// Where the canvas of a bot is, in pixels of the screen. They are always whole
/// ones, which is what makes it sharp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    left: f32,
    top: f32,
    side: f32,
    /// How many of them there are in each pixel of the window.
    scale: f32,
}

impl Place {
    /// The largest square in the middle of some bounds of the window.
    pub(crate) fn within(bounds: Bounds<Pixels>, scale: f32) -> Self {
        let middle = bounds.center();
        let side = (f32::from(bounds.size.width.min(bounds.size.height)) * scale).round().max(0.0);
        let corner = |middle: Pixels| (f32::from(middle) * scale - side / 2.0).round();

        Self { left: corner(middle.x), top: corner(middle.y), side, scale }
    }

    /// Width and height of the canvas.
    pub(crate) fn side(&self) -> u32 {
        self.side as u32
    }

    /// Bounds in the window of a rectangle that is given by its left, its top,
    /// its width and its height, from the corner of the canvas.
    pub(crate) fn bounds_of(&self, [left, top, width, height]: [f32; 4]) -> Bounds<Pixels> {
        let at = |pixels: f32| px(pixels / self.scale);

        Bounds::new(
            point(at(self.left + left + HAIR), at(self.top + top + HAIR)),
            size(at(width - HAIR), at(height - HAIR)),
        )
    }

    /// Where a point of the window is for a bot that believes that its canvas
    /// has that size.
    pub(crate) fn locate(&self, point: Point<Pixels>, size: f64) -> [f64; 2] {
        let zoom = size / f64::from(self.side.max(1.0));
        let from = |point: Pixels, corner: f32| {
            (f64::from(point) * f64::from(self.scale) - f64::from(corner)) * zoom
        };

        [from(point.x, self.left), from(point.y, self.top)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
    }

    /// What gpui makes of some bounds when it paints a picture in them.
    fn on_screen(Bounds { origin, size }: Bounds<Pixels>, scale: f32) -> [f32; 4] {
        let [left, top, width, height] =
            [origin.x, origin.y, size.width, size.height].map(|side| f32::from(side) * scale);

        [left.floor(), top.floor(), width.ceil(), height.ceil()]
    }

    #[test]
    fn should_keep_every_pixel_of_a_picture_at_any_scale() {
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 3.0] {
            for shift in 0..40_u8 {
                let corner = f32::from(shift) * 31.27;
                let place = Place::within(bounds(corner, corner / 3.0, 28.0, 28.0), scale);
                let side = place.side() as f32;
                let [left, top, width, height] =
                    on_screen(place.bounds_of([-7.0, -7.0, side + 14.0, side + 14.0]), scale);

                assert_eq!([width, height], [side + 14.0; 2], "{scale} {corner}");
                assert_eq!([left, top], [place.left - 7.0, place.top - 7.0], "{scale} {corner}");
            }
        }
    }

    #[test]
    fn should_take_the_largest_square_in_the_middle() {
        let wide = Place::within(bounds(10.0, 20.0, 100.0, 40.0), 2.0);

        assert_eq!(wide, Place { left: 80.0, top: 40.0, side: 80.0, scale: 2.0 });
    }

    #[test]
    fn should_be_nowhere_without_a_size() {
        for side in [0.0, -4.0, f32::NAN] {
            assert_eq!(Place::within(bounds(0.0, 0.0, side, side), 1.0).side(), 0);
        }
    }

    #[test]
    fn should_say_where_things_are_for_a_bot_of_another_size() {
        let place = Place::within(bounds(100.0, 50.0, 32.0, 32.0), 2.0);

        assert_eq!(place.locate(point(px(100.0), px(50.0)), 64.0), [0.0, 0.0]);
        assert_eq!(place.locate(point(px(116.0), px(82.0)), 64.0), [32.0, 64.0]);
        assert_eq!(place.locate(point(px(84.0), px(50.0)), 64.0), [-32.0, 0.0]);
    }
}
