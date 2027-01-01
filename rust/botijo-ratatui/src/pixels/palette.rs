use std::{collections::HashMap, iter::repeat_n};

/// Red, green, blue and alpha, with the colours multiplied by the alpha.
pub(super) type Color = [u8; 4];

/// The few colours that a picture is sent with, which makes it several times
/// lighter. They stay from one picture to the next, so that nothing flickers.
#[derive(Clone, Debug, Default)]
pub(super) struct Palette {
    colors: Vec<Color>,
    /// Which one of them stands for each colour that has been seen.
    places: HashMap<Color, u8>,
    /// How wrong the worst of them was when they were chosen.
    flaw: f64,
}

/// Nobody tells apart two colours that are in the same step.
const STEP: u16 = 4;
/// How many pixels there are for each colour, and how many colours are enough for
/// a small picture, where each of them weighs more than it helps.
const PIXELS: usize = 64;
const FEWEST: usize = 160;
/// Some places are left for the colours that come later.
const SPARE: usize = 5;
/// Everything is chosen again when something is this many times worse than it was,
/// unless nobody would see it.
const WORSE: f64 = 2.0;
const UNSEEN: f64 = 150.0;

fn rounded(color: Color) -> Color {
    color.map(|value| ((u16::from(value) + STEP / 2) / STEP * STEP).min(255) as u8)
}

fn distance(one: Color, other: Color) -> u32 {
    one.iter().zip(other).map(|(one, other)| u32::from(one.abs_diff(other)).pow(2)).sum()
}

/// A colour that has to be learnt.
#[derive(Clone, Copy, Debug)]
struct New {
    color: Color,
    /// A wrong colour is seen more the more pixels have it. This is what keeps a
    /// smooth body from having bands, which would happen if each colour counted
    /// the same as one of the few pixels of an edge.
    weight: f64,
    /// How far the closest one of the palette is, squared, and its place.
    closest: (u32, u8),
}

impl New {
    fn flaw(&self) -> f64 {
        f64::from(self.closest.0) * self.weight
    }
}

/// Gives some colours the one at a place of the palette, if it is closer than the
/// one that they have.
fn offer(news: &mut [New], color: Color, place: usize) {
    for new in news {
        new.closest = new.closest.min((distance(new.color, color), place as u8));
    }
}

/// Some pixels in a row that have the same colour.
type Run = (Color, usize);

/// The colours of some runs, each one once.
fn distinct(mut runs: Vec<Run>) -> Vec<New> {
    let new = |same: &[Run]| New {
        color: same[0].0,
        weight: (same.iter().map(|run| run.1).sum::<usize>() as f64).sqrt(),
        closest: (u32::MAX, 0),
    };

    runs.sort_unstable();
    runs.chunk_by(|one, other| one.0 == other.0).map(new).collect()
}

impl Palette {
    pub(super) fn colors(&self) -> &[Color] {
        &self.colors
    }

    /// Which colour stands for each pixel, when there can be that many at most.
    pub(super) fn places_of(&mut self, pixels: &[Color], most: usize) -> Vec<u8> {
        let room = (pixels.len() / PIXELS).max(FEWEST).min(most);
        let pixels: Vec<Color> = pixels.iter().copied().map(rounded).collect();
        let runs: Vec<Run> =
            pixels.chunk_by(|one, other| one == other).map(|run| (run[0], run.len())).collect();
        let is_new = |(color, _): &Run| !self.places.contains_key(color);
        let news = distinct(runs.iter().copied().filter(is_new).collect());

        if self.colors.len() > room || self.learn(news, room) > (self.flaw * WORSE).max(UNSEEN) {
            *self = Self::default();
            self.flaw = self.learn(distinct(runs.clone()), room - room / SPARE);
        }

        runs.iter().flat_map(|(color, count)| repeat_n(self.places[color], *count)).collect()
    }

