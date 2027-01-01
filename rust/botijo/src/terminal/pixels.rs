use super::{dots::Scale, fit::Fit};
use crate::{drawing::Drawing, paint::Painter, render::finishes::Finish};

/// A picture of an area of the terminal, for those that can show real pixels.
/// There is nothing around the bot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pixels {
    size: [usize; 2],
    premultiplied: Vec<[u8; 4]>,
}

/// About the most that the shortest side of an area gets. Its bot is smooth with
/// these at any size, and with more of them it would take longer to send.
const MOST: f64 = 256.0;
/// How many pixels are painted for each one of these, so that the edges are
/// smooth wherever they fall. A bot wider than this does not need it.
const FINE: f64 = 1.5;
const LARGE: f64 = 180.0;

/// What a pixel is made of, along an axis: some of those that were painted, from
/// the first one on, and how much there is of each.
struct Mix {
    first: usize,
    shares: Vec<f32>,
}

/// How far the hair of a body goes out of it, in units of the canvas.
pub(super) fn hair_of(finish: Finish) -> f64 {
    match finish {
        Finish::Plush => 4.5,
        Finish::Fuzz => 4.0,
        _ => 0.0,
    }
}

/// What each pixel is made of, when there are `painted` ones to take from.
fn mixes(scale: Scale, painted: usize) -> Vec<Mix> {
    let edge = |at: usize| (scale.from + at as f64 * scale.step).clamp(0.0, painted as f64);
    let mix = |at: usize| {
        let [start, end] = [edge(at), edge(at + 1)];
        let [first, last] = [start.floor() as usize, end.ceil() as usize];
        let share = |pixel: usize| (end.min(pixel as f64 + 1.0) - start.max(pixel as f64)) as f32;

        Mix { first, shares: (first..last).map(|at| share(at) / scale.step as f32).collect() }
    };

    (0..scale.count).map(mix).collect()
}

/// Adds some of each pixel of a line to the one at its place.
fn pour(line: &[[u8; 4]], share: f32, sums: &mut [[f32; 4]]) {
    for (sum, pixel) in sums.iter_mut().zip(line) {
        *sum = [0, 1, 2, 3].map(|channel| sum[channel] + f32::from(pixel[channel]) * share);
    }
}

fn blend(line: &[[f32; 4]], mix: &Mix) -> [u8; 4] {
    let mut sum = [0.5; 4];

    for (pixel, share) in line[mix.first..].iter().zip(&mix.shares) {
        sum = [0, 1, 2, 3].map(|channel| sum[channel] + pixel[channel] * share);
    }

    sum.map(|value| value as u8)
}

impl Pixels {
    /// Paints a drawing in an area of that many cells, given how many pixels a
    /// cell has.
    pub(super) fn of(
        painter: &mut Painter,
        drawing: &Drawing,
        fit: Fit,
        cells: [u16; 2],
        cell: [f64; 2],
    ) -> Self {
        let full = [0, 1].map(|axis| f64::from(cells[axis]) * cell[axis]);
        let share = (MOST / full[0].min(full[1])).min(1.0);
        // Each row of cells has a whole number of lines. Some terminals show it on
        // its own, and the edges would have a step between one row and the next.
        let lines = (cell[1] * share).round().max(1.0);
        let width = (full[0] * lines / cell[1]).floor().max(1.0);
        let size = [width, lines * f64::from(cells[1])].map(|length| length as usize);
        // How many there are in the width of a cell.
        let density = [0, 1].map(|axis| size[axis] as f64 / full[axis] * cell[0]);
        let side = fit.side() * density[0].max(density[1]);
        let side = (side * FINE).min(LARGE).max(side).ceil();
        let picture = painter.paint(drawing, side as u32);
        let width = picture.side() as usize;
        let painted = picture.premultiplied().as_chunks().0;
        let margin = f64::from(picture.margin());
        let [across, down] =
            fit.scales(density, size, margin, side / 100.0).map(|scale| mixes(scale, width));
        let mut premultiplied = Vec::with_capacity(size[0] * size[1]);
        let mut sums = vec![[0.0; 4]; width];

        for row in down {
            sums.fill([0.0; 4]);

            for (line, share) in painted.chunks_exact(width).skip(row.first).zip(row.shares) {
                pour(line, share, &mut sums);
            }

            premultiplied.extend(across.iter().map(|mix| blend(&sums, mix)));
        }

        Self { size, premultiplied }
    }

    /// How many pixels it has, across and down.
    pub fn size(&self) -> [usize; 2] {
        self.size
    }

