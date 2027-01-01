use std::fmt;

use super::{
    area::Area,
    contours::Contours,
    stencil::{FAINT, Stencil},
    tint::mix,
    view::Spot,
};

/// Square cells over part of a picture, as large as its pixels or larger. What
/// changes little by little is worked out once for each of them.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Grid {
    /// The place of the picture where it starts, in pixels.
    corner: Spot,
    /// Side of a cell, in pixels.
    pub(super) step: f32,
    pub(super) width: usize,
    pub(super) height: usize,
}

impl Grid {
    /// Covers all that is between two corners, and a bit more. Cells of the same
    /// size are always in the same places, or the parts of a picture that are
    /// painted one by one would not match.
    pub(super) fn over([low, high]: [Spot; 2], step: f32) -> Self {
        let corner = low.map(|axis| ((axis / step).floor() - 1.0) * step);
        let [width, height] = [0, 1].map(|axis| ((high[axis] - corner[axis]) / step) as usize + 3);

        Self { corner, step, width, height }
    }

    /// Where a place of the picture is on these cells.
    pub(super) fn cell(&self, spot: Spot) -> Spot {
        [0, 1].map(|axis| (spot[axis] - self.corner[axis]) / self.step)
    }

    /// Middle of each of its columns, in pixels.
    pub(super) fn columns(&self) -> impl Iterator<Item = f32> + use<> {
        let Self { corner, step, width, .. } = *self;

        (0..width).map(move |column| corner[0] + (column as f32 + 0.5) * step)
    }

    pub(super) fn rows(&self) -> impl Iterator<Item = f32> + use<> {
        let Self { corner, step, height, .. } = *self;

        (0..height).map(move |row| corner[1] + (row as f32 + 0.5) * step)
    }

    /// The cell whose middle is right before a place, and how far it is from
    /// there to the next one.
    fn find(&self, axis: usize, place: f32, count: usize) -> (usize, f32) {
        let at = ((place - self.corner[axis]) / self.step - 0.5).clamp(0.0, (count - 2) as f32);
        let cell = at as usize;

        (cell, at - cell as f32)
    }
}

/// What is out of focus spreads this many times as far as it is blurred.
pub(super) const REACH: f32 = 3.0;

/// A few numbers for each cell of a grid.
#[derive(Clone, Default)]
pub(super) struct Field<const N: usize> {
    pub(super) grid: Grid,
    pub(super) cells: Vec<[f32; N]>,
}

impl<const N: usize> fmt::Debug for Field<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Field").field("grid", &self.grid).finish_non_exhaustive()
    }
}

impl<const N: usize> Field<N> {
    /// Starts again with zeros.
    pub(super) fn start(&mut self, grid: Grid) {
        self.grid = grid;
        self.cells.clear();
        self.cells.resize(grid.width * grid.height, [0.0; N]);
    }

    /// Reads it in between its cells, at some places of each row.
    pub(super) fn reader(&self, places: impl Iterator<Item = f32>) -> Reader<'_, N> {
        let places: Vec<_> =
            places.map(|place| self.grid.find(0, place, self.grid.width)).collect();

        Reader {
            field: self,
            row: vec![[0.0; N]; self.grid.width],
            found: vec![[0.0; N]; places.len()],
            places,
        }
    }
}

/// Goes down a field and mixes what its cells have.
pub(super) struct Reader<'a, const N: usize> {
    field: &'a Field<N>,
    places: Vec<(usize, f32)>,
    /// What there is along a row, mixed from those above and below it.
    row: Vec<[f32; N]>,
    found: Vec<[f32; N]>,
}

