//! Living [botijo] avatars for [ratatui].
//!
//! [`BotijoState`] is a bot that is alive, and [`Botijo`] is the widget that
//! draws it, in as many cells as you give it:
//!
//! ```no_run
//! use std::time::{Duration, Instant};
//!
//! use botijo_ratatui::{Botijo, BotijoState, Options, State, ask_terminal};
//! use ratatui::crossterm::event;
//!
//! // What this terminal can show. Ask before anything else reads the keyboard.
//! let widget = Botijo::new().profile(ask_terminal(Duration::from_millis(500)));
//! let mut ada = BotijoState::new(Options::new("ada").state(State::Thinking));
//!
//! ratatui::run(|terminal| {
//!     let mut last = Instant::now();
//!
//!     loop {
//!         terminal.draw(|frame| frame.render_stateful_widget(&widget, frame.area(), &mut ada))?;
//!
//!         // Thirty frames a second, or sooner if something happens.
//!         if event::poll(Duration::from_millis(33))? && event::read()?.is_key_press() {
//!             break std::io::Result::Ok(());
//!         }
//!
//!         ada.advance(last.elapsed());
//!         last = Instant::now();
//!     }
//! })?;
//! # std::io::Result::Ok(())
//! ```
//!
//! # Time
//!
//! Nothing moves by itself: there are no threads and no clock in here, and
//! drawing a bot does not make it any older. Your loop calls
//! [`advance`](BotijoState::advance) with the time that went by. Thirty times a
//! second looks smooth in a terminal, and sixty a bit more so. After a pause it
//! is fine to pass all of it, since a bot never does more than a second of it.
//!
//! The loop can rest. [`advance`](BotijoState::advance) tells whether there is
//! anything new to draw, and when [`is_awake`](BotijoState::is_awake) is false
//! for all of your bots, wait for the next event without a time limit. By
//! default a bot always breathes, so it never sleeps. With
//! [`Animate::Hover`] it only moves when something happens to it.
//!
//! # Space
//!
//! A bot goes in the middle of its area, as large as it can be and never
//! stretched. Cells are about twice as high as wide, so 16 × 8 is a square. From
//! 8 × 4 on, a bot has two eyes that say how it is doing, and so it does in 6 × 3
//! with [quadrants](Blocks::Quadrant) or finer.
//!
//! It never draws outside of its area. When it jumps, it uses the room that
//! there is above it, and without any it squeezes against the top. So give it a
//! couple of rows more than it needs if you want to see it jump.
//!
//! Around the bot and behind its edges, the background of each cell is the one
//! that was there before, whatever your app had drawn.
//!
//! # Pixels
//!
//! With the feature `pixels`, `Botijo::pixels` draws with real pixels instead of
//! characters in the terminals that can show pictures, which are Ghostty and
//! kitty. The rest still get characters.
//!
//! [botijo]: https://zamarrowski.github.io/botijo/
//! [ratatui]: https://ratatui.rs

mod ask;
#[cfg(feature = "pixels")]
mod pixels;
mod state;
mod widget;

pub use botijo::{
    self, Animate, Badge, BadgeCorner, Color, Eyes, Finish, Gesture, GestureSpec, Options, Rgb,
    Shape, Silhouette, State, StateSpec,
    terminal::{Blocks, Colors, Profile},
};

pub use crate::{ask::ask_terminal, state::BotijoState, widget::Botijo};
