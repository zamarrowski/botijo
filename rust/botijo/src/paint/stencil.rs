use std::fmt;

use super::{area::Area, contours::Contours, view::Spot};

/// Less than this of a pixel cannot be seen.
pub(super) const FAINT: f32 = 1.0 / 1024.0;

/// How much of each pixel of an area some shapes cover, from 0 to 1. It is
/// exact, so edges are as smooth as they can be.
#[derive(Clone, Default)]
pub(super) struct Stencil {
    area: Area,
    /// How many of its cells there are along a pixel: more than one, if it is
    /// drawn larger than it will be seen.
    pub(super) pixel: f32,
    /// Two more than pixels in each row, for what an edge leaves on its right.
    pub(super) cells: Vec<f32>,
}

/// How many more.
pub(super) const SPARE: usize = 2;

/// The smallest of two numbers, in less time than it takes to check that they
/// are numbers.
pub(super) fn least(one: f32, other: f32) -> f32 {
    if one < other { one } else { other }
}

pub(super) fn most(one: f32, other: f32) -> f32 {
    if one > other { one } else { other }
}

/// A float as large as this has no room for decimals, and its last bits are
/// those of a whole number.
const WHOLE: f32 = 12_582_912.0;
const LAST_BITS: u32 = 0x003F_FFFF;

/// The cell where a place is, and how far into it. Converting it with all the
/// checks that it takes would be much slower. Below zero it gives one that is so
/// far away that it cannot be there.
pub(super) fn cell_of(place: f32) -> (usize, f32) {
    let whole = place - 0.5 + WHOLE;

    ((whole.to_bits() & LAST_BITS) as usize, place - (whole - WHOLE))
}

/// A place on a stencil, from the middle of its first cell. Half of the bits of
/// each number are for what is between two cells, so it takes no time to tell
/// which ones they are.
pub(super) type Exact = [i32; 2];
const BITS: u32 = 16;
pub(super) const ONE: i32 = 1 << BITS;

pub(super) fn exact(spot: Spot) -> Exact {
    spot.map(|axis| (axis * ONE as f32) as i32)
}

impl fmt::Debug for Stencil {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Stencil").field("area", &self.area).finish_non_exhaustive()
    }
}

/// Turns what changes from each cell to the next into how much is covered. Most
/// of a row has no edges, and that part goes much faster.
fn add_up(row: &mut [f32]) {
    let mut sum: f32 = 0.0;
    let (most, rest) = row.as_chunks_mut::<8>();

    for cells in most {
        if cells.iter().fold(0, |any, cell| any | cell.to_bits()) == 0 {
            *cells = [sum.abs().min(1.0); 8];
        } else {
            sum = add_some(cells, sum);
        }
    }

    add_some(rest, sum);
}

fn add_some(cells: &mut [f32], from: f32) -> f32 {
    cells.iter_mut().fold(from, |sum, cell| {
        let sum = sum + *cell;

        *cell = sum.abs().min(1.0);
        sum
    })
}

impl Stencil {
    /// Cuts shapes out, as far as they are in an area. Where two of them
    /// overlap, or one goes over itself, it is as if they were one.
    pub(super) fn cut(&mut self, contours: &Contours, within: Area) {
        self.area = within.between(contours.bounds());
        self.cells.clear();
        self.cells.resize((self.area.width + SPARE) * self.area.height, 0.0);

        if self.area.is_empty() {
            return;
        }

        for [from, to] in contours.edges() {
            self.edge(from, to);
        }

        for row in self.cells.chunks_exact_mut(self.area.width + SPARE) {
            add_up(row);
        }
    }

    /// Covers a whole area, as much as you say.
    pub(super) fn choose(&mut self, area: Area, cover: f32) {
        self.area = area;
        self.pixel = 1.0;
        self.cells.clear();
        self.cells.resize((area.width + SPARE) * area.height, cover);
    }

    /// Adds another one to what this one covers.
    pub(super) fn add(&mut self, other: &Self, strength: f32) {
        self.overlap(other, |cover, other| cover + (1.0 - cover) * other * strength);
    }

    pub(super) fn area(&self) -> Area {
        self.area
    }

    /// Each row of pixels, from the top.
    pub(super) fn rows(&self) -> impl Iterator<Item = &[f32]> + '_ {
        let width = self.area.width;

