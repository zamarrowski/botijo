use super::{
    blocks::Blocks,
    cells::Cells,
    colors::Colors,
    fit::{Extent, Fit, extent_of},
    grid::Grid,
    pixels::{Pixels, hair_of},
    profile::Profile,
    sketch::Sketch,
};
use crate::{
    core::{
        color::{Rgb, to_oklch},
        geometry::Point,
    },
    drawing::{Drawing, Shapes},
    motion::pose::Pose,
    paint::Painter,
    render::finishes::Finish,
};

/// Turns drawings into characters for a terminal. Keep one around, as with a
/// [`Painter`].
///
/// ```
/// use botijo::{Drawing, Options, terminal::{Blocks, CellPainter}};
///
/// let mut painter = CellPainter::new().blocks(Blocks::Quadrant);
/// let ada = Options::new("ada").size(painter.size_in(24, 12));
/// let cells = painter.paint(&Drawing::still(&ada), 24, 12);
///
/// print!("{cells}");
/// # assert_eq!((cells.columns(), cells.rows()), (24, 12));
/// ```
#[derive(Clone, Debug)]
pub struct CellPainter {
    blocks: Blocks,
    colors: Colors,
    ground: Option<Rgb>,
    text: Option<Rgb>,
    /// The pixels of a cell, across and down.
    cell: Point,
    painter: Painter,
    /// Where the bot is at rest, to know what is pointed at.
    fit: Fit,
    shown: Option<Shown>,
    cells: Cells,
    pictured: Option<Pictured>,
    pixels: Pixels,
}

/// What the pixels show.
#[derive(Clone, Debug)]
struct Pictured {
    drawing: Drawing,
    size: [u16; 2],
    /// How much of the canvas a pixel takes.
    pixel: f64,
}

/// What the cells show.
#[derive(Clone, Debug)]
struct Shown {
    drawing: Drawing,
    sketch: Sketch,
    /// The colour of the text around it, which its eyes may have.
    text: Rgb,
    /// The colour behind each cell.
    grounds: Vec<Option<Rgb>>,
}

/// The pixels of a cell, when nobody says so.
const CELL: Point = [10.0, 20.0];
/// How many times taller than wide a cell can be. No font goes beyond these.
const RATIOS: [f64; 2] = [1.0, 4.0];
/// No terminal is this wide or this high.
const LARGEST: u16 = 2000;
/// The furthest that a bot goes out of its canvas, which is when it is excited
/// and somebody asks for a gesture on top.
const MARGIN: f64 = 0.48;
/// A bot with fewer pixels than this has larger eyes and fewer details.
const SMALL: f64 = 48.0;
/// Nobody sees a point that moves less than this, in dots and in pixels.
const VISIBLE: f64 = 0.2;
const VISIBLE_PIXELS: f64 = 0.4;
/// The colours that text has most of the times, over a light and over a dark
/// background.
const TEXT: [Rgb; 2] = [Rgb(32, 32, 32), Rgb(224, 224, 224)];
/// A background that is lighter than this has dark text on it.
const LIGHT: f64 = 0.6;

impl CellPainter {
    /// A painter for a terminal that has all colours, with half blocks. It does
    /// not know what is behind the bot.
    pub fn new() -> Self {
        Self {
            blocks: Blocks::default(),
            colors: Colors::default(),
            ground: None,
            text: None,
            cell: CELL,
            painter: Painter::new().margin(MARGIN),
            fit: Fit::default(),
            shown: None,
            cells: Cells::default(),
            pictured: None,
            pixels: Pixels::default(),
        }
    }

    /// Draws as well as a terminal can show. What is not known stays as it was.
    pub fn profile(mut self, profile: &Profile) -> Self {
        self = self.blocks(profile.blocks).colors(profile.colors);

        if let Some(background) = profile.background {
            self = self.background(background);
        }

        if let Some(text) = profile.text {
            self = self.text_color(text);
        }

        if let Some(size) = profile.cell_size {
            self = self.cell_size(size);
        }

        self
    }

    /// The characters to draw with.
    pub fn blocks(mut self, blocks: Blocks) -> Self {
        self.blocks = blocks;
        self.again()
    }

    /// How many colours the terminal has.
    pub fn colors(mut self, colors: Colors) -> Self {
        self.colors = colors;
        self.again()
    }

    /// The colour behind the bot, which shows through a body of glass. With
    /// [half blocks](Blocks::Half) the edge of any body is mixed with it, so that
    /// it looks smooth. The rest have too few colours in a cell for that, and
    /// there the edge is made of whole dots, as it is without a background.
    pub fn background(mut self, color: impl Into<Option<Rgb>>) -> Self {
        self.ground = color.into();
        self.again()
    }

