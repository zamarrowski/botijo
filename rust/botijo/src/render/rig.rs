use std::sync::Arc;

use super::{badge::Pin, finishes::Finish, tones::Tones};
use crate::core::{mold::Mold, traits::Traits};

/// A body and what a name adds to it.
#[derive(Clone, Debug)]
pub(crate) struct Figure {
    pub(crate) mold: Arc<Mold>,
    /// Gap between the eyes. `1` is the average bot.
    pub(crate) gap: f64,
}

impl Figure {
    /// Whether it is the very same one.
    pub(crate) fn is(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.mold, &other.mold) && self.gap == other.gap
    }
}

/// Everything about a bot that stays the same while it moves.
#[derive(Clone, Debug)]
pub(crate) struct Rig {
    pub(crate) figure: Figure,
    pub(crate) traits: Traits,
    pub(crate) tones: Tones,
    pub(crate) finish: Finish,
    pub(crate) badge: Option<Arc<Pin>>,
    pub(crate) shadow: bool,
    /// Drawn with fewer details, which nobody would see.
    pub(crate) small: bool,
}
