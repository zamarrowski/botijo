//! Animated avatars with one shape and two eyes. Any name turns into a bot of
//! its own, the same one that [botijo](https://github.com/zamarrowski/botijo)
//! draws on the web.
//!
//! This crate turns [`Options`] into a [`Drawing`] or into a living [`Bot`], and
//! a drawing into SVG, into pixels, into characters for a terminal or into plain
//! [`Shapes`]. It never opens a window nor reads a key. There are other crates
//! that put bots in an app made with ratatui, gpui, egui or iced.

mod core;
mod drawing;
mod engine;
mod film;
mod look;
mod meter;
mod motion;
mod names;
mod options;
#[cfg(feature = "paint")]
mod paint;
#[cfg(all(test, feature = "serde"))]
mod parity;
#[cfg(feature = "serde")]
mod reading;
mod render;
pub mod server;
mod svg;
#[cfg(feature = "terminal")]
pub mod terminal;

#[cfg(feature = "paint")]
pub use crate::paint::{Painter, Picture, Portrait};
pub use crate::{
    core::{
        color::Rgb,
        colors::Color,
        define_shape::{ShapeDefinition, define_shape},
        geometry::Point,
        mold::Mold,
        sculpt::Part,
        shapes::Shape,
        traits::{Eyes, Traits, traits_of},
    },
    drawing::{BadgeShapes, Drawing, Outline, Shapes, quads},
    engine::Bot,
    film::record,
    meter::Meter,
    motion::{
        gestures::{Gesture, GestureSpec},
        pose::{Channel, Pose},
        states::{Beat, State, StateEyes, StateSpec},
    },
    names::UnknownName,
    options::{Animate, Options, Silhouette},
    render::{
        badge::{Badge, BadgeCorner},
        eyes::Ellipse,
        finishes::Finish,
        glyphs::Glyph,
        shadow::Shadow,
        tones::Tones,
    },
    svg::document::{data_uri, render},
};

/// Its examples have to work too.
#[cfg(all(doctest, feature = "terminal"))]
#[doc = include_str!("../README.md")]
struct Readme;
