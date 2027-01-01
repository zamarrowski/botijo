use botijo::Picture;
use egui::{Pos2, Rect, Ui, Vec2, emath::GuiRounding as _};

/// Room around the canvas for jumps, as a share of its side.
pub(crate) const MARGIN: f32 = 0.3;

/// Where the canvas of a bot goes on the screen. Each pixel of its picture
/// falls on one of the screen, so it is sharp whatever the scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    corner: Pos2,
    /// Pixels on each side of the canvas.
    pub(crate) size: u32,
    /// How wide each of them is, in points.
    pixel: f32,
}

impl Place {
    /// The pixels that are closest to a square of the ui.
    pub(crate) fn of(ui: &Ui, square: Rect) -> Self {
        let density = ui.pixels_per_point();
        // Whole layers can be zoomed, as in an `egui::Scene`.
        let to_screen = ui.ctx().layer_transform_to_global(ui.layer_id()).unwrap_or_default();
        let corner = (to_screen * square.min).round_to_pixels(density);
        let zoom = density * to_screen.scaling;
        let wanted = (square.width() * zoom).round().max(1.0);
        let largest = ui.input(|input| input.max_texture_side) as f32 - 2.0;
        let size = wanted.min((largest / (1.0 + MARGIN * 2.0)).floor()).max(1.0);

        Self {
            corner: to_screen.inverse() * corner,
            size: size as u32,
            pixel: wanted / size / zoom,
        }
    }

    /// Where a picture of this size goes, with the margin it has around the
    /// canvas.
    pub(crate) fn frame(&self, picture: &Picture) -> Rect {
        let margin = Vec2::splat(picture.margin() as f32);
        let side = Vec2::splat(picture.side() as f32);

        Rect::from_min_size(self.corner - margin * self.pixel, side * self.pixel)
    }
}