        self.cells.chunks_exact(width + SPARE).map(move |row| &row[..width])
    }

    /// Changes the pixels where another one is, for how much it covers of them.
    pub(super) fn overlap(&mut self, other: &Self, change: impl Fn(f32, f32) -> f32) {
        let shared = self.area.between(other.area.corners());
        let stride = self.area.width + SPARE;
        let skip = (shared.top - self.area.top) * stride + shared.left - self.area.left;

        if shared.is_empty() {
            return;
        }

        for (cells, row) in self.cells[skip..].chunks_mut(stride).zip(shared.top..) {
            let others = other.row(row, shared.left);

            for (cell, other) in cells.iter_mut().take(shared.width).zip(others) {
                *cell = change(*cell, *other);
            }
        }
    }

    /// Some pixels of a row, from one of its columns on.
    pub(super) fn part(&self, row: usize, column: usize, count: usize) -> &[f32] {
        &self.row(row, column)[..count]
    }

    /// Some pixels of a row that is in its area.
    pub(super) fn cells_of(&mut self, row: usize, column: usize, count: usize) -> &mut [f32] {
        let start = (row - self.area.top) * (self.area.width + SPARE) + column - self.area.left;

        &mut self.cells[start..start + count]
    }

    /// How much it covers between the middles of four cells.
    pub(super) fn cover_at(&self, [x, y]: Exact) -> f32 {
        let stride = self.area.width + SPARE;
        let [cell, row] = [x, y].map(|axis| (axis >> BITS) as u32 as usize);
        let cells = self.cells.get(row.wrapping_mul(stride).wrapping_add(cell)..);
        let Some(cells) = cells.and_then(|cells| cells.get(..stride + 2)) else { return 0.0 };
        let [right, down] = [x, y].map(|axis| (axis & (ONE - 1)) as f32 * (1.0 / ONE as f32));
        let above = cells[0] + (cells[1] - cells[0]) * right;
        let below = cells[stride] + (cells[stride + 1] - cells[stride]) * right;

        above + (below - above) * down
    }

    /// Adds another one without any limit, to know how many there are.
    pub(super) fn pile(&mut self, other: &Self) {
        self.overlap(other, |cover, other| cover + other);
    }

    /// A row from one of its columns on. It is empty if it is out of the area.
    fn row(&self, row: usize, left: usize) -> &[f32] {
        let Area { top, width, height, .. } = self.area;

        if row < top || row >= top + height {
            return &[];
        }

        let start = (row - top) * (width + SPARE);

        &self.cells[start + left - self.area.left..start + width]
    }

    /// An edge covers all that is on its right, or uncovers it if it goes up.
    /// Each cell only says what changes from the one before.
    fn edge(&mut self, from: Spot, to: Spot) {
        let corner = [self.area.left as f32, self.area.top as f32];
        let [from, to] = [from, to].map(|[x, y]| [x - corner[0], y - corner[1]]);
        let (way, [x, top], [to_x, bottom]) =
            if from[1] < to[1] { (1.0, from, to) } else { (-1.0, to, from) };
        let (start, end) = (most(top, 0.0), least(bottom, self.area.height as f32));

        if start >= end {
            return;
        }

        let slope = (to_x - x) / (bottom - top);
        let limit = self.area.width as f32;
        let side = |y: f32| least(most(x + (y - top) * slope, 0.0), limit);
        let stride = self.area.width + SPARE;
        let (first, _) = cell_of(start);
        let (mut y, mut left, mut below) = (start, side(start), first as f32);

        for cells in self.cells[first * stride..].chunks_mut(stride) {
            below += 1.0;

            let next = least(below, end);
            let right = side(next);
            let (cell, enter) = cell_of(least(left, right));

            cross(&mut cells[cell..], way * (next - y), enter, enter + (right - left).abs());

            if next >= end {
                break;
            }

            (y, left) = (next, right);
        }
    }
}

/// The part of an edge that is in a row: how far down it goes there, and how
/// far from the first cell it enters and leaves.
fn cross(cells: &mut [f32], drop: f32, enter: f32, leave: f32) {
    if leave <= 1.0 {
        let right = drop * (enter + leave) * 0.5;

        if let [cell, next, ..] = cells {
            *cell += drop - right;
            *next += right;
        }

        return;
    }

    let share = drop / (leave - enter);
    let (last, over) = cell_of(leave);
    let Some([first, between @ .., end, next]) = cells.get_mut(..last + 2) else { return };
    let mut covered = share * (1.0 - enter) * (1.0 - enter) * 0.5;
    let mut more = share * (1.5 - enter);
    let rest = share * over * over * 0.5;

    *first += covered;

    for cell in between {
        *cell += more - covered;
        covered = more;
        more += share;
    }

    *end += drop - rest - covered;
    *next += rest;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rectangle([left, top]: Spot, [right, bottom]: Spot) -> [Spot; 4] {
        [[left, top], [right, top], [right, bottom], [left, bottom]]
    }

    /// How much some shapes cover of each pixel of a 4 × 3 picture.
    fn covers(shapes: &[[Spot; 4]]) -> Vec<f32> {
        let mut contours = Contours::default();
        let mut stencil = Stencil::default();
        let mut all = Stencil::default();

        for shape in shapes {
            contours.sharp(*shape);
        }

        all.choose(Area::new(4, 3), 0.0);
        stencil.cut(&contours, all.area());
        all.add(&stencil, 1.0);
        all.rows().flatten().copied().collect()
    }

    #[test]
    fn should_cover_as_much_of_each_pixel_as_a_shape_does() {
        #[rustfmt::skip]
        assert_eq!(covers(&[rectangle([0.5, 1.0], [2.25, 1.5])]), [
            0.0, 0.0, 0.0, 0.0,
            0.25, 0.5, 0.125, 0.0,
            0.0, 0.0, 0.0, 0.0,
        ]);
        #[rustfmt::skip]
        assert_eq!(covers(&[[[0.0, 0.0], [2.0, 2.0], [0.0, 2.0], [0.0, 1.0]]]), [
            0.5, 0.0, 0.0, 0.0,
            1.0, 0.5, 0.0, 0.0,
            0.0, 0.0, 0.0, 0.0,
        ]);
    }

    #[test]
    fn should_take_shapes_that_overlap_as_one() {
        let mut other_way = rectangle([1.0, 0.0], [3.0, 2.0]);

        other_way.reverse();

        #[rustfmt::skip]
        assert_eq!(covers(&[rectangle([0.0, 0.0], [2.0, 2.0]), other_way]), [
            1.0, 1.0, 1.0, 0.0,
            1.0, 1.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 0.0,
        ]);
    }

    #[test]
    fn should_cut_what_goes_out_of_a_picture() {
        assert_eq!(covers(&[rectangle([-9.0, -9.0], [9.0, 9.0])]), [1.0; 12]);
        assert_eq!(covers(&[rectangle([5.0, 5.0], [9.0, 9.0])]), [0.0; 12]);
        assert_eq!(covers(&[rectangle([-9.0, -9.0], [-5.0, 9.0])]), [0.0; 12]);
    }
}