    /// The colour of the text around the bot, which the eyes of a bot of glass
    /// have too. Without one, it goes by how dark the background is.
    pub fn text_color(mut self, color: impl Into<Option<Rgb>>) -> Self {
        self.text = color.into();
        self.again()
    }

    /// How many pixels a cell has, across and down, so that circles are round.
    /// Unless you say so, it is twice as high as wide, and nearly so in most fonts.
    pub fn cell_size(mut self, size: [u16; 2]) -> Self {
        let [width, height] = size.map(|length| f64::from(length.max(1)));

        self.cell = [width, height.clamp(width * RATIOS[0], width * RATIOS[1])];
        self.again()
    }

    /// How many rows make a square with that many columns.
    pub fn rows_for(&self, columns: u16) -> u16 {
        (f64::from(columns) / self.ratio()).round() as u16
    }

    /// The [`size`](crate::Options::size) that a bot has to have to look its
    /// best in an area. Small ones need larger eyes.
    pub fn size_in(&self, columns: u16, rows: u16) -> f64 {
        let [width, height] = self.area(columns, rows);
        let [across, down] = self.density();
        let size = width.min(height) * (across * down).sqrt();

        if size < SMALL { SMALL - 1.0 } else { size }
    }

    /// The same for the [`pixels`](Self::pixels) of that area.
    pub fn pixel_size_in(&self, columns: u16, rows: u16) -> f64 {
        let [width, height] = self.area(columns, rows);

        (width.min(height) * self.cell[0]).max(1.0)
    }

    /// The point of the canvas that is at some place of the area of the last
    /// drawing, which may be in the middle of a cell. It is what
    /// [`Bot::set_pointer`](crate::Bot::set_pointer) and
    /// [`Bot::look_at`](crate::Bot::look_at) expect from a bot of that `size`.
    pub fn point_at(&self, [column, row]: Point, size: f64) -> Point {
        self.fit.canvas_at([column, row * self.ratio()]).map(|at| at * size / 100.0)
    }

    /// The last thing it painted. It is empty until there is one.
    pub fn cells(&self) -> &Cells {
        &self.cells
    }

    /// Whether the last thing it painted is still good for a drawing, because
    /// nobody would see how much it has moved.
    pub fn shows(&self, drawing: &Drawing) -> bool {
        self.shown.as_ref().is_some_and(|shown| shown.is_still(drawing))
            || self.pictured.as_ref().is_some_and(|pictured| pictured.is_still(drawing))
    }

    /// Paints a drawing in an area of that many cells. The bot is in the middle
    /// of it and as large as it can be.
    pub fn paint(&mut self, drawing: &Drawing, columns: u16, rows: u16) -> &Cells {
        let ground = self.ground;

        self.paint_over(drawing, columns, rows, |_, _| ground)
    }

    /// The same over a background that is not the same everywhere. `ground`
    /// tells the colour behind the cell at a column and a row, if it is known.
    pub fn paint_over(
        &mut self,
        drawing: &Drawing,
        columns: u16,
        rows: u16,
        ground: impl Fn(u16, u16) -> Option<Rgb>,
    ) -> &Cells {
        let size = [columns, rows].map(|length| length.min(LARGEST));
        let places = || (0..size[1]).flat_map(|row| (0..size[0]).map(move |column| (column, row)));
        let grounds: Vec<_> = places().map(|(column, row)| ground(column, row)).collect();

        if grounds.is_empty() {
            self.shown = None;
            self.cells = Cells::default();

            return &self.cells;
        }

        let text = self.text_over(grounds[grounds.len() / 2]);
        let is_still = |shown: &Shown| {
            shown.sketch.grid.size == size && shown.text == text && shown.is_still(drawing)
        };
        let shown = self.shown.take().filter(is_still);
        let is_new = shown.as_ref().is_none_or(|shown| shown.grounds != grounds);
        let (drawing, sketch) = match shown {
            Some(Shown { drawing, sketch, .. }) => (drawing, sketch),
            None => (drawing.clone(), self.sketch(drawing, size, text)),
        };

        if is_new {
            let paints = sketch.paints(self.colors);
            let cells = places()
                .zip(&grounds)
                .map(|((column, row), ground)| sketch.cell(column, row, &paints, *ground))
                .collect();

            self.cells.replace(size[0].into(), cells);
        }

        self.shown = Some(Shown { drawing, sketch, text, grounds });
        self.pictured = None;
        &self.cells
    }

