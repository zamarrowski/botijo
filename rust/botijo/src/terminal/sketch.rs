use std::array;

use super::{
    blocks::Blocks,
    cells::Cell,
    colors::{CellColor, Colors, Duotone},
    dots::{Dot, dots_of},
    eyes::{Eyes, upright},
    fit::extent_of,
    grid::Grid,
    split::{MOST, Shade, Split},
};
use crate::{
    core::{
        color::Rgb,
        geometry::{Point, clamp},
    },
    drawing::{Drawing, Shapes},
    paint::Painter,
    render::{finishes::Finish, rig::Rig},
};

/// How many pixels are painted for each dot, and the fewest and the most that
/// the width of a bot takes. With fewer it has no details to average, and nobody
/// can tell if there are more.
const PIXELS: f64 = 1.5;
const FEWEST: f64 = 40.0;
const MOST_PIXELS: f64 = 96.0;
/// From this many dots on, eyes look good by themselves.
const CLEAR: f64 = 64.0;
/// How far from an eye its edge can still be seen, in pixels.
const EDGE: f64 = 0.8;
/// What is less visible than this is not there.
const FAINT: f32 = 0.03;
/// The same for the line of a body that is only a line, which may be thinner
/// than a dot.
const THIN: f32 = 0.3;
/// In an area with fewer dots across than these, a sign is only a smudge.
const LEGIBLE: f64 = 30.0;
/// And so is one that is only a line.
const LEGIBLE_LINE: f64 = 44.0;
/// A light instead of a sign: its radius, in units of the canvas.
const LIGHT: f64 = 10.0;
/// How far from its middle a dot can be to be part of a circle. With a bit more
/// than its radius, the small ones are round too.
const ROUND: f64 = 1.1;

/// What to show instead of some dots that few terminals can. A dot alone at the
/// edge of a body is not missed, and without it the edge is smoother. One of an
/// eye would be.
fn smooth(dots: u8, common: u8, marks: u8) -> u8 {
    if dots.is_power_of_two() && marks == 0 { 0 } else { common }
}

/// A dot that is not painted but placed, so that it is sharp.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Mark {
    Eye,
    /// A light in the place of the badge.
    Light,
    /// What is left empty around the light where there are no colours.
    Gap,
}

/// A bot made of dots, before they are turned into characters.
#[derive(Clone, Debug)]
pub(super) struct Sketch {
    pub(super) grid: Grid,
    dots: Vec<Dot>,
    /// There are none when the dots are so many that all of them are painted.
    marks: Vec<Option<Mark>>,
    ink: Shade,
    light: Shade,
    /// The colour of the body, between its light and its shade.
    base: Rgb,
    /// From this opacity on, a dot is more there than not.
    solid: f32,
    /// Whether its edge is softer than its dots, mixed with what is behind it.
    /// That takes a colour for each dot, or a line that would break otherwise.
    is_soft: bool,
}

/// What a cell takes its colours from.
pub(super) struct Paints {
    pub(super) colors: Colors,
    few: Duotone,
}

fn shade(Rgb(red, green, blue): Rgb) -> Shade {
    [red, green, blue].map(|channel| f32::from(channel) / 255.0)
}

fn rgb(shade: Shade) -> Rgb {
    shade.map(|channel| (channel * 255.0).round() as u8).into()
}

fn without_badge(drawing: &Drawing) -> Drawing {
    let rig = Rig { badge: None, ..drawing.rig.clone() };

    Drawing { rig, ..drawing.clone() }
}

impl Paints {
    fn closest(&self, color: Rgb) -> Option<CellColor> {
        match self.colors {
            Colors::Ansi16 => Some(self.few.closest(color)),
            colors => colors.closest(color),
        }
    }
}

