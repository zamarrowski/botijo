//! Bots made of characters, for anything that runs in a terminal.
//!
//! [`CellPainter`] turns a [`Drawing`](crate::Drawing) into [`Cells`]: which
//! character goes in each place, its colour and the colour behind it. Print them
//! as they are or hand them to the library that draws your screen. [`Profile`]
//! finds out what the terminal can show. For the few that show pictures among
//! their text there are [`Pixels`] too.

mod blocks;
mod cells;
mod colors;
mod dots;
mod edge;
mod eyes;
mod fit;
mod grid;
mod painter;
mod pixels;
mod profile;
mod sketch;
mod split;

pub use blocks::Blocks;
pub use cells::{Cell, Cells};
pub use colors::{CellColor, Colors};
pub use painter::CellPainter;
pub use pixels::Pixels;
pub use profile::Profile;
