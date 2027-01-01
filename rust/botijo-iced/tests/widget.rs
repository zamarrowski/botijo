//! Bots in an app that has no window.

use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

use botijo_iced::{Animate, Botijo, Gesture, Shape, State, botijo, play};
use iced::{
    Background, Color, Element, Event, Point, Rectangle, Size, Task, Transformation, Vector,
    advanced::{
        clipboard,
        image::{self, Allocation, Error, Handle, Image},
        mouse::{self, Cursor},
        renderer::{self, Quad},
    },
    futures::executor::block_on_stream,
    touch::{self, Finger},
    widget::{column, mouse_area, opaque, space, stack},
    window::{self, RedrawRequest},
};
use iced_runtime::{
    Action, UserInterface,
    task::into_stream,
    user_interface::{self, Cache},
};

const FRAME: Duration = Duration::from_micros(16_667);
const WINDOW: Size = Size::new(800.0, 600.0);
/// Where the pointer is when it is over the bot of [`App::show`].
const OVER: Point = Point::new(40.0, 40.0);

/// A renderer that only takes note of what it is asked for.
#[derive(Default)]
struct Paper {
    painted: Vec<(Handle, Rectangle)>,
    loaded: RefCell<usize>,
}

impl renderer::Renderer for Paper {
    fn start_layer(&mut self, _: Rectangle) {}
    fn end_layer(&mut self) {}
    fn start_transformation(&mut self, _: Transformation) {}
    fn end_transformation(&mut self) {}
    fn fill_quad(&mut self, _: Quad, _: impl Into<Background>) {}
    fn reset(&mut self, _: Rectangle) {
        self.painted.clear();
    }
    fn allocate_image(
        &mut self,
        _: &Handle,
        _: impl FnOnce(Result<Allocation, Error>) + Send + 'static,
    ) {
    }
}

impl image::Renderer for Paper {
    type Handle = Handle;

    fn load_image(&self, _: &Handle) -> Result<Allocation, Error> {
        *self.loaded.borrow_mut() += 1;
        Err(Error::Unsupported)
    }

    fn measure_image(&self, _: &Handle) -> Option<Size<u32>> {
        None
    }

    fn draw_image(&mut self, image: Image, bounds: Rectangle, _: Rectangle) {
        self.painted.push((image.handle, bounds));
    }
}

#[cfg(feature = "wgpu")]
impl iced_wgpu::primitive::Renderer for Paper {
    fn draw_primitive(&mut self, _: Rectangle, _: impl iced_wgpu::Primitive) {}
}

/// An app that runs by hand, one frame at a time.
struct App {
    cache: Cache,
    now: Instant,
    cursor: Cursor,
    paper: Paper,
    window: Size,
}

/// What comes out of a frame.
struct Frame<Message> {
    messages: Vec<Message>,
    is_resting: bool,
    painted: Vec<(Handle, Rectangle)>,
}

impl<Message> Frame<Message> {
    fn handle(&self) -> &Handle {
        &self.painted[0].0
    }

    /// The pixels of the picture that was painted, and how wide it is.
    fn picture(&self) -> (&[u8], usize) {
        match self.handle() {
            Handle::Rgba { width, pixels, .. } => (pixels, *width as usize),
            other => panic!("{other:?} should have pixels"),
        }
    }
}

type Scene<'a, Message> = Element<'a, Message, (), Paper>;

impl App {
    fn new() -> Self {
        Self {
            cache: Cache::new(),
            now: Instant::now(),
            cursor: Cursor::Unavailable,
            paper: Paper::default(),
            window: WINDOW,
        }
    }

