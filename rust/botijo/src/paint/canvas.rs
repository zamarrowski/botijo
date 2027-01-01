use std::{fmt, mem, ops::Range};

use super::{
    area::Area,
    contours::Contours,
    grid::{Field, Grid, REACH, Reader},
    stamp::Stamp,
    stencil::{FAINT, Stencil},
    tint::{Tint, faded, mix_pixels, put},
    view::{Spot, Turned},
};

/// What shapes are painted with.
pub(super) trait Ink {
    /// The colours for some pixels of a row, from one of its columns on. There
    /// is as much of each one as the shape covers of its pixel.
    fn fill(&mut self, place: [usize; 2], covers: &[f32], colors: &mut [Tint]);
}

/// The same colour everywhere.
impl Ink for Tint {
    fn fill(&mut self, _: [usize; 2], covers: &[f32], colors: &mut [Tint]) {
        for (color, cover) in colors.iter_mut().zip(covers) {
            *color = faded(*self, *cover);
        }
    }
}

/// A colour for the middle of each pixel.
pub(super) struct Blend<Color>(pub(super) Color);

impl<Color: Fn(f32, f32) -> Tint> Ink for Blend<Color> {
    fn fill(&mut self, [column, row]: [usize; 2], covers: &[f32], colors: &mut [Tint]) {
        let (x, y) = (column as f32 + 0.5, row as f32 + 0.5);

        for (index, (color, cover)) in colors.iter_mut().zip(covers).enumerate() {
            *color = faded(self.0(x + index as f32, y), *cover);
        }
    }
}

/// The same colour, as strong as a field says.
struct Haze<'a> {
    left: usize,
    strength: Reader<'a, 1>,
    color: Tint,
}

impl Ink for Haze<'_> {
    fn fill(&mut self, [column, row]: [usize; 2], covers: &[f32], colors: &mut [Tint]) {
        self.strength.go(row as f32 + 0.5);

        let strength = self.strength.read(column - self.left, covers.len());

        for ((color, [strength]), cover) in colors.iter_mut().zip(strength).zip(covers) {
            *color = faded(self.color, strength * cover);
        }
    }
}

/// Cells that fit in what a blur mixes. With more of them it looks the same.
const FINE: f32 = 2.0;

/// The pixels of a picture, and what it takes to put shapes on them.
#[derive(Clone, Default)]
pub(super) struct Canvas {
    side: usize,
    /// What is being painted of it.
    window: Area,
    pub(super) pixels: Vec<u8>,
    contours: Contours,
    stencil: Stencil,
    /// What other shapes are cut with.
    pattern: Stencil,
    /// What is out of focus.
    haze: Field<1>,
    spare: Vec<f32>,
    /// What goes on a row of pixels.
    colors: Vec<Tint>,
}

impl fmt::Debug for Canvas {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Canvas").field("side", &self.side).finish_non_exhaustive()
    }
}

impl Canvas {
    /// Starts a picture with nothing on it, on the pixels of another one.
    pub(super) fn start(&mut self, side: usize, pixels: Vec<u8>) {
        self.side = side;
        self.pixels = pixels;
        self.pixels.clear();
        self.pixels.resize(side * side * 4, 0);
    }

    /// Chooses the part of it to paint.
    pub(super) fn open(&mut self, window: Area) {
        self.window = window;
    }

    pub(super) fn area(&self) -> Area {
        self.window
    }

    /// Chooses the pixels that some lines enclose, and says where they are.
    pub(super) fn cut(&mut self, draw: impl FnOnce(&mut Contours)) -> Area {
        self.contours.clear();
        draw(&mut self.contours);
        self.stencil.cut(&self.contours, self.area());
        self.stencil.area()
    }

    /// Paints the pixels that have been chosen.
    pub(super) fn paint(&mut self, ink: &mut impl Ink) {
        let stencil = mem::take(&mut self.stencil);

        self.paint_through(&stencil, ink);
        self.stencil = stencil;
    }

    /// Paints the pixels that a stencil leaves.
    pub(super) fn paint_through(&mut self, stencil: &Stencil, ink: &mut impl Ink) {
        let Area { left, top, width, .. } = stencil.area();

        self.colors.resize(width.max(self.colors.len()), [0.0; 4]);

        for (row, covers) in (top..).zip(stencil.rows()) {
            let Some(first) = covers.iter().position(|cover| *cover > FAINT) else { continue };
            let last = covers.iter().rposition(|cover| *cover > FAINT).unwrap_or(first);
            let (covers, column) = (&covers[first..=last], left + first);
            let start = (row * self.side + column) * 4;
            let colors = &mut self.colors[..covers.len()];

            ink.fill([column, row], covers, colors);
            put(colors, &mut self.pixels[start..start + covers.len() * 4]);
        }
    }