impl Sketch {
    /// Paints a drawing and turns it into dots. Where there are few of them, the
    /// eyes and the badge are made of whole ones, or they would not be seen.
    pub(super) fn of(
        grid: Grid,
        painter: &mut Painter,
        drawing: &Drawing,
        shapes: &Shapes,
        ink: Rgb,
        colors: Colors,
    ) -> Self {
        let dots = grid.dots_across();
        let size = clamp(dots * PIXELS, FEWEST, MOST_PIXELS).max(dots).ceil();
        let is_line = shapes.finish == Finish::Line;
        let least = if is_line { LEGIBLE_LINE } else { LEGIBLE };
        let has_sign = grid.fineness() >= least && colors != Colors::None;
        let bare = (!has_sign && shapes.badge.is_some()).then(|| without_badge(drawing));
        let picture = painter.paint(bare.as_ref().unwrap_or(drawing), size as u32);
        let margin = f64::from(picture.margin());
        let unit = size / 100.0;
        let [across, down] = grid.scales(margin, unit);
        let pixels = picture.premultiplied().as_chunks().0;
        let [light, middle, shade_of_body] = shapes.finish.recipe().body;
        let opacity = light.min(middle).min(shade_of_body) as f32;
        let mut sketch = Self {
            grid,
            dots: Vec::new(),
            marks: Vec::new(),
            ink: shade(ink),
            light: shade(shapes.badge.as_ref().map_or(ink, |badge| badge.color)),
            base: shapes.colors.base,
            solid: if is_line { THIN } else { opacity / 2.0 },
            is_soft: is_line || grid.blocks == Blocks::Half,
        };

        if colors != Colors::None && dots >= CLEAR {
            sketch.dots = dots_of(pixels, across, down, |_, _| false);

            return sketch;
        }

        let eyes =
            Eyes::placed(&shapes.eyes, |point| point.map(|at| margin + at * unit)).grown(EDGE);

        sketch.dots = dots_of(pixels, across, down, |x, y| eyes.cover(x, y));
        sketch.marks = vec![None; sketch.dots.len()];
        sketch.place_eyes(drawing, shapes);

        if let Some(badge) = shapes.badge.as_ref().filter(|badge| !has_sign && badge.opacity > 0.5)
        {
            if colors == Colors::None {
                sketch.place_light(badge.center, 1, Mark::Gap);
            }

            sketch.place_light(badge.center, 0, Mark::Light);
        }

        sketch
    }

    /// Fits the eyes to the grid.
    fn place_eyes(&mut self, drawing: &Drawing, shapes: &Shapes) {
        let grid = self.grid;
        let eyes = shapes.eyes.each_ref().map(|eye| upright(eye, shapes.pose.tilt));
        let is_sign = drawing.moment.glyph.is_some();
        let sides = extent_of(shapes)[0].map(|across| grid.place([across, 0.0])[0]);
        let filled = Eyes::placed(&eyes, |point| grid.place(point)).stamp(is_sign, sides);

        for dot in filled.into_iter().filter_map(|place| grid.index_of(place)) {
            self.marks[dot] = Some(Mark::Eye);
        }
    }

    /// Fills a circle around a point of the canvas, or as close to it as it can
    /// be without leaving the grid. `around` is how many dots larger it is.
    fn place_light(&mut self, center: Point, around: i32, mark: Mark) {
        let grid = self.grid;
        let middle = grid.place(center);
        let radius = [0, 1].map(|axis| LIGHT * grid.fit.unit[axis] * grid.density[axis]);
        let count = grid.count().map(|count| i32::try_from(count).unwrap_or(i32::MAX));
        let size = radius.map(|radius| (radius * 2.0).round().max(1.0) as i32);
        let start = [0, 1].map(|axis| {
            let start = (middle[axis] - radius[axis]).round() as i32;

            start.min(count[axis] - size[axis]).max(0)
        });
        let [across, down] = size.map(|size| -around..size + around);

        for (x, y) in down.flat_map(|y| across.clone().map(move |x| (x, y))) {
            let away = [(x, size[0]), (y, size[1])].map(|(at, size)| {
                let half = f64::from(size) / 2.0;

                (f64::from(at) + 0.5 - half) / (half + f64::from(around))
            });

            if let Some(dot) = grid.index_of([start[0] + x, start[1] + y])
                && away[0].powi(2) + away[1].powi(2) <= ROUND
            {
                self.marks[dot] = Some(mark);
            }
        }
    }

    pub(super) fn paints(&self, colors: Colors) -> Paints {
        Paints { colors, few: Duotone::of(self.base) }
    }

    /// The dots of a cell that pass a test, as bits.
    fn bits(&self, column: u16, row: u16, test: impl Fn(usize) -> bool) -> u8 {
        let dots = self.grid.dots_of(column, row).enumerate();

        dots.filter(|(_, dot)| test(*dot)).fold(0, |bits, (at, _)| bits | 1 << at)
    }