    fn with_ui<'a, Message: 'a, T>(
        &mut self,
        scene: impl Into<Scene<'a, Message>>,
        run: impl FnOnce(&mut UserInterface<'a, Message, (), Paper>, &mut Self) -> T,
    ) -> T {
        let cache = std::mem::take(&mut self.cache);
        let mut ui = UserInterface::build(scene, self.window, cache, &mut self.paper);
        let result = run(&mut ui, self);

        self.cache = ui.into_cache();
        result
    }

    fn frame<'a, Message: 'a>(
        &mut self,
        events: &[Event],
        scene: impl Into<Scene<'a, Message>>,
    ) -> Frame<Message> {
        self.now += FRAME;

        let now = Event::Window(window::Event::RedrawRequested(self.now));
        let events: Vec<Event> = events.iter().cloned().chain([now]).collect();

        self.with_ui(scene, |ui, app| {
            let mut messages = Vec::new();
            let (state, _) =
                ui.update(&events, app.cursor, &mut app.paper, &mut clipboard::Null, &mut messages);
            let style = renderer::Style { text_color: Color::BLACK };

            ui.draw(&mut app.paper, &(), &style, app.cursor);

            let user_interface::State::Updated { redraw_request, .. } = state else {
                panic!("bots never ask for a new ui")
            };

            Frame {
                messages,
                is_resting: redraw_request == RedrawRequest::Wait,
                painted: std::mem::take(&mut app.paper.painted),
            }
        })
    }

    /// Shows a bot for that many frames and returns the last one.
    fn show<Message: Clone>(&mut self, frames: usize, bot: &Botijo<Message>) -> Frame<Message> {
        for _ in 1..frames {
            self.frame(&[], bot.clone());
        }

        self.frame(&[], bot.clone())
    }

    fn point<Message: Clone>(&mut self, at: Point, bot: &Botijo<Message>) -> Frame<Message> {
        self.cursor = Cursor::Available(at);
        self.frame(&[moved(at)], bot.clone())
    }
}

fn moved(at: Point) -> Event {
    Event::Mouse(mouse::Event::CursorMoved { position: at })
}

fn pressed() -> Event {
    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
}

fn released() -> Event {
    Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
}

fn calm(name: &str) -> Botijo<()> {
    botijo(name).animate(Animate::Hover)
}

/// How much of a picture is covered, in pixels.
fn area((picture, _): (&[u8], usize)) -> usize {
    picture.chunks(4).filter(|pixel| pixel[3] > 127).count()
}

/// How tall a bot is in a picture, in pixels.
fn height((picture, side): (&[u8], usize)) -> usize {
    let rows = picture.chunks(side * 4);

    rows.filter(|row| row.chunks(4).any(|pixel| pixel[3] > 127)).count()
}

/// The average place of the darkest pixels, which are the eyes of a pale bot.
fn eyes((picture, side): (&[u8], usize)) -> Vector {
    let dark: Vec<Vector> = picture
        .chunks(4)
        .enumerate()
        .filter(|(_, pixel)| pixel[3] == 255 && pixel[0] < 80)
        .map(|(at, _)| Vector::new((at % side) as f32, (at / side) as f32))
        .collect();

    dark.iter().fold(Vector::ZERO, |sum, place| sum + *place) * (1.0 / dark.len() as f32)
}

#[test]
fn should_take_only_its_canvas_in_the_layout() {
    let bots = column![calm("ada").size(96), calm("bob").size(40)];
    let painted = App::new().frame(&[], bots).painted;
    let [ada, bob] = [painted[0].1, painted[1].1];

    // Almost a third of its size on each side, for jumps.
    assert!((ada.x + 29.0).abs() < 0.1 && (ada.width - 154.0).abs() < 0.1);
    assert!((bob.y - 84.0).abs() < 0.1 && (bob.height - 64.0).abs() < 0.1);
}

#[test]
fn should_give_each_pixel_of_the_picture_one_of_the_screen() {
    for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 3.0] {
        let bot = calm("ada").size(33).scale_factor(scale);
        let frame = App::new().frame(&[], column![space().height(10.3), bot]);
        let (_, side) = frame.picture();
        let bounds = frame.painted[0].1 * Transformation::scale(scale);
        let edges = [bounds.x, bounds.x + bounds.width];

        assert_eq!((edges[1].round() - edges[0].round()) as usize, side, "at {scale}");
        assert!((bounds.width - side as f32).abs() < 1e-3, "at {scale}");
    }
}

