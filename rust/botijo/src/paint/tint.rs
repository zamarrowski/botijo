use std::array;

use crate::core::color::Rgb;

/// Red, green, blue and alpha, from 0 to 255. Colours are multiplied by their
/// alpha already.
pub(super) type Tint = [f32; 4];

pub(super) const CLEAR: Tint = [0.0; 4];
const FULL: f32 = 255.0;
/// A float as large as this has no room for decimals.
const WHOLE: f32 = 8_388_608.0;

/// A colour that lets part of what is behind it through.
pub(super) fn tint(Rgb(red, green, blue): Rgb, opacity: f32) -> Tint {
    [f32::from(red), f32::from(green), f32::from(blue), FULL].map(|channel| channel * opacity)
}

pub(super) fn faded(color: Tint, amount: f32) -> Tint {
    color.map(|channel| channel * amount)
}

pub(super) fn mix<const N: usize>(from: [f32; N], to: [f32; N], amount: f32) -> [f32; N] {
    array::from_fn(|index| from[index] + (to[index] - from[index]) * amount)
}

/// How much of what is behind a colour can be seen.
pub(super) fn gap_in(color: Tint) -> f32 {
    1.0 - color[3] * (1.0 / FULL)
}

/// Puts a colour on top of another one.
pub(super) fn over(above: Tint, below: Tint) -> Tint {
    let gap = gap_in(above);

    array::from_fn(|channel| above[channel] + below[channel] * gap)
}

/// The closest whole number, for one from 0 to 255. It is in the last byte of a
/// large float, which is much faster to get than what a conversion with all its
/// checks takes.
fn whole(channel: f32) -> u8 {
    (channel + WHOLE).to_bits() as u8
}

/// Puts the colours of a row on top of its pixels.
pub(super) fn put(colors: &[Tint], pixels: &mut [u8]) {
    let (pixels, _) = pixels.as_chunks_mut();

    if pixels.as_flattened().iter().fold(0, |any, byte| any | byte) == 0 {
        for (pixel, color) in pixels.as_flattened_mut().iter_mut().zip(colors.as_flattened()) {
            *pixel = whole(*color);
        }

        return;
    }

    for (pixel, color) in pixels.iter_mut().zip(colors) {
        let gap = gap_in(*color);
        let below: [u8; 4] = *pixel;

        *pixel = array::from_fn(|channel| whole(color[channel] + f32::from(below[channel]) * gap));
    }
}

/// Mixes the pixels of a row with those of another one.
pub(super) fn mix_pixels(from: &[u8], to: &mut [u8], amount: f32) {
    for (to, from) in to.iter_mut().zip(from) {
        let [from, now] = [*from, *to].map(f32::from);

        *to = whole(from + (now - from) * amount);
    }
}

/// Where the colour of a gradient starts to change, for how long, and by how
/// much.
#[derive(Clone, Copy, Debug)]
struct Ramp {
    from: f32,
    length: f32,
    slope: [f32; 4],
}

/// Colours and opacities along a line that goes from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub(super) struct Gradient<const STOPS: usize> {
    start: [f32; 4],
    ramps: [Ramp; STOPS],
}

impl<const STOPS: usize> Gradient<STOPS> {
    /// From the first place to the last one.
    pub(super) fn new(stops: [(f32, Rgb, f64); STOPS]) -> Self {
        let values = stops.map(|(_, Rgb(red, green, blue), opacity)| {
            [f32::from(red), f32::from(green), f32::from(blue), opacity as f32]
        });
        let ramps = array::from_fn(|index| {
            let next = (index + 1).min(STOPS - 1);
            let (from, length) = (stops[index].0, stops[next].0 - stops[index].0);
            let slope = array::from_fn(|channel| {
                (values[next][channel] - values[index][channel]) / length.max(f32::MIN_POSITIVE)
            });

            Ramp { from, length, slope }
        });

        Self { start: values[0], ramps }
    }

    /// Whether it is the same all along.
    pub(super) fn is_plain(&self) -> bool {
        self.ramps.iter().all(|ramp| ramp.slope == [0.0; 4])
    }

    pub(super) fn at(&self, place: f32) -> Tint {
        let [red, green, blue, opacity] = self.ramps.iter().fold(self.start, |color, ramp| {
            let way = (place - ramp.from).clamp(0.0, ramp.length);

            array::from_fn(|channel| color[channel] + ramp.slope[channel] * way)
        });

        [red * opacity, green * opacity, blue * opacity, FULL * opacity]
    }
}
