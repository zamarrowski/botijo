//! How many pixels of the screen there are in each logical one.
//!
//! iced does not tell its widgets, so a bot asks the renderer with a primitive
//! that draws nothing. The answer comes once a frame gets to the screen, in
//! time for the next one.

use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering::Relaxed},
};

#[cfg(feature = "wgpu")]
pub(crate) use gpu::{Ask, ask};
#[cfg(not(feature = "wgpu"))]
pub(crate) use silent::{Ask, ask};

/// How many frames a bot waits for an answer. Some do not get to the screen, but
/// an app has to rest even if none ever does.
const PATIENCE: u32 = 60;

/// The last density that anyone heard of, a good guess for a newcomer.
static LAST: AtomicU32 = AtomicU32::new(0);

/// The density around a bot.
#[derive(Clone, Debug, Default)]
pub(crate) struct Density(Arc<Answer>);

#[derive(Debug, Default)]
struct Answer {
    /// The bits of the number that the bot is painted with. Zero means that it
    /// has not been painted yet.
    density: AtomicU32,
    /// How many frames more it may take to paint it with the right one.
    patience: AtomicU32,
}

impl Density {
    /// What to paint with until someone says otherwise. It is this guess if
    /// nobody has heard of any.
    pub(crate) fn assume(&self, guess: f32) -> f32 {
        let known = [&self.0.density, &LAST].map(|density| f32::from_bits(density.load(Relaxed)));
        let density = known.into_iter().find(|density| *density > 0.0).unwrap_or(guess);

        self.0.density.store(density.to_bits(), Relaxed);
        density
    }

    pub(crate) fn set(&self, density: f32) {
        let density = density.to_bits();
        let is_news = self.0.density.swap(density, Relaxed) != density;

        LAST.store(density, Relaxed);
        // If so, what is on the screen was painted for other pixels.
        self.0.patience.store(is_news.into(), Relaxed);
    }

    /// It may have changed, so someone has to say it again.
    pub(crate) fn doubt(&self) {
        self.0.patience.store(PATIENCE, Relaxed);
    }

    /// Nobody is going to say anything else.
    pub(crate) fn settle(&self) {
        self.0.patience.store(0, Relaxed);
    }

    /// Whether it takes another frame to paint with the right one.
    pub(crate) fn is_pending(&self) -> bool {
        self.0.patience.load(Relaxed) > 0
    }

    /// One frame less to wait.
    pub(crate) fn wait(&self) {
        self.0.patience.store(self.0.patience.load(Relaxed).saturating_sub(1), Relaxed);
    }
}

#[cfg(feature = "wgpu")]
mod gpu {
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
    };

    use iced_core::Rectangle;
    pub(crate) use iced_wgpu::primitive::Renderer as Ask;
    use iced_wgpu::{
        graphics::Viewport,
        primitive::{Pipeline, Primitive},
        wgpu::{Device, Queue, RenderPass, TextureFormat},
    };

    use super::Density;

    /// Whether the renderer throws questions away, as the one that draws without
    /// a graphics card does. It logs a warning for each, so one is enough.
    static IS_DEAF: AtomicBool = AtomicBool::new(false);

    #[derive(Debug)]
    struct Question {
        width: f32,
        density: Density,
    }

    struct Nothing;

    impl Pipeline for Nothing {
        fn new(_: &Device, _: &Queue, _: TextureFormat) -> Self {
            Self
        }
    }

    impl Primitive for Question {
        type Pipeline = Nothing;

        fn prepare(
            &self,
            _: &mut Nothing,
            _: &Device,
            _: &Queue,
            bounds: &Rectangle,
            viewport: &Viewport,
        ) {
            // Whatever is around the bot can zoom it too.
            self.density.set(bounds.width / self.width * viewport.scale_factor());
        }

        fn draw(&self, _: &Nothing, _: &mut RenderPass<'_>) -> bool {
            true
        }
    }

    /// Asks how many pixels there are in each logical one of these bounds.
    pub(crate) fn ask(renderer: &mut impl Ask, bounds: Rectangle, density: &Density) {
        if !IS_DEAF.load(Relaxed) {
            let question = Question { width: bounds.width, density: density.clone() };

            renderer.draw_primitive(bounds, question);
            // One that can answer still has the question.
            IS_DEAF.store(Arc::strong_count(&density.0) == 1, Relaxed);
        }

        if IS_DEAF.load(Relaxed) {
            density.settle();
        }
    }
}

#[cfg(not(feature = "wgpu"))]
mod silent {
    use iced_core::Rectangle;
    pub(crate) use iced_core::Renderer as Ask;

    use super::Density;

    /// Nobody can answer without a graphics card.
    pub(crate) fn ask(_: &mut impl Ask, _: Rectangle, density: &Density) {
        density.settle();
    }
}
