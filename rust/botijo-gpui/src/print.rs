use std::{ops::Range, sync::Arc};

use botijo::Picture;
use gpui::{Corners, RenderImage, Window};
use image::{Frame, RgbaImage};

use crate::{place::Place, stage::Stage};

/// A picture of a bot on its way to the screen. The bot has it, and so does
/// every frame that shows it. When the last one goes, so does the picture.
pub(crate) struct Print {
    image: Arc<RenderImage>,
    /// Left, top, width and height, in pixels from the corner of the canvas.
    bounds: [f32; 4],
    /// When gpui got it.
    given: u64,
    stage: Stage,
}

impl Print {
    /// Takes the part of a picture that has something in it. There may be none.
    pub(crate) fn of(picture: &Picture, stage: &Stage) -> Option<Self> {
        let side = picture.side() as usize;
        let margin = picture.margin() as f32;
        let pixels = picture.premultiplied().as_chunks().0;
        let (columns, rows) = filled(pixels, side)?;
        let bounds = [
            columns.start as f32 - margin,
            rows.start as f32 - margin,
            columns.len() as f32,
            rows.len() as f32,
        ];

        Self::new(crop(pixels, side, &columns, &rows), bounds, stage)
    }

    fn new(pixels: Vec<u8>, bounds: [f32; 4], stage: &Stage) -> Option<Self> {
        let [_, _, width, height] = bounds;
        let given = stage.give(pixels.len() / 4);
        let image = RgbaImage::from_raw(width as u32, height as u32, pixels)?;
        let image = Arc::new(RenderImage::new(vec![Frame::new(image)]));

        Some(Self { image, bounds, given, stage: stage.clone() })
    }

    /// The same once more, if many others have come after it.
    pub(crate) fn again(&self) -> Option<Self> {
        let pixels = self.image.as_bytes(0).filter(|_| self.stage.is_behind(self.given))?;

        Self::new(pixels.to_vec(), self.bounds, &self.stage)
    }

    pub(crate) fn paint(&self, place: Place, window: &mut Window) {
        let bounds = place.bounds_of(self.bounds);
        let image = Arc::clone(&self.image);
        #[cfg(feature = "gpui-0-2")]
        let painted = window.paint_image(bounds, Corners::default(), image, 0, false);
        #[cfg(not(feature = "gpui-0-2"))]
        let painted = window.paint_image(bounds, bounds, Corners::default(), image, 0, false);

        // It only fails if the graphics card does, and then there is no window.
        drop(painted);
    }
}

impl Drop for Print {
    fn drop(&mut self) {
        self.stage.throw_away(Arc::clone(&self.image));
    }
}

/// Columns and rows that have something in them, with a pixel of air around so
/// that they do not touch whatever gpui puts next to them.
fn filled(pixels: &[[u8; 4]], side: usize) -> Option<(Range<usize>, Range<usize>)> {
    let nothing = vec![[0; 4]; side];
    // To compare them all at once is much faster than to look at each one.
    let is_filled = |run: &[[u8; 4]]| run.as_flattened() != nothing[..run.len()].as_flattened();
    let has_color = |pixel: &[u8; 4]| pixel[3] > 0;
    let mut lines = pixels.chunks_exact(side.max(1));
    let top = lines.position(is_filled)?;
    let bottom = top + lines.rposition(is_filled).map_or(1, |below| below + 2);
    let mut columns = side..0;

    for line in pixels.chunks_exact(side).take(bottom).skip(top) {
        let (left, right) = (&line[..columns.start], &line[columns.end..]);

        if is_filled(left) {
            columns.start = left.iter().position(has_color).unwrap_or(columns.start);
        }

        if is_filled(right) {
            columns.end += right.iter().rposition(has_color).map_or(0, |last| last + 1);
        }
    }

    let air = |range: Range<usize>| range.start.saturating_sub(1)..(range.end + 1).min(side);

    Some((air(columns), air(top..bottom)))
}

/// That part of a picture, the way gpui wants it.
fn crop(pixels: &[[u8; 4]], side: usize, columns: &Range<usize>, rows: &Range<usize>) -> Vec<u8> {
    let mut image = Vec::with_capacity(columns.len() * rows.len() * 4);

    for line in pixels.chunks_exact(side).take(rows.end).skip(rows.start) {
        image.extend_from_slice(line[columns.clone()].as_flattened());
    }

    turn_into_bgra(image.as_chunks_mut().0);
    image
}