#[test]
fn should_send_a_new_picture_only_when_it_changes() {
    let mut app = App::new();
    let still = app.show(1, &calm("ada")).handle().id();

    assert_eq!(app.show(5, &calm("ada")).handle().id(), still);

    let excited = botijo::<()>("ada").state(State::Excited);

    assert_ne!(app.show(5, &excited).handle().id(), app.show(5, &excited).handle().id());
}

#[test]
fn should_have_large_pictures_ready_before_they_are_drawn() {
    let mut app = App::new();

    app.show(3, &calm("ada").size(64));
    assert_eq!(*app.paper.loaded.borrow(), 0);

    app.show(3, &calm("ada").size(500));
    assert_eq!(*app.paper.loaded.borrow(), 1);
}

#[test]
fn should_ask_for_frames_only_while_it_is_awake() {
    assert!(!App::new().show(5, &botijo::<()>("ada")).is_resting);
    assert!(App::new().show(5, &calm("ada")).is_resting);
    assert!(App::new().show(5, &botijo::<()>("ada").animate(Animate::Never)).is_resting);
}

#[test]
fn should_ask_for_one_more_frame_when_the_pixels_may_have_changed() {
    let mut app = App::new();

    app.show(5, &calm("ada"));
    app.window = Size::new(400.0, 300.0);

    assert!(!app.show(1, &calm("ada")).is_resting);
    assert!(app.show(1, &calm("ada")).is_resting);

    let rescaled = Event::Window(window::Event::Rescaled(1.0));

    assert!(!app.frame(&[rescaled], calm("ada")).is_resting);
    assert!(app.show(1, &calm("ada")).is_resting);
}

/// Does what iced does with a task, and returns whether it asked for a frame.
fn perform(app: &mut App, bot: &Botijo<()>, task: Task<()>) -> bool {
    block_on_stream(into_stream(task).expect("something to do")).fold(false, |_, action| {
        match action {
            Action::Widget(mut operation) => {
                app.with_ui(bot.clone(), |ui, app| ui.operate(&app.paper, &mut *operation));
                false
            }
            Action::Window(window::Action::RedrawAll) => true,
            other => panic!("{other:?} has nothing to do with gestures"),
        }
    })
}

#[test]
fn should_play_a_gesture_and_rest_again() {
    let mut app = App::new();
    let bot = calm("ada").id("ada");
    let still = app.show(5, &bot).handle().id();

    assert!(perform(&mut app, &bot, play("bob", Gesture::Hop)));
    assert!(app.show(1, &bot).is_resting);

    assert!(perform(&mut app, &bot, play("ada", Gesture::Hop)));
    assert!(!app.show(1, &bot).is_resting);
    assert_ne!(app.show(10, &bot).handle().id(), still);
    assert!(app.show(600, &bot).is_resting);
}

#[test]
fn should_come_out_of_nothing_only_once() {
    let mut app = App::new();
    let bot = calm("ada").enter(Gesture::Pop);
    let mut show = |top: f32| app.frame(&[], column![space().height(top), bot.clone()]);
    let whole = area(App::new().show(1, &calm("ada")).picture());
    let born = area(show(1.0).picture());

    assert!(born * 2 < whole, "{born} of {whole}");

    // It goes out of sight and comes back.
    assert_eq!(show(WINDOW.height).painted.len(), 0);
    assert_eq!(area(show(1.0).picture()), whole);
}

#[test]
fn should_find_its_own_way_to_something_else() {
    let mut app = App::new();
    let circle = calm("ada").shape(Shape::Circle);
    let star = calm("ada").shape(Shape::Star);
    let before = app.show(1, &circle).picture().0.to_vec();
    let after = App::new().show(1, &star).picture().0.to_vec();
    let halfway = app.show(6, &star).picture().0.to_vec();

    assert_ne!(halfway, before);
    assert_ne!(halfway, after);
    assert!(app.show(600, &star).is_resting);
}