    fn mark(&self, dot: usize) -> Option<Mark> {
        self.marks.get(dot).copied().flatten()
    }

    /// A cell without colours. The eyes are holes in the body, unless it can be
    /// seen through.
    fn plain_cell(&self, column: u16, row: u16) -> Cell {
        let bits = self.bits(column, row, |dot| {
            let is_body = self.dots[dot][3] >= self.solid;

            match self.mark(dot) {
                Some(Mark::Eye) => !is_body,
                Some(Mark::Light) => true,
                Some(Mark::Gap) => false,
                None => is_body,
            }
        });
        let blocks = self.grid.blocks;
        let eyes = self.bits(column, row, |dot| self.mark(dot) == Some(Mark::Eye));
        let dots = blocks.instead_of(bits).map_or(bits, |common| smooth(bits, common, eyes));

        Cell { symbol: blocks.symbol(dots), ..Cell::EMPTY }
    }

    /// The character that looks the most like the dots of a cell, over a
    /// background that may not be known.
    pub(super) fn cell(&self, column: u16, row: u16, paints: &Paints, ground: Option<Rgb>) -> Cell {
        if paints.colors == Colors::None {
            return self.plain_cell(column, row);
        }

        let blocks = self.grid.blocks;
        // With only 16 colours there is nothing in between two of them.
        let ground = ground.filter(|_| paints.colors != Colors::Ansi16).map(shade);
        let least = self.least_in(column, row, ground.is_some());
        let mut shades = [None; MOST];
        let mut count = 0;

        for (at, dot) in self.grid.dots_of(column, row).enumerate() {
            shades[at] = match self.mark(dot) {
                Some(Mark::Eye) => Some(self.ink),
                Some(Mark::Light) => Some(self.light),
                _ => self.shade_at(dot, ground, least),
            };
            count = at + 1;
        }

        // Only one thing can stand out in a cell.
        let marks = [Mark::Light, Mark::Eye]
            .map(|mark| self.bits(column, row, |dot| self.mark(dot) == Some(mark)))
            .into_iter()
            .find(|marks| *marks > 0)
            .unwrap_or_default();
        let Split { filled, front, back } = Split::of(&shades[..count], ground, marks);
        let [color, background] =
            [front, back].map(|shade| shade.and_then(|shade| paints.closest(rgb(shade))));

        // With few colours to choose from, both may end up being the same.
        if color == background {
            return Cell { background, ..Cell::EMPTY };
        }

        let Some(common) = blocks.instead_of(filled) else {
            return Cell { symbol: blocks.symbol(filled), color, background };
        };
        // An eye has to be right, even if that takes painting what is behind it.
        let ground = ground.filter(|_| marks > 0).and_then(|ground| paints.closest(rgb(ground)));

        if let Some(behind) = background.or(ground) {
            // The same cell, inside out.
            return Cell { symbol: blocks.symbol(!filled), color: Some(behind), background: color };
        }

        match smooth(filled, common, marks) {
            0 => Cell::EMPTY,
            dots => Cell { symbol: blocks.symbol(dots), color, background },
        }
    }

    /// How visible a dot of a cell has to be to be part of the bot. Where the
    /// background shows, half a dot is none. Otherwise the whole cell would take
    /// some of its colour, and the bot would have a halo.
    fn least_in(&self, column: u16, row: u16, is_known: bool) -> f32 {
        let is_gap = |dot: usize| self.dots[dot][3] < self.solid / 2.0;

        match is_known {
            true if self.is_soft => FAINT,
            true if !self.grid.dots_of(column, row).any(is_gap) => FAINT,
            _ => self.solid,
        }
    }

    /// What a dot shows over a background. Nothing, if it can hardly be seen.
    fn shade_at(&self, dot: usize, ground: Option<Shade>, least: f32) -> Option<Shade> {
        let [red, green, blue, alpha] = self.dots[dot];
        let over = [red, green, blue];

        (alpha >= least).then(|| match ground {
            Some(ground) => {
                array::from_fn(|channel| (over[channel] + ground[channel] * (1.0 - alpha)).min(1.0))
            }
            None => over.map(|channel| (channel / alpha).min(1.0)),
        })
    }
}