/// What turns a colour that was multiplied by each alpha back into what it was,
/// in parts of 65536. Divisions would take as long as to paint the bot.
const INVERSES: [u32; 256] = {
    let mut inverses = [0; 256];
    let mut alpha = 1;

    while alpha < inverses.len() {
        inverses[alpha] = ((255 << 16) + alpha as u32 / 2) / alpha as u32;
        alpha += 1;
    }

    inverses
};

/// What gpui wants: blue, green, red and alpha, with colours as they are and
/// not multiplied by it. It reorders them all and then mends a few, which is
/// twice as fast as both things at once.
fn turn_into_bgra(pixels: &mut [[u8; 4]]) {
    for pixel in &mut *pixels {
        let [red, green, blue, alpha] = *pixel;

        *pixel = [blue, green, red, alpha];
    }

    for [colors @ .., alpha] in pixels {
        if matches!(alpha, 0 | 255) {
            continue;
        }

        let inverse = INVERSES[usize::from(*alpha)];

        *colors =
            colors.map(|color| ((u32::from(color) * inverse + (1 << 15)) >> 16).min(255) as u8);
    }
}

#[cfg(test)]
mod tests {
    use botijo::{Drawing, Options, Painter, Rgb};

    use super::*;

    fn bgra(pixel: [u8; 4]) -> [u8; 4] {
        let mut pixels = [pixel];

        turn_into_bgra(&mut pixels);
        pixels[0]
    }

    #[test]
    fn should_give_colours_as_they_are_before_their_alpha() {
        assert_eq!(bgra([128, 64, 0, 128]), [0, 128, 255, 128]);
        assert_eq!(bgra([10, 20, 30, 255]), [30, 20, 10, 255]);
        assert_eq!(bgra([0, 0, 0, 0]), [0, 0, 0, 0]);
        // Rounding may leave a channel a bit over its alpha.
        assert_eq!(bgra([101, 0, 0, 100]), [0, 0, 255, 100]);

        for alpha in 1..=255_u8 {
            for color in 0..=alpha {
                let [blue, ..] = bgra([0, 0, color, alpha]);
                let exact = f64::from(color) * 255.0 / f64::from(alpha);

                assert!((f64::from(blue) - exact).abs() < 0.51, "{color} of {alpha}");
            }
        }
    }

    #[test]
    fn should_leave_out_what_is_empty() {
        let mut pixels = vec![[0; 4]; 8 * 8];

        pixels[2 * 8 + 3] = [1, 1, 1, 1];
        pixels[5 * 8 + 4] = [255; 4];

        assert_eq!(filled(&pixels, 8), Some((2..6, 1..7)));
        assert_eq!(filled(&[[9; 4]; 9], 3), Some((0..3, 0..3)));
        assert_eq!(filled(&[[0; 4]; 9], 3), None);
        assert_eq!(filled(&[], 0), None);
    }

    #[test]
    fn should_print_a_bot_where_it_is_in_its_canvas() {
        let options = Options::new("ada").color(Rgb(255, 0, 0));
        let mut painter = Painter::new().margin(0.25);
        let picture = painter.paint(&Drawing::still(&options), 64);
        let print = Print::of(picture, &Stage::default()).expect("something to see");
        let [left, top, width, height] = print.bounds;
        let size = print.image.size(0);

        assert!(left > 0.0 && top > 0.0 && left + width < 64.0 && top + height < 64.0);
        assert_eq!([size.width.0 as f32, size.height.0 as f32], [width, height]);
    }

    #[test]
    fn should_throw_its_picture_away_when_nobody_has_it() {
        let stage = Stage::default();
        let mut painter = Painter::new();
        let picture = painter.paint(&Drawing::still(&Options::new("ada")), 32);
        let print = std::rc::Rc::new(Print::of(picture, &stage).expect("something to see"));
        let frame = std::rc::Rc::clone(&print);

        drop(print);
        assert_eq!(stage.waste(), 0);

        drop(frame);
        assert_eq!(stage.waste(), 1);
    }
}