#[test]
fn should_stretch_with_the_loudness_it_is_told() {
    let mut app = App::new();
    let speaking = |level: f32| botijo::<()>("ada").state(State::Speaking).level(level);
    let mut height_at = |level| height(app.show(60, &speaking(level)).picture());
    let [quiet, loud, quiet_again] = [0.0, 1.0, 0.0].map(&mut height_at);

    assert!(loud > quiet && loud > quiet_again, "{quiet}, {loud}, {quiet_again}");
}

#[test]
fn should_publish_clicks_and_keep_them_for_itself() {
    let mut app = App::new();
    let bot = || botijo("ada").size(96).on_press("bot");
    let card = |bot: Botijo<&'static str>| mouse_area(bot).on_press("card");

    app.cursor = Cursor::Available(OVER);
    app.frame(&[], card(bot()));

    assert_eq!(app.frame(&[pressed()], card(bot())).messages.len(), 0);
    assert_eq!(app.frame(&[released()], card(bot())).messages, ["bot"]);

    // It starts on the bot and ends somewhere else.
    app.frame(&[pressed()], card(bot()));
    app.cursor = Cursor::Available(Point::new(700.0, 500.0));
    assert_eq!(app.frame(&[released()], card(bot())).messages.len(), 0);
}

#[test]
fn should_let_clicks_through_when_nobody_waits_for_them() {
    let mut app = App::new();
    let bot = botijo("ada").animate(Animate::Hover).size(96).interactive(true);

    app.cursor = Cursor::Available(OVER);
    app.frame(&[moved(OVER)], mouse_area(bot.clone()).on_press("card"));

    let frame = app.frame(&[pressed()], mouse_area(bot).on_press("card"));

    assert_eq!(frame.messages, ["card"]);
    assert!(!frame.is_resting);
}

#[test]
fn should_perk_up_under_the_pointer_unless_something_covers_it() {
    let bot = || calm("ada").size(96).interactive(true);
    let hover = |at: Point, is_covered: bool| {
        let mut app = App::new();
        let scene = || {
            let cover = is_covered.then(|| opaque(space().width(200).height(200)));

            stack![bot()].push(cover)
        };

        app.frame(&[], scene());
        app.frame(&[], scene());
        app.cursor = Cursor::Available(at);
        app.frame(&[moved(at)], scene())
    };

    assert!(hover(Point::new(700.0, 500.0), false).is_resting);
    assert!(!hover(OVER, false).is_resting);
    assert!(hover(OVER, true).is_resting);
}

#[test]
fn should_follow_the_pointer_and_look_where_it_is_told() {
    let pale = || botijo::<()>("ada").color([250, 250, 250]).shape(Shape::Circle).size(96);
    let looking = |bot: Botijo<()>, at: Point| {
        let mut app = App::new();

        app.show(1, &bot);
        app.point(at, &bot);
        eyes(app.show(60, &bot).picture())
    };
    let right = looking(pale().follow(true), Point::new(700.0, 50.0));
    let below = looking(pale().follow(true), Point::new(50.0, 590.0));
    let told = looking(pale().look_at(Point::new(50.0, 590.0)), Point::new(700.0, 50.0));

    assert!(right.x > below.x + 5.0, "{right:?} {below:?}");
    assert!(below.y > right.y + 5.0, "{right:?} {below:?}");
    assert!((told.x - below.x).hypot(told.y - below.y) < 3.0, "{told:?} {below:?}");
}

#[test]
fn should_forget_a_finger_that_has_gone() {
    let mut app = App::new();
    let bot = calm("ada").size(96).interactive(true);
    let (id, position) = (Finger(0), OVER);

    app.show(5, &bot);
    app.cursor = Cursor::Available(OVER);
    app.frame(&[Event::Touch(touch::Event::FingerPressed { id, position })], bot.clone());
    app.frame(&[Event::Touch(touch::Event::FingerLifted { id, position })], bot.clone());

    assert!(app.show(600, &bot).is_resting);
}

#[test]
fn should_survive_odd_sizes() {
    for size in [f32::NAN, f32::INFINITY, -4.0, 0.0, 0.2, 20_000.0] {
        App::new().show(2, &calm("ada").size(size));
    }
}
