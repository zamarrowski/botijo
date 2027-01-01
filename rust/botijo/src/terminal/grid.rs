use super::{blocks::Blocks, dots::Scale, fit::Fit};
use crate::core::geometry::Point;

/// The dots of an area of the terminal, and where the canvas of a bot goes on
/// them.
#[derive(Clone, Copy, Debug)]
pub(super) struct Grid {
    pub(super) blocks: Blocks,
    pub(super) fit: Fit,
    /// Dots in the width of a cell, across and down.
    pub(super) density: Point,
    /// Columns and rows of cells.
    pub(super) size: [u16; 2],
}

impl Grid {
    /// How many dots there are, across and down.
    pub(super) fn count(&self) -> [usize; 2] {
        let dots = self.blocks.dots();

        [0, 1].map(|axis| usize::from(self.size[axis]) * dots[axis])
    }

    /// How many dots the canvas takes, along the axis that has the most.
    pub(super) fn dots_across(&self) -> f64 {
        self.fit.side() * self.density[0].max(self.density[1])
    }

    /// How many dots the shortest side of the area has, where those that are not
    /// square count as if they were. It is the same for any bot.
    pub(super) fn fineness(&self) -> f64 {
        let count = self.count();
        let [width, height] = [0, 1].map(|axis| count[axis] as f64 / self.density[axis]);

        width.min(height) * (self.density[0] * self.density[1]).sqrt()
    }

    /// Where a point of the canvas goes, in dots.
    pub(super) fn place(&self, point: Point) -> Point {
        [0, 1].map(|axis| {
            (self.fit.corner[axis] + point[axis] * self.fit.unit[axis]) * self.density[axis]
        })
    }

    /// Where the dots fall on a picture, given the pixels that there are before
    /// the canvas and in each unit of it.
    pub(super) fn scales(&self, margin: f64, unit: f64) -> [Scale; 2] {
        self.fit.scales(self.density, self.count(), margin, unit)
    }

    /// The dots of a cell, from left to right and then down.
    pub(super) fn dots_of(
        &self,
        column: u16,
        row: u16,
    ) -> impl Iterator<Item = usize> + Clone + use<> {
        let [across, down] = self.blocks.dots();
        let width = self.count()[0];
        let corner = usize::from(row) * down * width + usize::from(column) * across;

        (0..down).flat_map(move |y| (0..across).map(move |x| corner + y * width + x))
    }

    /// Which one of all the dots is at a place, if it is on the grid.
    pub(super) fn index_of(&self, [column, row]: [i32; 2]) -> Option<usize> {
        let [columns, rows] = self.count();
        let (column, row) = (usize::try_from(column).ok()?, usize::try_from(row).ok()?);

        (column < columns && row < rows).then_some(row * columns + column)
    }
}