    /// Paints an area of that many cells with real pixels, for a terminal that can
    /// show a [picture](Profile::pictures) there. The bot is where it would be if
    /// it was made of [cells](Self::paint), and it wants the
    /// [size](Self::pixel_size_in) that it has in pixels.
    pub fn pixels(&mut self, drawing: &Drawing, columns: u16, rows: u16) -> &Pixels {
        let size = [columns, rows].map(|length| length.min(LARGEST));
        let is_same = |pictured: &Pictured| pictured.size == size && pictured.is_still(drawing);

        if size.contains(&0) {
            self.pictured = None;
            self.pixels = Pixels::default();
        } else if !self.pictured.as_ref().is_some_and(is_same) {
            let shapes = drawing.shapes();
            let fit = self.fit_in(drawing, &shapes, size, hair_of(shapes.finish));

            self.painter.set_text_color(self.text_over(self.ground));
            self.pixels = Pixels::of(&mut self.painter, drawing, fit, size, self.cell);

            let across = fit.side() * self.pixels.size()[0] as f64 / f64::from(size[0]);

            self.pictured =
                Some(Pictured { drawing: drawing.clone(), size, pixel: 100.0 / across });
        }

        self.shown = None;
        &self.pixels
    }

    /// Forgets what it has painted, since it would not look the same now.
    fn again(mut self) -> Self {
        self.shown = None;
        self.pictured = None;
        self
    }

    fn sketch(&mut self, drawing: &Drawing, size: [u16; 2], text: Rgb) -> Sketch {
        let shapes = drawing.shapes();
        // Glass lets the text show through.
        let ink = if shapes.finish == Finish::Glass { text } else { shapes.colors.ink };
        let grid = Grid {
            blocks: self.blocks,
            // Hair is thinner than a dot.
            fit: self.fit_in(drawing, &shapes, size, 0.0),
            density: self.density(),
            size,
        };

        self.painter.set_text_color(text);
        Sketch::of(grid, &mut self.painter, drawing, &shapes, ink, self.colors)
    }

    /// Where a bot goes in an area that it never leaves, and neither does its
    /// hair, which is that long.
    fn fit_in(&mut self, drawing: &Drawing, shapes: &Shapes, size: [u16; 2], hair: f64) -> Fit {
        let area = self.area(size[0], size[1]);
        let [rest, now] = [rest_of(drawing), extent_of(shapes)]
            .map(|extent| extent.map(|[low, high]| [low - hair, high + hair]));

        self.fit = Fit::at_rest(rest, area);
        self.fit.following(rest, now, area)
    }

    /// The colour that text has over a background.
    fn text_over(&self, ground: Option<Rgb>) -> Rgb {
        let is_light = ground.is_some_and(|ground| to_oklch(ground)[0] > LIGHT);

        self.text.unwrap_or(TEXT[usize::from(!is_light)])
    }

    /// How many times taller than wide a cell is.
    fn ratio(&self) -> f64 {
        self.cell[1] / self.cell[0]
    }

    /// The size of an area, in widths of a cell.
    fn area(&self, columns: u16, rows: u16) -> Point {
        [f64::from(columns), f64::from(rows) * self.ratio()]
    }

    /// How many dots there are in the width of a cell, across and down.
    fn density(&self) -> Point {
        let [across, down] = self.blocks.dots();

        [across as f64, down as f64 / self.ratio()]
    }
}

impl Default for CellPainter {
    fn default() -> Self {
        Self::new()
    }
}

impl Pictured {
    /// Whether a drawing would look the same.
    fn is_still(&self, drawing: &Drawing) -> bool {
        drawing.drift(&self.drawing) < self.pixel * VISIBLE_PIXELS
    }
}

impl Shown {
    /// Whether a drawing would look the same.
    fn is_still(&self, drawing: &Drawing) -> bool {
        let dot = 100.0 / self.sketch.grid.dots_across();

        drawing.drift(&self.drawing) < dot * VISIBLE
    }
}

