use std::mem;

use super::{
    area::Area,
    canvas::Canvas,
    picture::Picture,
    scene::{self, Studio},
    view::View,
};
use crate::{core::color::Rgb, drawing::Drawing};

/// Turns drawings into pixels. Keep one for each bot: it remembers what takes
/// long to make, and paints on the same memory every time.
///
/// ```
/// use botijo::{Drawing, Options, Painter};
///
/// let mut painter = Painter::new();
/// let picture = painter.paint(&Drawing::still(&Options::new("ada")), 128);
///
/// assert_eq!(picture.side(), 128);
/// assert_eq!(picture.premultiplied().len(), 128 * 128 * 4);
/// ```
#[derive(Clone, Debug)]
pub struct Painter {
    margin: f64,
    text: Rgb,
    picture: Picture,
    canvas: Canvas,
    studio: Studio,
}

/// The largest picture, which already takes 256 MB, and its largest margin.
const LARGEST: u32 = 8192;
const WIDEST: u32 = LARGEST / 4;
/// Pixels that are painted at once. A larger picture goes in bands, so what it
/// takes to paint it does not grow with it.
const BAND: usize = 1 << 20;

/// The bands of a picture, from the top.
fn bands_of(side: usize, pixels: usize) -> impl Iterator<Item = Area> {
    let most = (pixels / side).max(1);

    (0..side).step_by(most).map(move |top| Area {
        left: 0,
        top,
        width: side,
        height: most.min(side - top),
    })
}

impl Painter {
    /// A painter that leaves no margin.
    pub fn new() -> Self {
        Self {
            margin: 0.0,
            text: Rgb::BLACK,
            picture: Picture::default(),
            canvas: Canvas::default(),
            studio: Studio::default(),
        }
    }

    /// Leaves room around the canvas, as a share of its side, for jumps and
    /// for whatever sticks out of it. `0.3` is enough for all that a bot does on
    /// its own, and with `0.25` only the tip of an ear gets cut, when it flips.
    /// Pictures get that much larger on each side, up to 2048 pixels.
    pub fn margin(mut self, share: f64) -> Self {
        self.margin = if share.is_finite() { share.max(0.0) } else { 0.0 };
        self
    }

    /// The colour of the text around the bot. The eyes of a bot of glass are
    /// painted with it, as on the web. It is black unless you say otherwise.
    pub fn text_color(mut self, color: impl Into<Rgb>) -> Self {
        self.set_text_color(color);
        self
    }

    /// Changes that colour later on. Returns whether it is another one.
    pub fn set_text_color(&mut self, color: impl Into<Rgb>) -> bool {
        let color = color.into();

        mem::replace(&mut self.text, color) != color
    }

    /// The last picture it painted. It is empty until there is one.
    pub fn picture(&self) -> &Picture {
        &self.picture
    }

    /// Paints a drawing whose canvas is that many pixels wide and high. The
    /// picture is its own, so copy it if you need it for longer.
    pub fn paint(&mut self, drawing: &Drawing, size: u32) -> &Picture {
        self.paint_in_bands(drawing, size, BAND)
    }

    /// Paints a drawing with no more than some pixels at once, or a row of them.
    pub(super) fn paint_in_bands(
        &mut self,
        drawing: &Drawing,
        size: u32,
        pixels: usize,
    ) -> &Picture {
        let size = size.clamp(1, LARGEST);
        let margin = ((f64::from(size) * self.margin).round() as u32).min(WIDEST);
        let side = size + margin * 2;
        let view = View { scale: f64::from(size) / 100.0, corner: [f64::from(margin); 2] };

        self.canvas.start(side as usize, mem::take(&mut self.picture.pixels));

        for band in bands_of(side as usize, pixels) {
            self.canvas.open(band);
            scene::paint(&mut self.canvas, &mut self.studio, drawing, self.text, &view);
        }

        self.picture = Picture { side, margin, pixels: mem::take(&mut self.canvas.pixels) };

        &self.picture
    }
}

impl Default for Painter {
    fn default() -> Self {
        Self::new()
    }
}