impl<const N: usize> Reader<'_, N> {
    /// Goes to a row.
    pub(super) fn go(&mut self, y: f32) {
        let Grid { width, height, .. } = self.field.grid;
        let (first, amount) = self.field.grid.find(1, y, height);
        let cells = self.field.cells[first * width..].as_flattened();
        let (above, below) = cells[..width * N * 2].split_at(width * N);

        for ((cell, above), below) in self.row.as_flattened_mut().iter_mut().zip(above).zip(below) {
            *cell = above + (below - above) * amount;
        }
    }

    /// What there is in one of the places of the row.
    pub(super) fn at(&self, place: usize) -> [f32; N] {
        let (cell, amount) = self.places[place];

        mix(self.row[cell], self.row[cell + 1], amount)
    }

    /// What there is in some of them.
    pub(super) fn read(&mut self, from: usize, count: usize) -> &[[f32; N]] {
        let places = &self.places[from..from + count];

        for (found, (cell, amount)) in self.found.iter_mut().zip(places) {
            if let Some([before, after]) = self.row.get(*cell..cell + 2) {
                *found = mix(*before, *after, *amount);
            }
        }

        &self.found[..count]
    }
}

impl Field<1> {
    /// How much of each cell some lines cover, times what each place is worth.
    pub(super) fn cover(
        &mut self,
        contours: &Contours,
        stencil: &mut Stencil,
        worth: impl Fn(f32, f32) -> f32,
    ) {
        let Grid { corner, step, width, height } = self.grid;

        stencil.cut(contours, Area::new(width, height));

        let Area { left, top, width: covered, .. } = stencil.area();

        for (row, covers) in (top..).zip(stencil.rows()) {
            let y = corner[1] + (row as f32 + 0.5) * step;
            let columns = (left..).map(|column| corner[0] + (column as f32 + 0.5) * step);
            let start = row * width + left;
            let cells = self.cells[start..start + covered].iter_mut().zip(covers);

            for ((cell, cover), x) in cells.zip(columns).filter(|((_, cover), _)| **cover > FAINT) {
                *cell = [cover * worth(x, y)];
            }
        }
    }

    /// Blurs it, as the light of something out of focus. The amount is the
    /// standard deviation, in pixels.
    pub(super) fn blur(&mut self, amount: f32, spare: &mut Vec<f32>) {
        let Grid { step, width, .. } = self.grid;
        // Cells that are larger than pixels have blurred it a bit already.
        let left = amount * amount - (step * step - 1.0) / 4.0;
        let weights = weights_of(left.max(0.0).sqrt() / step);
        let cells = self.cells.as_flattened_mut();

        spare.clear();
        spare.resize(cells.len(), 0.0);

        for (from, to) in cells.chunks_exact(width).zip(spare.chunks_exact_mut(width)) {
            blur_row(from, to, &weights);
        }

        cells.fill(0.0);
        blur_columns(spare, cells, width, &weights);
    }
}

/// How much what is at each distance counts.
fn weights_of(amount: f32) -> Vec<f32> {
    let reach = (amount * REACH).ceil() as u16;
    let bell = |away: u16| (-0.5 * (f32::from(away) / amount).powi(2)).exp();
    let others: Vec<f32> = (1..=reach).map(bell).collect();
    let sum = 1.0 + others.iter().sum::<f32>() * 2.0;

    std::iter::once(1.0).chain(others).map(|weight| weight / sum).collect()
}

fn add(to: &mut [f32], from: &[f32], weight: f32) {
    for (to, from) in to.iter_mut().zip(from) {
        *to += from * weight;
    }
}

fn blur_row(from: &[f32], to: &mut [f32], weights: &[f32]) {
    add(to, from, weights[0]);

    for (away, weight) in
        weights.iter().enumerate().skip(1).take_while(|(away, _)| *away < from.len())
    {
        add(&mut to[away..], from, *weight);
        add(to, &from[away..], *weight);
    }
}

fn blur_columns(from: &[f32], to: &mut [f32], width: usize, weights: &[f32]) {
    for (row, to) in to.chunks_exact_mut(width).enumerate() {
        let rows = weights.iter().enumerate().flat_map(|(away, weight)| {
            let above = (away > 0).then(|| row.checked_sub(away)).flatten();

            [Some(row + away), above].map(|row| (row, *weight))
        });

        for (row, weight) in rows {
            if let Some(from) = row.and_then(|row| from.get(row * width..(row + 1) * width)) {
                add(to, from, weight);
            }
        }
    }
}
