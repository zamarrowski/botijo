use super::finishes::Finish;
use crate::core::{
    color::{Oklch, Rgb, mix, to_oklch, to_rgb, turn_between},
    geometry::clamp,
};

/// Colours of a body, from the side that faces the light to the other.
pub(crate) type Paint = [Rgb; 2];

/// The colours a paint turns into under the light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub struct Tones {
    /// What it was painted with: the side that faces the light, and the other.
    pub paint: [Rgb; 2],
    /// Where the light falls.
    pub lit: Rgb,
    /// Most of the surface.
    pub base: Rgb,
    /// Side that turns away from the light.
    pub deep: Rgb,
    /// Edge that faces the light.
    pub rim: Rgb,
    /// Darkest part of the shadow, and what falls on the floor.
    pub dark: Rgb,
    /// Light that comes back through the body on the shadow side.
    pub glow: Rgb,
    /// The eyes.
    pub ink: Rgb,
}

const SUN: f64 = 1.745;
const NIGHT: f64 = 4.974;
const DARK_BODY: f64 = 0.52;
const FAR_APART: f64 = 0.12;

fn toward(hue: f64, goal: f64, most: f64) -> f64 {
    hue + clamp(turn_between(hue, goal), -most, most)
}

fn ink_on(body: Rgb) -> Rgb {
    let [lightness, _, hue] = to_oklch(body);

    if lightness < DARK_BODY { Rgb::WHITE } else { to_rgb([0.2, 0.045, toward(hue, NIGHT, 0.5)]) }
}

fn distance_between(from: Oklch, to: Oklch) -> f64 {
    let apart = [
        from[0] - to[0],
        from[1] * from[2].cos() - to[1] * to[2].cos(),
        from[1] * from[2].sin() - to[1] * to[2].sin(),
    ];

    apart.iter().map(|gap| gap * gap).sum::<f64>().sqrt()
}

fn shaded([lightness, chroma, hue]: Oklch, amount: f64) -> Rgb {
    to_rgb([
        lightness - 0.11 * amount,
        chroma * (1.0 + 0.08 * amount),
        toward(hue, NIGHT, 0.2 * amount),
    ])
}

fn vinyl(paint: Paint) -> Tones {
    let near = to_oklch(paint[0]);
    let far = to_oklch(paint[1]);
    let [lightness, chroma, hue] = near;
    let headroom = 1.2 - lightness;
    let spread = clamp(distance_between(near, far) / FAR_APART, 0.0, 1.0);
    let base = mix(paint[0], paint[1], 0.5);

    Tones {
        paint,
        base,
        lit: to_rgb([
            (lightness + headroom * 0.2).min(0.985),
            chroma * 0.9,
            toward(hue, SUN, 0.16),
        ]),
        rim: to_rgb([
            clamp(lightness + headroom * 0.38, 0.4, lightness.max(0.955)),
            chroma * 0.72,
            toward(hue, SUN, 0.2),
        ]),
        deep: shaded(far, 1.0 - spread),
        dark: shaded(far, 1.8 - spread),
        glow: to_rgb([far[0] + 0.085, far[1] * 1.2, toward(far[2], SUN, 0.2)]),
        ink: ink_on(base),
    }
}

fn nacre(paint: Paint) -> Tones {
    let [[_, _, near], [_, _, far]] = paint.map(to_oklch);
    let base = to_rgb([0.95, 0.036, near]);

    Tones {
        paint,
        base,
        lit: to_rgb([0.97, 0.04, near - 0.9]),
        rim: to_rgb([0.83, 0.15, near - 1.6]),
        deep: to_rgb([0.82, 0.14, far + 1.2]),
        dark: to_rgb([0.69, 0.18, far + 0.25]),
        glow: to_rgb([0.91, 0.14, far - 2.2]),
        ink: ink_on(base),
    }
}

pub(crate) fn tones_of(paint: Paint, finish: Finish) -> Tones {
    if finish == Finish::Pearl {
        return nacre(paint);
    }

    let tones = vinyl(paint);

    if finish.recipe().rim > 0.0 {
        return tones;
    }

    Tones { lit: paint[0], deep: paint[1], ..tones }
}

/// Colours somewhere between those of two bots.
pub(crate) fn mix_tones(from: &Tones, to: &Tones, amount: f64, finish: Finish) -> Tones {
    let [light, shade] = [0, 1].map(|side| mix(from.paint[side], to.paint[side], amount));

    Tones { ink: mix(from.ink, to.ink, amount), ..tones_of([light, shade], finish) }
}