    /// Its pixels from left to right and then down: red, green, blue and alpha,
    /// with the colours multiplied by the alpha already.
    pub fn premultiplied(&self) -> &[[u8; 4]] {
        &self.premultiplied
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Color, Drawing, Finish, Gesture, Options, Shape,
        engine::Bot,
        terminal::{CellPainter, Pixels},
    };

    const CELL: [u16; 2] = [10, 20];

    fn ada(size: f64) -> Options {
        Options::new("ada").shape(Shape::Circle).color(Color::Milk).size(size)
    }

    fn painted(columns: u16, rows: u16, cell: [u16; 2]) -> Pixels {
        let mut painter = CellPainter::new().cell_size(cell);
        let drawing = Drawing::still(&ada(painter.pixel_size_in(columns, rows)));

        painter.pixels(&drawing, columns, rows).clone()
    }

    /// The first and the last of the lines or of the columns with something.
    fn ends(pixels: &Pixels, axis: usize) -> [usize; 2] {
        let width = pixels.size()[0];
        let places: Vec<usize> = (0..pixels.premultiplied().len())
            .filter(|at| pixels.premultiplied()[*at][3] > 127)
            .map(|at| [at % width, at / width][axis])
            .collect();

        [places.iter().min(), places.iter().max()].map(|end| end.copied().unwrap_or(0))
    }

    #[test]
    fn should_have_the_pixels_of_its_cells() {
        assert_eq!(painted(8, 4, CELL).size(), [80, 80]);
        assert_eq!(painted(12, 5, [9, 19]).size(), [108, 95]);
        assert_eq!(painted(0, 4, CELL).size(), [0, 0]);
        assert_eq!(painted(4, 0, CELL).premultiplied(), [] as [[u8; 4]; 0]);
    }

    #[test]
    fn should_not_have_more_than_anybody_sees() {
        let [width, height] = painted(60, 20, [20, 40]).size();

        assert!(height.abs_diff(256) < 20, "{height}");
        assert_eq!(height % 20, 0, "each row has as many lines as the others");
        assert_eq!(width, height * 3 / 2, "and they are square");
    }

    #[test]
    fn should_stay_round_and_in_the_middle_of_odd_areas() {
        for (columns, rows, cell) in [(30, 4, CELL), (4, 9, CELL), (13, 6, [9, 19]), (1, 1, CELL)] {
            let pixels = painted(columns, rows, cell);
            let spans = [0, 1].map(|axis| ends(&pixels, axis));
            let [across, down] = spans.map(|[low, high]| (high - low) as f64);

            assert!((across - down).abs() <= 1.0, "{columns} x {rows}: {spans:?}");

            for (axis, [low, high]) in spans.into_iter().enumerate() {
                let after = pixels.size()[axis] - 1 - high;

                assert!(low.abs_diff(after) <= 1, "{columns} x {rows}: {spans:?}");
            }
        }
    }

    #[test]
    fn should_leave_what_is_around_as_it_was() {
        let pixels = painted(16, 8, CELL);
        let corners = [0, 159, 159 * 160, 160 * 160 - 1];

        assert!(corners.into_iter().all(|at| pixels.premultiplied()[at] == [0; 4]));
        assert_eq!(pixels.premultiplied()[80 * 160 + 80][3], 255);
    }

    #[test]
    fn should_have_room_for_its_hair() {
        for finish in Finish::ALL {
            let mut painter = CellPainter::new();
            let bot = ada(painter.pixel_size_in(8, 4)).finish(*finish);
            let pixels = painter.pixels(&Drawing::still(&bot), 8, 4);
            let solid = |line: &[[u8; 4]]| line.iter().filter(|pixel| pixel[3] > 200).count();
            let [first, last] = [0, 79].map(|row| solid(&pixels.premultiplied()[row * 80..][..80]));

            assert!(first < 20 && last < 20, "{finish} is cut: {first} and {last}");
        }
    }

    #[test]
    fn should_never_be_cut_however_high_it_jumps() {
        let mut painter = CellPainter::new();
        let mut bot = Bot::new(ada(painter.pixel_size_in(8, 4)));

        bot.play(Gesture::Hop);

        for frame in 0..60 {
            bot.advance(1.0 / 30.0);

            let pixels = painter.pixels(&bot.drawing(), 8, 4);
            let full = pixels.premultiplied()[..80].iter().filter(|pixel| pixel[3] == 255).count();

            assert!(full < 40, "the top of its head is flat in frame {frame}: {full}");
        }
    }
}
