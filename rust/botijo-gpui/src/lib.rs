//! Living [botijo](https://github.com/zamarrowski/botijo) avatars for
//! [gpui](https://gpui.rs): one shape and two eyes that tell what an agent is up
//! to.
//!
//! [`botijo`](botijo()) is one more element, for a bot that only changes its
//! options. [`BotijoView`] is a bot that your app keeps, to tell it things when
//! they happen.
//!
//! ```
//! use botijo_gpui::{Options, State, botijo};
//! use gpui::{IntoElement, div, prelude::*};
//!
//! fn message(text: &'static str) -> impl IntoElement {
//!     let ada = Options::new("ada").state(State::Thinking).size(32.0);
//!
//!     div().flex().gap_2().child(botijo("ada", ada)).child(text)
//! }
//! ```

// Who asks for gpui 0.2 gets it, also if they forget to take the default away.
#[cfg(feature = "gpui-0-2")]
extern crate gpui_0_2 as gpui;

// Then nobody uses gpui 0.3, and Cargo would complain about it.
#[cfg(all(feature = "gpui-0-2", feature = "gpui-0-3"))]
extern crate gpui as _;

#[cfg(not(any(feature = "gpui-0-2", feature = "gpui-0-3")))]
compile_error!("choose a version of gpui, with the feature `gpui-0-3` or `gpui-0-2`");

mod color;
mod element;
mod paint;
mod place;
mod print;
mod stage;
mod view;

pub use botijo::{
    Animate, Badge, BadgeCorner, Bot, Channel, Color, Eyes, Finish, Gesture, GestureSpec, Options,
    Rgb, Shape, ShapeDefinition, State, StateSpec, Traits, define_shape, traits_of,
};

pub use crate::{
    color::rgb_of,
    element::{Botijo, botijo},
    view::BotijoView,
};

/// The code of the README, so that it always works.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
