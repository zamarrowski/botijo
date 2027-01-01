use std::{
    cell::{Cell, RefCell},
    mem,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui::{App, Global, RenderImage, Window};

/// How long bots may take to paint in each frame. Whoever does not fit has
/// changed more by the next one.
const BUDGET: Duration = Duration::from_millis(4);

/// gpui puts pictures in textures of 1024 x 1024 pixels, one after the other,
/// and keeps each of them until nothing that is in it is left. A bot that holds
/// still would have a whole one for itself, so after this many pixels its
/// picture goes along with the newest.
const BEHIND: u64 = 4 * 1024 * 1024;

/// What all the bots of an app share.
#[derive(Clone, Default)]
pub(crate) struct Stage(Rc<Shared>);

#[derive(Default)]
struct Shared {
    /// Pictures that no frame shows any more. gpui keeps them until it is told.
    waste: RefCell<Vec<Arc<RenderImage>>>,
    /// Whether this frame has begun to paint bots, and how long it has taken.
    has_begun: Cell<bool>,
    spent: Cell<Duration>,
    /// How many pixels gpui has been given so far.
    given: Cell<u64>,
}

impl Global for Stage {}

impl Stage {
    pub(crate) fn of(cx: &mut App) -> Self {
        if !cx.has_global::<Self>() {
            cx.set_global(Self::default());
        }

        cx.global::<Self>().clone()
    }

    /// Whether this frame has time for another bot.
    pub(crate) fn has_time(&self, cx: &mut App) -> bool {
        if !self.0.has_begun.replace(true) {
            let stage = self.clone();

            self.0.spent.set(Duration::ZERO);
            cx.defer(move |_| stage.0.has_begun.set(false));
        }

        self.0.spent.get() < BUDGET
    }

    /// Does something that this frame pays for.
    pub(crate) fn charge<T>(&self, work: impl FnOnce() -> T) -> T {
        let start = Instant::now();
        let result = work();

        self.0.spent.set(self.0.spent.get() + start.elapsed());
        result
    }

    /// Counts the pixels of one more picture. Returns when it was, in pixels.
    pub(crate) fn give(&self, pixels: usize) -> u64 {
        self.0.given.update(|given| given + pixels as u64);
        self.0.given.get()
    }

    /// Whether many pictures have come after one that was given then.
    pub(crate) fn is_behind(&self, given: u64) -> bool {
        self.0.given.get() - given > BEHIND
    }

    pub(crate) fn throw_away(&self, image: Arc<RenderImage>) {
        self.0.waste.borrow_mut().push(image);
    }

    #[cfg(test)]
    pub(crate) fn waste(&self) -> usize {
        self.0.waste.borrow().len()
    }

    /// Frees the memory of what has been thrown away. Inside of a window, it
    /// needs it.
    pub(crate) fn sweep(&self, mut window: Option<&mut Window>, cx: &mut App) {
        for image in mem::take(&mut *self.0.waste.borrow_mut()) {
            cx.drop_image(image, window.as_deref_mut());
        }
    }

    /// Does it once the frame that is on its way has taken over, which is when
    /// the one before throws away what it had.
    pub(crate) fn sweep_later(&self, window: &Window) {
        let stage = self.clone();

        window.on_next_frame(move |window, cx| stage.sweep(Some(window), cx));
    }
}
