use std::{
    io::{self, IsTerminal},
    time::Duration,
};

use botijo::terminal::{Colors, Profile};
use botijo_ratatui::{Botijo, ask_terminal};

use crate::{
    args::{Ground, Screen},
    complain,
    session::Clock,
};

/// How long to wait for a terminal that does not answer. Most take less than a
/// hundredth of this, and over a slow connection one trip.
const PATIENCE: Duration = Duration::from_millis(800);
/// Smooth enough for a terminal, and light enough to go through the network.
const FRAMES_A_SECOND: u32 = 30;
const NO_PIXELS: &str = "--pixels needs Ghostty or kitty, so here it is with characters";
const NO_PIXELS_IN_TMUX: &str = "--pixels needs Ghostty or kitty, and tmux has to let it \
    through: tmux set -g allow-passthrough on";

impl Screen {
    /// Measures the time between the frames.
    pub(crate) fn clock(&self) -> Clock {
        Clock::new(self.fps.unwrap_or(FRAMES_A_SECOND))
    }

    /// What the terminal can show, with what somebody has said about it on top.
    pub(crate) fn profile(&self) -> Profile {
        let is_terminal = io::stdout().is_terminal() || io::stderr().is_terminal();
        let mut profile = if is_terminal { ask_terminal(PATIENCE) } else { Profile::from_env() };

        // Files are read in all kinds of places.
        if !is_terminal {
            profile.colors = Colors::None;
        }

        profile.blocks = self.blocks.unwrap_or(profile.blocks);
        profile.colors = self.colors.unwrap_or(profile.colors);
        profile.background = match self.background {
            Ground::Asked => profile.background,
            Ground::Unknown => None,
            Ground::Known(color) => Some(color),
        };
        profile
    }

    /// Draws for a terminal like that. Whoever wants pixels where there cannot be
    /// any gets characters, and the reason.
    pub(crate) fn widget(&self, profile: &Profile) -> Botijo {
        if self.has_pixels && !profile.pictures {
            complain(if profile.tmux { NO_PIXELS_IN_TMUX } else { NO_PIXELS });
        }

        Botijo::new().profile(profile.clone()).pixels(self.has_pixels)
    }
}
