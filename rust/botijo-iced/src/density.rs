//! How many pixels of the screen there are in each logical one.
//!
//! iced does not tell its widgets, so a bot asks the renderer with a primitive
//! that draws nothing. The answer comes once the frame is drawn, in time for
//! the next one.

use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering::Relaxed},
};

#[cfg(feature = "wgpu")]
pub(crate) use gpu::{Ask, ask};
#[cfg(not(feature = "wgpu"))]
pub(crate) use silent::{Ask, ask};

/// The last density that anyone heard of, a good guess for a newcomer.
static LAST: AtomicU32 = AtomicU32::new(0);

/// The density around a bot, as the bits of a number. Zero means that nobody
/// has said it yet.
#[derive(Clone, Debug, Default)]
pub(crate) struct Density(Arc<AtomicU32>);

impl Density {
    pub(crate) fn get(&self) -> Option<f32> {
        [&*self.0, &LAST]
            .map(|density| f32::from_bits(density.load(Relaxed)))
            .into_iter()
            .find(|density| *density > 0.0)
    }

    pub(crate) fn set(&self, density: f32) {
        self.0.store(density.to_bits(), Relaxed);
        LAST.store(density.to_bits(), Relaxed);
    }
}

#[cfg(feature = "wgpu")]
mod gpu {
    use std::sync::atomic::AtomicBool;

    use iced_core::Rectangle;
    pub(crate) use iced_wgpu::primitive::Renderer as Ask;
    use iced_wgpu::{
        graphics::Viewport,
        primitive::{Pipeline, Primitive},
        wgpu::{Device, Queue, RenderPass, TextureFormat},
    };

    use super::{AtomicU32, Density, Relaxed};

    /// Questions to ask before giving up on a renderer that cannot answer. The
    /// one that draws without a graphics card logs a warning for each.
    const PATIENCE: u32 = 4;

    static ASKED: AtomicU32 = AtomicU32::new(0);
    static IS_ANSWERED: AtomicBool = AtomicBool::new(false);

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
            IS_ANSWERED.store(true, Relaxed);
        }

        fn draw(&self, _: &Nothing, _: &mut RenderPass<'_>) -> bool {
            true
        }
    }

    /// Asks how many pixels there are in each logical one of these bounds.
    pub(crate) fn ask(renderer: &mut impl Ask, bounds: Rectangle, density: &Density) {
        if IS_ANSWERED.load(Relaxed) || ASKED.fetch_add(1, Relaxed) < PATIENCE {
            let question = Question { width: bounds.width, density: density.clone() };

            renderer.draw_primitive(bounds, question);
        }
    }
}

#[cfg(not(feature = "wgpu"))]
mod silent {
    use iced_core::Rectangle;
    pub(crate) use iced_core::Renderer as Ask;

    use super::Density;

    /// Nobody can answer without a graphics card.
    pub(crate) fn ask(_: &mut impl Ask, _: Rectangle, _: &Density) {}
}
