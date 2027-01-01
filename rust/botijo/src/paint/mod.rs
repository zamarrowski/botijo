//! Drawings as pixels.

mod area;
mod badge;
mod canvas;
mod cloth;
mod contours;
mod crochet;
mod fabric;
mod felt;
mod fuzz;
mod grid;
mod light;
#[cfg(all(test, feature = "png"))]
mod likeness;
mod painter;
mod picture;
mod plush;
mod portrait;
mod scene;
mod skin;
mod stamp;
mod stencil;
#[cfg(test)]
mod tests;
mod thread;
mod tint;
mod trim;
mod view;

pub use painter::Painter;
pub use picture::Picture;
pub use portrait::Portrait;
