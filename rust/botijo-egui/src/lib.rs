//! Living [botijo](https://github.com/zamarrowski/botijo) avatars for
//! [egui](https://egui.rs): one shape, two eyes and a life of their own.
//!
//! ```
//! # egui::__run_test_ui(|ui| {
//! use botijo_egui::{Botijo, Gesture, ResponseExt as _, State};
//!
//! let ada = ui.add(Botijo::new("ada").state(State::Thinking).size(96.0).interactive(true));
//!
//! if ada.clicked() {
//!     ada.play(Gesture::Spin);
//! }
//! # });
//! ```
//!
//! Every name has a bot of its own. Ask for something else on the next frame,
//! another state or another shape, and its springs take it there.
//!
//! A bot asks for another frame only while it has something left to do, so an
//! app whose bots are all still rests.

mod place;
mod response;
mod stage;
mod widget;

pub use botijo::{
    self, Animate, Badge, BadgeCorner, Color, Eyes, Finish, Gesture, GestureSpec, Options, Rgb,
    Shape, Silhouette, State, StateSpec,
};

pub use crate::{response::ResponseExt, widget::Botijo};
