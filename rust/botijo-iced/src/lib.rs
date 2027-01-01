//! Living [botijo](https://github.com/zamarrowski/botijo) avatars for
//! [iced](https://iced.rs): one shape, two eyes and a life of their own.
//!
//! ```
//! use botijo_iced::{Gesture, State, botijo, play};
//! use iced::{Element, Task};
//!
//! #[derive(Clone)]
//! enum Message {
//!     Greet,
//! }
//!
//! fn view(_: &()) -> Element<'_, Message> {
//!     botijo("ada")
//!         .id("ada")
//!         .state(State::Thinking)
//!         .size(96)
//!         .interactive(true)
//!         .on_press(Message::Greet)
//!         .into()
//! }
//!
//! fn update(_: &mut (), message: Message) -> Task<Message> {
//!     match message {
//!         Message::Greet => play("ada", Gesture::Spin),
//!     }
//! }
//! # let _ = (view, update);
//! ```
//!
//! Every name has a bot of its own. Ask for something else in your next
//! `view`, another state or another shape, and its springs take it there.
//!
//! A bot asks for another frame only while it has something left to do, so an
//! app whose bots are all still rests.

mod actor;
mod density;
mod operation;
mod widget;

pub use botijo::{
    self, Animate, Badge, BadgeCorner, Color, Eyes, Finish, Gesture, GestureSpec, Options, Rgb,
    Shape, Silhouette, State, StateSpec,
};

pub use crate::{
    operation::play,
    widget::{Botijo, botijo},
};
