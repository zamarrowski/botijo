use botijo::Rgb;
use gpui::{Hsla, Rgba};

/// A colour of gpui the way bots want it, for
/// [`Options::color`](crate::Options::color) and the like. Bots are never see
/// through, so its alpha does not matter.
///
/// ```
/// use botijo_gpui::{Options, rgb_of};
///
/// let ada = Options::new("ada").color(rgb_of(gpui::rgb(0xff7f32)));
/// # assert_eq!(ada.color, Some([botijo_gpui::Rgb(255, 127, 50); 2]));
/// ```
pub fn rgb_of(color: impl Into<Hsla>) -> Rgb {
    let Rgba { r, g, b, .. } = color.into().into();
    let [red, green, blue] = [r, g, b].map(|channel| (channel * 255.0).round() as u8);

    Rgb(red, green, blue)
}
