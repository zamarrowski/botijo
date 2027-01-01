/// Red, green, blue and alpha, from 0 to 1, with the colours multiplied by the
/// alpha already.
pub(super) type Dot = [f32; 4];

/// Where the dots fall on a picture, along one axis and in pixels.
#[derive(Clone, Copy, Debug)]
pub(super) struct Scale {
    /// Where the first dot starts.
    pub(super) from: f64,
    /// How many pixels each one covers. At least one.
    pub(super) step: f64,
    /// How many there are.
    pub(super) count: usize,
}

/// A pixel belongs to one dot or to two of them that are next to each other.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Owner {
    /// The first one. There is a spare dot on each side for the pixels that are
    /// out of the grid, so this counts from the one before the first.
    dot: usize,
    /// How much of the pixel is in it, and how much in the next one.
    shares: [f32; 2],
}

/// What falls on a dot.
#[derive(Clone, Copy, Debug, Default)]
struct Tally {
    paint: Dot,
    /// Pixels that do not count.
    hidden: f32,
}

impl Scale {
    /// The dots that each pixel of a line belongs to.
    fn owners(self, pixels: usize) -> Vec<Owner> {
        (0..pixels)
            .map(|pixel| {
                let start = (pixel as f64 - self.from) / self.step;
                let dot = start.floor().clamp(-1.0, self.count as f64);
                let share = ((dot + 1.0 - start) * self.step).clamp(0.0, 1.0) as f32;

                Owner { dot: (dot + 1.0) as usize, shares: [share, 1.0 - share] }
            })
            .collect()
    }
}

/// A picture as a grid of dots, where each one has the average of what it
/// covers. Pixels that are hidden do not count, and the dots with nothing else
/// take after their neighbours. The picture comes as lines of pixels, with as
/// many lines as pixels they have.
pub(super) fn dots_of(
    pixels: &[[u8; 4]],
    across: Scale,
    down: Scale,
    is_hidden: impl Fn(u32, u32) -> bool,
) -> Vec<Dot> {
    let side = pixels.len().isqrt();
    let width = across.count + 3;
    let columns = across.owners(side);
    let mut tallies = vec![Tally::default(); width * (down.count + 3)];

    for ((y, line), row) in pixels.chunks_exact(side.max(1)).enumerate().zip(down.owners(side)) {
        let mut sums = vec![Tally::default(); width];

        for ((x, pixel), column) in line.iter().enumerate().zip(&columns) {
            if pixel[3] > 0 {
                let tally = Tally::of(*pixel, is_hidden(x as u32, y as u32));

                sums[column.dot].add(&tally, column.shares[0]);
                sums[column.dot + 1].add(&tally, column.shares[1]);
            }
        }

        for (dot, share) in (row.dot..).zip(row.shares) {
            for (tally, sum) in tallies[dot * width..].iter_mut().zip(&sums) {
                tally.add(sum, share);
            }
        }
    }

    let area = (across.step * down.step) as f32;

    tallies
        .chunks_exact(width)
        .skip(1)
        .take(down.count)
        .flat_map(|row| averages(&row[1..=across.count], area))
        .collect()
}

impl Tally {
    fn of(pixel: [u8; 4], hides: bool) -> Self {
        if hides {
            return Self { hidden: 1.0, ..Self::default() };
        }

        Self { paint: pixel.map(|value| f32::from(value) / 255.0), hidden: 0.0 }
    }

    fn add(&mut self, other: &Self, share: f32) {
        for (sum, value) in self.paint.iter_mut().zip(other.paint) {
            *sum += value * share;
        }

        self.hidden += other.hidden * share;
    }

    /// The average of what is not hidden, if there is enough of it.
    fn average(&self, area: f32) -> Option<Dot> {
        let seen = area - self.hidden;

        (seen > area * ENOUGH).then(|| self.paint.map(|sum| (sum / seen).min(1.0)))
    }
}

/// How much of a dot has to be in sight to know its colour.
const ENOUGH: f32 = 0.06;

fn averages(row: &[Tally], area: f32) -> Vec<Dot> {
    let known: Vec<Option<Dot>> = row.iter().map(|tally| tally.average(area)).collect();

    (0..known.len())
        .map(|at| {
            known[at].unwrap_or_else(|| {
                let before = known[..at].iter().rev().flatten().next();
                let after = known[at..].iter().flatten().next();

                match (before, after) {
                    (Some(one), Some(other)) => {
                        [0, 1, 2, 3].map(|channel| f32::midpoint(one[channel], other[channel]))
                    }
                    (one, other) => one.or(other).copied().unwrap_or_default(),
                }
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: [u8; 4] = [255, 0, 0, 255];
    const NOTHING: [u8; 4] = [0; 4];

    fn scale(from: f64, step: f64, count: usize) -> Scale {
        Scale { from, step, count }
    }

    #[test]
    fn should_average_the_pixels_that_each_dot_covers() {
        let half = [RED, NOTHING, RED, NOTHING];
        let whole = scale(0.0, 2.0, 1);

        assert_eq!(dots_of(&half, whole, whole, |_, _| false), [[0.5, 0.0, 0.0, 0.5]]);

        let each = scale(0.0, 1.0, 2);
        let dots = dots_of(&half, each, each, |_, _| false);

        assert_eq!(dots.iter().map(|dot| dot[3]).collect::<Vec<_>>(), [1.0, 0.0, 1.0, 0.0]);
    }

    #[test]
    fn should_share_a_pixel_between_the_dots_it_falls_on() {
        let shifted = scale(-0.25, 1.0, 3);
        let dots = dots_of(&[RED; 4], shifted, scale(0.0, 1.0, 1), |_, _| false);

        assert_eq!(dots.iter().map(|dot| dot[3]).collect::<Vec<_>>(), [0.75, 1.0, 0.25]);
    }

    #[test]
    fn should_guess_what_is_under_hidden_pixels() {
        let each = scale(0.0, 1.0, 3);
        let dots = dots_of(&[RED; 9], each, each, |x, _| x == 1);

        assert_eq!(dots, [[1.0, 0.0, 0.0, 1.0]; 9]);
    }

    #[test]
    fn should_be_transparent_outside_of_the_picture() {
        let dots = dots_of(&[RED], scale(-5.0, 1.0, 3), scale(0.0, 1.0, 2), |_, _| false);

        assert_eq!(dots, [[0.0; 4]; 6]);
    }
}
