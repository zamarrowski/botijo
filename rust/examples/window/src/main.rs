//! A bot in a window, without any GUI library. Whoever can put pixels on a
//! screen can do the same.
//!
//! It looks at the pointer. Click on it to see what else it can do.
//!
//! ```sh
//! cargo run --release -p botijo-window -- ada
//! ```

use std::{
    env,
    error::Error,
    num::NonZeroU32,
    rc::Rc,
    time::{Duration, Instant},
};

use botijo::{Options, Picture, Portrait, State};
use softbuffer::{Context, Surface};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

/// Width and height of the bot, in logical pixels.
const SIZE: f64 = 240.0;
/// Red, green and blue of what is behind it.
const PAGE: [u8; 3] = [252, 251, 247];
/// Time from one frame to the next.
const FRAME: Duration = Duration::from_micros(16_667);

type Canvas = Surface<Rc<Window>, Rc<Window>>;

struct App {
    portrait: Portrait,
    canvas: Option<Canvas>,
    /// When the bot last moved.
    clock: Instant,
    /// Which of all the states it shows.
    state: usize,
}

fn main() -> Result<(), Box<dyn Error>> {
    let name = env::args().nth(1).unwrap_or_else(|| "ada".to_owned());
    let options = Options::new(name).size(SIZE).follow(true).interactive(true);
    // Jumps leave the canvas of the bot, so its picture has some room around.
    let portrait = Portrait::new(options).margin(0.3);
    let mut app = App { portrait, canvas: None, clock: Instant::now(), state: 0 };

    Ok(EventLoop::new()?.run_app(&mut app)?)
}

fn open(event_loop: &ActiveEventLoop) -> Result<Canvas, Box<dyn Error>> {
    let size = LogicalSize::new(SIZE * 2.0, SIZE * 2.0);
    let window = Window::default_attributes().with_title("botijo").with_inner_size(size);
    let window = Rc::new(event_loop.create_window(window)?);

    Ok(Surface::new(&Context::new(Rc::clone(&window))?, window)?)
}

/// Puts a pixel of the picture on top of the page. Its colour is multiplied by
/// its alpha already, so the page only fills in the rest.
fn over_page([red, green, blue, alpha]: [u8; 4]) -> u32 {
    let mix = |channel: u8, page: u8| {
        u32::from(channel) + (u32::from(page) * u32::from(255 - alpha) + 127) / 255
    };

    mix(red, PAGE[0]) << 16 | mix(green, PAGE[1]) << 8 | mix(blue, PAGE[2])
}

/// Pixels from the edge of a window to a picture in the middle of it.
fn gap(room: u32, picture: &Picture) -> u32 {
    room.saturating_sub(picture.side()) / 2
}

impl App {
    /// Paints the bot with one pixel for each of the screen. Returns whether
    /// its picture has changed.
    fn paint(&mut self) -> bool {
        let scale = self.canvas.as_ref().map_or(1.0, |canvas| canvas.window().scale_factor());

        self.portrait.paint((SIZE * scale).round() as u32).is_some()
    }

    /// Puts its last picture in the middle of the window.
    fn show(&mut self) -> Result<(), Box<dyn Error>> {
        self.paint();

        let Some(canvas) = &mut self.canvas else { return Ok(()) };
        let (width, height) = canvas.window().inner_size().into();
        let (Some(columns), Some(rows)) = (NonZeroU32::new(width), NonZeroU32::new(height)) else {
            return Ok(());
        };

        canvas.resize(columns, rows)?;

        let mut pixels = canvas.buffer_mut()?;
        let picture = self.portrait.picture();
        let [left, top] = [width, height].map(|room| gap(room, picture) as usize);
        let lines = picture.premultiplied().chunks_exact(picture.side() as usize * 4);

        pixels.fill(over_page([0; 4]));

        for (row, line) in pixels.chunks_exact_mut(width as usize).skip(top).zip(lines) {
            for (pixel, color) in row.iter_mut().skip(left).zip(line.as_chunks().0) {
                *pixel = over_page(*color);
            }
        }

        Ok(pixels.present()?)
    }

    /// Tells the bot where the pointer is, in logical pixels from its corner.
    fn point(&mut self, PhysicalPosition { x, y }: PhysicalPosition<f64>) {
        let Some(canvas) = &self.canvas else { return };
        let window = canvas.window();
        let picture = self.portrait.picture();
        let PhysicalSize { width, height } = window.inner_size();
        let from_corner = |at: f64, room| {
            (at - f64::from(gap(room, picture) + picture.margin())) / window.scale_factor()
        };
        let point = [from_corner(x, width), from_corner(y, height)];

        self.portrait.bot_mut().set_pointer(point);
    }

    /// Asks it for the next state. Its springs take it there.
    fn change_state(&mut self) {
        let bot = self.portrait.bot_mut();

        self.state = (self.state + 1) % State::ALL.len();
        bot.update(bot.options().clone().state(State::ALL[self.state]));
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.canvas = open(event_loop).inspect_err(|error| eprintln!("No window: {error}")).ok();

        if self.canvas.is_none() {
            event_loop.exit();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let bot = self.portrait.bot_mut();

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.show() {
                    eprintln!("No picture: {error}");
                    event_loop.exit();
                }
            }
            WindowEvent::CursorMoved { position, .. } => self.point(position),
            WindowEvent::CursorLeft { .. } => bot.set_pointer(None),
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => match state {
                ElementState::Pressed => bot.press(),
                ElementState::Released => {
                    bot.release();
                    self.change_state();
                }
            },
            _ => {}
        }
    }

    /// Lets time pass sixty times a second, but only while the bot has
    /// something left to do. The window changes only when its picture does.
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let since = self.clock.elapsed();

        if since >= FRAME {
            // After a rest, it goes on from where it was.
            self.portrait.advance(since.as_secs_f64().min(0.05));
            self.clock = Instant::now();

            if self.paint()
                && let Some(canvas) = &self.canvas
            {
                canvas.window().request_redraw();
            }
        }

        event_loop.set_control_flow(if self.portrait.bot().is_awake() {
            ControlFlow::WaitUntil(self.clock + FRAME)
        } else {
            ControlFlow::Wait
        });
    }
}