    /// Finds who stands for some new colours. Those that would be seen the most
    /// become part of the palette, while there is room. Returns how wrong the
    /// worst of them ends up.
    fn learn(&mut self, mut news: Vec<New>, room: usize) -> f64 {
        for (place, color) in self.colors.iter().enumerate() {
            offer(&mut news, *color, place);
        }

        let flaw = loop {
            let worst = news.iter().max_by(|one, other| one.flaw().total_cmp(&other.flaw()));
            let Some(worst) = worst.copied().filter(|worst| worst.closest.0 > 0) else { break 0.0 };

            if self.colors.len() >= room {
                break worst.flaw();
            }

            offer(&mut news, worst.color, self.colors.len());
            self.colors.push(worst.color);
        };

        self.places.extend(news.iter().map(|new| (new.color, new.closest.1)));
        flaw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ramp of greens, which gets lighter with each pixel.
    fn ramp(from: u8, count: usize) -> Vec<Color> {
        (0..count).map(|at| [20, from.saturating_add((at / 64) as u8), 90, 255]).collect()
    }

    const MOST: usize = 256;

    fn worst_of(palette: &mut Palette, pixels: &[Color]) -> u32 {
        let places = palette.places_of(pixels, MOST);

        pixels
            .iter()
            .zip(places)
            .map(|(pixel, place)| distance(*pixel, palette.colors()[usize::from(place)]))
            .max()
            .unwrap_or(0)
    }

    #[test]
    fn should_stay_close_to_every_colour() {
        let mut palette = Palette::default();
        let mut pixels = ramp(0, 16000);

        pixels.extend([[0; 4], [255; 4], [200, 0, 0, 255], [10, 10, 10, 30]]);

        assert!(worst_of(&mut palette, &pixels) <= 25);
        assert!(palette.colors().len() <= MOST);
    }

    #[test]
    fn should_use_as_few_colours_as_it_is_told() {
        let mut palette = Palette::default();

        palette.places_of(&ramp(0, 16000), MOST);
        assert!(palette.colors().len() > 48);

        palette.places_of(&ramp(0, 16000), 48);
        assert!(palette.colors().len() <= 48);
    }

    #[test]
    fn should_choose_the_colours_of_many_pixels_before_those_of_a_few() {
        let mut palette = Palette::default();
        // Two hundred greens of a body, and as many odd pixels around it.
        let mut pixels = ramp(0, 64 * 200);
        let edge = |at: u8| [at, 255 - at, at.wrapping_mul(37), 255];

        pixels.extend((0..200).map(edge));

        let body = &pixels[..64 * 200];
        let places = palette.places_of(&pixels, 100);
        let wrong = |(pixel, place): (&Color, &u8)| {
            distance(*pixel, palette.colors()[usize::from(*place)]) > 64
        };

        assert!(!body.iter().zip(&places).any(wrong));
    }

    #[test]
    fn should_keep_its_colours_from_one_picture_to_the_next() {
        let mut palette = Palette::default();

        palette.places_of(&ramp(10, 8000), MOST);

        let before = palette.colors().to_vec();
        let places = palette.places_of(&ramp(11, 8000), MOST);

        assert!(palette.colors().starts_with(&before));
        assert_eq!(places.len(), 8000);
    }

    #[test]
    fn should_start_again_when_everything_is_new() {
        let mut palette = Palette::default();
        // More colours than there is room for.
        let noise = |seed: u32| {
            (0..9000_u32)
                .map(move |at| {
                    let value = (at ^ seed).wrapping_mul(0x9E37_79B9);

                    [(value >> 24) as u8, (value >> 16) as u8, (value >> 8) as u8, 255]
                })
                .collect::<Vec<_>>()
        };

        palette.places_of(&noise(1), MOST);
        palette.places_of(&noise(7777), MOST);
        palette.places_of(&ramp(0, 9000), MOST);

        assert!(worst_of(&mut palette, &ramp(0, 9000)) <= 25);
    }

    #[test]
    fn should_manage_without_pixels() {
        assert_eq!(Palette::default().places_of(&[], MOST), [] as [u8; 0]);
    }
}
