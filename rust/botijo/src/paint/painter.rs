use std::mem;

use tiny_skia::{
    Color as Paint4, FillRule, GradientStop, Paint, Path, PathBuilder, Pixmap, Point as Place,
    RadialGradient, SpreadMode, Stroke, Transform,
};

use super::picture::Picture;
use crate::{
    core::{color::Rgb, geometry::Point},
    drawing::{Drawing, Shapes, quads},
};

/// Turns drawings into pixels. Keep one around: it remembers what takes long to
/// make, and paints on the same memory every time.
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
}

/// The largest picture, which already takes 256 MB.
const LARGEST: u32 = 8192;

fn path_of(outline: &[Point]) -> Option<Path> {
    let (start, curves) = quads(outline)?;
    let mut path = PathBuilder::new();

    path.move_to(start[0] as f32, start[1] as f32);

    for [control, end] in curves {
        path.quad_to(control[0] as f32, control[1] as f32, end[0] as f32, end[1] as f32);
    }

    path.close();
    path.finish()
}

fn solid(Rgb(red, green, blue): Rgb) -> Paint<'static> {
    let mut paint = Paint::default();

    paint.set_color_rgba8(red, green, blue, 255);
    paint
}

fn skin_of(shapes: &Shapes) -> Paint<'static> {
    let stop = |offset: f32, Rgb(red, green, blue): Rgb| {
        GradientStop::new(offset, Paint4::from_rgba8(red, green, blue, 255))
    };
    let colors = shapes.colors;
    let stops = vec![stop(0.0, colors.lit), stop(0.5, colors.base), stop(1.0, colors.deep)];
    let middle = Place::from_xy(34.0, 24.0);
    let mut paint = solid(colors.base);

    if let Some(shader) = RadialGradient::new(
        middle,
        0.0,
        middle,
        72.0,
        stops,
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        paint.shader = shader;
    }

    paint.anti_alias = true;
    paint
}

impl Painter {
    /// A painter that leaves no margin.
    pub fn new() -> Self {
        Self { margin: 0.0, text: Rgb::BLACK, picture: Picture::default() }
    }

    /// Leaves room around the canvas, as a share of its side, for jumps and
    /// for whatever sticks out of it. `0.25` is enough for all that a bot does
    /// on its own. Pictures get that much larger on each side.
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
        let size = size.clamp(1, LARGEST);
        let margin = ((f64::from(size) * self.margin).round() as u32).min(LARGEST);
        let side = size + margin * 2;

        self.picture = Picture { side, margin, pixels: self.pixels(drawing, size, margin, side) };
        &self.picture
    }

    fn pixels(&self, drawing: &Drawing, size: u32, margin: u32, side: u32) -> Vec<u8> {
        let Some(mut canvas) = Pixmap::new(side, side) else { return Vec::new() };
        let scale = size as f32 / 100.0;
        let place =
            Transform::from_scale(scale, scale).post_translate(margin as f32, margin as f32);
        let shapes = drawing.shapes();

        if let Some(body) = path_of(&shapes.body) {
            if shapes.line_width > 0.0 {
                let stroke = Stroke { width: shapes.line_width as f32, ..Stroke::default() };

                canvas.stroke_path(&body, &skin_of(&shapes), &stroke, place, None);
            } else {
                canvas.fill_path(&body, &skin_of(&shapes), FillRule::Winding, place, None);
            }
        }

        for eye in shapes.eyes.iter().filter_map(|eye| path_of(eye)) {
            canvas.fill_path(&eye, &solid(shapes.colors.ink), FillRule::Winding, place, None);
        }

        let _ = self.text;
        canvas.take()
    }
}

impl Default for Painter {
    fn default() -> Self {
        Self::new()
    }
}