    /// Paints what some lines enclose.
    pub(super) fn fill(&mut self, draw: impl FnOnce(&mut Contours), ink: &mut impl Ink) {
        self.cut(draw);
        self.paint(ink);
    }

    /// Paints what some lines enclose, out of focus. The amount is the standard
    /// deviation, in pixels.
    pub(super) fn fill_soft(&mut self, draw: impl FnOnce(&mut Contours), blur: f32, color: Tint) {
        if blur < 0.1 {
            return self.fill(draw, &mut { color });
        }

        self.contours.clear();
        draw(&mut self.contours);

        let room = blur * REACH;
        let [low, high] = self.contours.bounds();
        let seen = [low.map(|axis| axis - room), high.map(|axis| axis + room)];
        let area = self.area().between(seen);
        let grid = Grid::over(self.area().near(room, seen), (blur / FINE).max(1.0));
        let mut haze = mem::take(&mut self.haze);

        self.contours.change(|spot| grid.cell(spot));
        haze.start(grid);
        haze.cover(&self.contours, &mut self.stencil, |_, _| 1.0);
        haze.blur(blur, &mut self.spare);
        self.stencil.choose(area, 1.0);

        let columns = (area.left..area.left + area.width).map(|column| column as f32 + 0.5);

        self.paint(&mut Haze { left: area.left, strength: haze.reader(columns), color });
        self.haze = haze;
    }

    /// Keeps the shape that has been chosen, to cut the next ones with it.
    pub(super) fn keep_pattern(&mut self) {
        mem::swap(&mut self.stencil, &mut self.pattern);
    }

    /// Paints only what is in the pattern too.
    pub(super) fn fill_pattern(&mut self, draw: impl FnOnce(&mut Contours), ink: &mut impl Ink) {
        self.contours.clear();
        draw(&mut self.contours);
        self.stencil.cut(&self.contours, self.pattern.area());
        self.stencil.overlap(&self.pattern, |cover, other| cover * other);
        self.paint(ink);
    }

    /// Paints all that is in the pattern.
    pub(super) fn paint_pattern(&mut self, ink: &mut impl Ink) {
        let pattern = mem::take(&mut self.pattern);

        self.paint_through(&pattern, ink);
        self.pattern = pattern;
    }

    /// Paints a stamp, as far as it is in an area.
    pub(super) fn press(&mut self, stamp: &Stamp, place: &Turned, area: Area, ink: &mut impl Ink) {
        self.stencil.choose(area, 0.0);
        stamp.press(&mut self.stencil, place, 1.0);
        self.paint(ink);
    }

    /// Paints only what is in the pattern too.
    pub(super) fn press_pattern(&mut self, stamp: &Stamp, place: &Turned, ink: &mut impl Ink) {
        self.stencil.choose(self.pattern.area(), 0.0);
        stamp.press(&mut self.stencil, place, 1.0);
        self.stencil.overlap(&self.pattern, |cover, other| cover * other);
        self.paint(ink);
    }

    /// Takes the pattern out of the pixels that have been chosen.
    pub(super) fn take_pattern(&mut self, strength: f32) {
        self.stencil.overlap(&self.pattern, |cover, other| cover * (1.0 - other * strength));
    }

    /// The smallest box around the last lines.
    pub(super) fn bounds(&self) -> [Spot; 2] {
        self.contours.bounds()
    }

    /// The pixels of an area as they are now, to go back to them.
    pub(super) fn copy(&self, area: Area) -> Vec<u8> {
        self.rows_of(area).flat_map(|row| &self.pixels[row]).copied().collect()
    }

    /// Leaves only a part of what has been painted since an area was copied.
    pub(super) fn fade(&mut self, area: Area, before: &[u8], opacity: f32) {
        for (row, before) in self.rows_of(area).zip(before.chunks_exact(area.width.max(1) * 4)) {
            mix_pixels(before, &mut self.pixels[row], opacity);
        }
    }

    fn rows_of(&self, area: Area) -> impl Iterator<Item = Range<usize>> + use<> {
        let Area { left, top, width, height } = area;
        let side = self.side;

        (top..top + height).map(move |row| {
            let start = (row * side + left) * 4;

            start..start + width * 4
        })
    }
}
