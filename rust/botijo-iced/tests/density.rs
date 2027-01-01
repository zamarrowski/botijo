//! Bots that want to know how many pixels the screen has. What they learn is
//! for the whole app, so they are on their own here.
#![cfg(feature = "wgpu")]

use std::{
    fmt::Debug,
    mem, slice,
    time::{Duration, Instant},
};

use botijo_iced::{Animate, Botijo, botijo};
use iced::{
    Background, Color, Element, Event, Rectangle, Size, Transformation,
    advanced::{
        clipboard,
        image::{self, Allocation, Error, Handle, Image},
        mouse::Cursor,
        renderer::{self, Quad},
    },
    widget::column,
    window::{self, RedrawRequest},
};
use iced_runtime::{
    UserInterface,
    user_interface::{Cache, State},
};

const BOTS: usize = 6;

/// A renderer that keeps the questions of a frame, as the one that draws with
/// the graphics card does, but whose frames never get to the screen.
#[derive(Default)]
struct Hidden {
    questions: Vec<Box<dyn Debug>>,
    pictures: Vec<u32>,
}

impl renderer::Renderer for Hidden {
    fn start_layer(&mut self, _: Rectangle) {}
    fn end_layer(&mut self) {}
    fn start_transformation(&mut self, _: Transformation) {}
    fn end_transformation(&mut self) {}
    fn fill_quad(&mut self, _: Quad, _: impl Into<Background>) {}
    fn reset(&mut self, _: Rectangle) {
        *self = Self::default();
    }
    fn allocate_image(
        &mut self,
        _: &Handle,
        _: impl FnOnce(Result<Allocation, Error>) + Send + 'static,
    ) {
    }
}

impl image::Renderer for Hidden {
    type Handle = Handle;

    fn load_image(&self, _: &Handle) -> Result<Allocation, Error> {
        Err(Error::Unsupported)
    }

    fn measure_image(&self, _: &Handle) -> Option<Size<u32>> {
        None
    }

    fn draw_image(&mut self, image: Image, _: Rectangle, _: Rectangle) {
        if let Handle::Rgba { width, .. } = image.handle {
            self.pictures.push(width);
        }
    }
}

impl iced_wgpu::primitive::Renderer for Hidden {
    fn draw_primitive(&mut self, _: Rectangle, question: impl iced_wgpu::Primitive) {
        self.questions.push(Box::new(question));
    }
}

/// An app full of bots like one.
struct App {
    bot: Botijo<()>,
    cache: Cache,
    now: Instant,
    screen: Hidden,
}

impl App {
    fn new(bot: Botijo<()>) -> Self {
        Self { bot, cache: Cache::new(), now: Instant::now(), screen: Hidden::default() }
    }

    /// Tells the app about an event that many times. Returns whether it waits for
    /// another frame after the last one, the only one that iced listens to.
    fn tell(&mut self, event: &Event, times: usize) -> bool {
        self.with_ui(|ui, screen| {
            let (event, messages) = (slice::from_ref(event), &mut Vec::new());
            let states = (0..times).map(|_| {
                ui.update(event, Cursor::Unavailable, screen, &mut clipboard::Null, messages).0
            });

            states.last().is_some_and(|state| {
                !matches!(state, State::Updated { redraw_request: RedrawRequest::Wait, .. })
            })
        })
    }

    /// Draws a frame after that many updates. Returns whether there is another.
    fn frame(&mut self, updates: usize) -> bool {
        self.now += Duration::from_micros(16_667);

        let now = window::Event::RedrawRequested(self.now);
        let goes_on = self.tell(&Event::Window(now), updates);
        let style = renderer::Style { text_color: Color::BLACK };

        self.with_ui(|ui, screen| ui.draw(screen, &(), &style, Cursor::Unavailable));
        goes_on
    }

    /// Whether it stops asking for frames sooner or later.
    fn rests(&mut self) -> bool {
        (0..600).any(|_| !self.frame(1))
    }

    fn with_ui<T>(
        &mut self,
        run: impl FnOnce(&mut UserInterface<'_, (), (), Hidden>, &mut Hidden) -> T,
    ) -> T {
        let bots = (0..BOTS).map(|_| self.bot.clone().into());
        let scene: Element<'_, (), (), Hidden> = column(bots).into();
        let cache = mem::take(&mut self.cache);
        let screen = &mut self.screen;
        let mut ui = UserInterface::build(scene, Size::new(800.0, 600.0), cache, screen);
        let result = run(&mut ui, screen);

        self.cache = ui.into_cache();
        result
    }
}

fn calm() -> Botijo<()> {
    botijo("ada").animate(Animate::Hover)
}

#[test]
fn should_ask_until_a_frame_gets_to_the_screen() {
    let mut app = App::new(calm());

    for frame in 1..10 {
        assert!(app.frame(1), "nobody has answered in frame {frame}");
        assert_eq!(app.screen.questions.len(), BOTS, "in frame {frame}");
    }
}

#[test]
fn should_ask_for_another_frame_when_iced_repeats_an_update() {
    assert!(App::new(calm()).frame(2));
}

#[test]
fn should_not_wait_for_what_it_has_been_told() {
    let mut app = App::new(calm().scale_factor(2.0));

    app.frame(1);
    assert!(!app.frame(1));
    assert_eq!(app.screen.questions.len(), 0);
}

#[test]
fn should_rest_even_if_nobody_ever_answers() {
    let mut app = App::new(calm());

    assert!(app.rests());
    assert!(!app.frame(1));
    assert_eq!(app.screen.questions.len(), BOTS, "someone may answer in a later frame");
}

#[test]
fn should_ask_for_a_frame_when_it_finds_out_that_it_is_blurred() {
    let mut app = App::new(calm());

    assert!(app.rests());

    let blurred = app.screen.pictures[0];
    let anything = Event::Window(window::Event::Focused);

    assert!(!app.tell(&anything, 1));
    app.tell(&Event::Window(window::Event::Rescaled(2.0)), 1);
    assert!(app.tell(&anything, 1));
    app.frame(1);
    assert_eq!(app.screen.pictures[0], 2 * blurred);
}

#[test]
fn should_have_pixels_to_spare_where_it_is_only_drawn() {
    let mut hint = App::new(calm());
    let mut dense = App::new(calm().scale_factor(2.0));

    // Nobody knows if there will be a second frame, as in a tooltip.
    hint.frame(0);
    dense.frame(0);
    assert_eq!(hint.screen.pictures[0], dense.screen.pictures[0]);
}