/// The box around the body when it does nothing.
fn rest_of(drawing: &Drawing) -> Extent {
    extent_of(&Drawing { pose: Pose::REST, ..drawing.clone() }.shapes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        core::{colors::Color, shapes::Shape},
        engine::Bot,
        motion::{gestures::Gesture, pose::Channel, states::State},
        options::Options,
        render::badge::Badge,
        terminal::{Cell, CellColor},
    };

    const GROUND: Rgb = Rgb(20, 20, 24);

    fn still(options: &Options, painter: &CellPainter, columns: u16, rows: u16) -> Drawing {
        Drawing::still(&options.clone().size(painter.size_in(columns, rows)))
    }

    fn circle() -> Options {
        Options::new("ada").shape(Shape::Circle).color(Color::Milk)
    }

    fn lightness(color: Option<CellColor>) -> Option<f64> {
        match color {
            Some(CellColor::Rgb(color)) => Some(to_oklch(color)[0]),
            _ => None,
        }
    }

    /// The cells of a line with something darker than a body of milk.
    fn eyes_in(line: &[Cell]) -> Vec<usize> {
        let is_dark = |cell: &Cell| {
            [cell.color, cell.background]
                .into_iter()
                .filter_map(lightness)
                .any(|lightness| lightness < 0.4)
        };

        (0..line.len()).filter(|at| is_dark(&line[*at])).collect()
    }

    /// A still bot drawn with each kind of blocks.
    fn drawn(ground: Option<Rgb>, columns: u16, rows: u16) -> Vec<(Blocks, Cells)> {
        Blocks::ALL
            .iter()
            .map(|blocks| {
                let mut painter = CellPainter::new().blocks(*blocks).background(ground);
                let drawing = still(&circle(), &painter, columns, rows);

                (*blocks, painter.paint(&drawing, columns, rows).clone())
            })
            .collect()
    }

    #[test]
    fn should_leave_alone_what_is_around_the_bot() {
        for (blocks, cells) in [None, Some(GROUND)].map(|ground| drawn(ground, 20, 10)).concat() {
            let lines: Vec<&[Cell]> = cells.lines().collect();
            let corners = [lines[0], lines[9]].map(|line| [line[0], line[1], line[18], line[19]]);

            assert_eq!((cells.columns(), cells.rows()), (20, 10));
            assert_eq!(corners, [[Cell::EMPTY; 4]; 2], "{blocks}");
            assert!(!lines[5][10].is_empty());
        }
    }

    #[test]
    fn should_have_no_dark_fringe_when_the_background_is_unknown() {
        for (blocks, cells) in drawn(None, 24, 12) {
            let is_edge = |cell: &&Cell| !cell.is_empty() && cell.background.is_none();
            let edges = cells.lines().flatten().filter(is_edge);
            let darkest = edges.filter_map(|edge| lightness(edge.color)).fold(1.0, f64::min);

            assert!(darkest > 0.7, "{blocks} has an edge of {darkest}");
        }
    }

    #[test]
    fn should_mix_the_edge_with_a_background_that_is_known() {
        let mut painter = CellPainter::new().background(GROUND);
        let drawing = still(&circle(), &painter, 24, 12);
        let cells = painter.paint(&drawing, 24, 12);
        let halfway = cells.lines().flatten().filter_map(|cell| lightness(cell.color));

        assert!(halfway.into_iter().any(|lightness| (0.35..0.65).contains(&lightness)));
    }

    #[test]
    fn should_show_two_eyes_however_small_it_is() {
        for (columns, rows) in [(6, 3), (8, 4), (12, 6), (24, 12)] {
            for (blocks, cells) in drawn(None, columns, rows) {
                let eyes: Vec<Vec<usize>> = cells.lines().map(eyes_in).collect();

                assert!(
                    eyes.iter().any(|eyes| eyes.len() >= 2),
                    "{blocks} in {columns} x {rows}: {eyes:?}"
                );
            }
        }
    }

    #[test]
    fn should_turn_a_sign_into_a_light_that_fits_where_it_could_not_be_read() {
        let is_red = |Rgb(red, green, blue)| red > 200 && green < 120 && blue < 120;
        let red = |cell: &Cell| {
            let colors = [cell.color, cell.background].into_iter().flatten();

            colors.filter_map(CellColor::rgb).any(is_red)
        };

        for blocks in Blocks::ALL {
            let mut painter = CellPainter::new().blocks(*blocks);
            let drawing = still(&circle().badge(Badge::Error), &painter, 8, 4);
            let cells = painter.paint(&drawing, 8, 4);
            let lights: Vec<(usize, usize)> = cells
                .lines()
                .enumerate()
                .flat_map(|(row, line)| {
                    let found = line.iter().enumerate().filter(|(_, cell)| red(cell));

                    found.map(move |(column, _)| (column, row))
                })
                .collect();

            assert_eq!(lights, [(6, 0), (7, 0)], "{blocks}");
        }
    }

    #[test]
    fn should_fit_any_area() {
        let areas = [(0, 0), (0, 5), (5, 0), (1, 1), (2, 1), (200, 1), (1, 60), (90, 30)];

        for (columns, rows) in areas {
            for (blocks, cells) in drawn(Some(GROUND), columns, rows) {
                let count: usize = cells.lines().map(<[Cell]>::len).sum();
                let expected = usize::from(columns) * usize::from(rows);

                assert_eq!(count, expected, "{blocks} in {columns} x {rows}");
            }
        }
    }

    #[test]
    fn should_be_as_wide_as_high_in_the_middle_of_a_wide_area() {
        let mut painter = CellPainter::new();
        let drawing = still(&circle(), &painter, 60, 12);
        let cells = painter.paint(&drawing, 60, 12);
        let filled = |line: &[Cell]| -> Vec<usize> {
            (0..line.len()).filter(|at| !line[*at].is_empty()).collect()
        };
        let across = cells.lines().map(filled).max_by_key(Vec::len).unwrap_or_default();
        let down = cells.lines().filter(|line| !filled(line).is_empty()).count();

        assert_eq!(across[0], 59 - across[across.len() - 1]);
        assert!(across.len().abs_diff(down * 2) <= 2, "{} x {down}", across.len());
    }

    #[test]
    fn should_know_what_is_pointed_at() {
        let mut painter = CellPainter::new();
        let size = painter.size_in(20, 10);
        let drawing = still(&circle(), &painter, 20, 10);

        painter.paint(&drawing, 20, 10);

        let [x, y] = painter.point_at([10.0, 5.0], size);
        let [left, _] = painter.point_at([0.0, 5.0], size);

        assert!((x - size / 2.0).abs() < 0.5 && (y - size / 2.0).abs() < 0.5, "{x}, {y}");
        assert!((0.0..size * 0.1).contains(&left), "{left}");
    }

    #[test]
    fn should_draw_holes_for_eyes_without_colours() {
        let mut painter = CellPainter::new().colors(Colors::None).background(GROUND);
        let drawing = still(&circle(), &painter, 16, 8);
        let text = painter.paint(&drawing, 16, 8).to_string();
        let holes = text.lines().filter(|line| line.trim().contains([' ', '▀', '▄'])).count();

        assert!(!text.contains('\x1b'), "{text}");
        assert!(text.contains('█') && holes > 0, "{text}");
    }

    #[test]
    fn should_give_small_bots_larger_eyes() {
        let painter = CellPainter::new().blocks(Blocks::Octant);

        assert!(painter.size_in(8, 4) < SMALL);
        assert!(painter.size_in(40, 20) > SMALL);
    }

    #[test]
    fn should_only_change_what_has_moved() {
        let mut painter = CellPainter::new().background(GROUND);
        let mut bot = Bot::new(Options::new("ada").size(painter.size_in(16, 8)));
        let before = painter.paint(&bot.drawing(), 16, 8).clone();

        bot.advance(0.001);
        assert_eq!(*painter.paint(&bot.drawing(), 16, 8), before);

        bot.update(Options::new("ada").size(painter.size_in(16, 8)).state(State::Sleeping));
        bot.play(Gesture::Hop);
        bot.advance(0.5);
        assert_ne!(*painter.paint(&bot.drawing(), 16, 8), before);
    }

    #[test]
    fn should_follow_a_background_that_changes() {
        for finish in [Finish::Gloss, Finish::Glass] {
            let paint = |painter: &mut CellPainter, ground| {
                let drawing = still(&circle().finish(finish), painter, 16, 8);

                painter.paint_over(&drawing, 16, 8, |_, _| Some(ground)).clone()
            };
            let mut painter = CellPainter::new();

            for ground in [Rgb::WHITE, Rgb::BLACK, Rgb::WHITE] {
                let expected = paint(&mut CellPainter::new(), ground);

                assert_eq!(paint(&mut painter, ground), expected, "{finish} over {ground}");
            }
        }
    }

    #[test]
    fn should_forget_its_pixels_when_the_background_changes() {
        let drawing = Drawing::still(&circle().finish(Finish::Glass));
        let mut painter = CellPainter::new().background(Rgb::WHITE);
        let light = painter.pixels(&drawing, 8, 4).clone();
        let mut painter = painter.background(Rgb::BLACK);

        assert_ne!(*painter.pixels(&drawing, 8, 4), light);
    }

    #[test]
    fn should_survive_any_pose() {
        let values = [-9e8, -40.0, -1.0, 0.0, 40.0, 9e8];
        let poses = Channel::ALL.iter().flat_map(|channel| values.map(|value| (*channel, value)));

        for (channel, value) in poses {
            let drawing = Drawing::posed(&circle(), 0.0, |pose| pose[channel] = value);

            for blocks in Blocks::ALL {
                CellPainter::new().blocks(*blocks).paint(&drawing, 12, 6);
            }

            CellPainter::new().pixels(&drawing, 12, 6);
        }
    }
}
