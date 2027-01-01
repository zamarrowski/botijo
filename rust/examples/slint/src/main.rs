//! A bot in a window made with Slint. It looks at the pointer and spins when
//! you click.
//!
//! ```sh
//! cargo run --release
//! ```

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::{Duration, Instant},
};

use botijo::{Gesture, Options, Picture, Portrait};
use slint::{ComponentHandle, Image, PlatformError, SharedPixelBuffer, Timer, TimerMode, Weak};

slint::slint! {
    #[edition = "1.19"]

    export component Page inherits Window {
        in property <image> picture;
        in property <length> size;
        callback pointed(x: length, y: length);
        callback left();
        callback pressed();
        callback released();

        title: "botijo";
        preferred-width: root.size * 2;
        preferred-height: root.size * 2;
        background: #fcfbf7;

        Image {
            // Each pixel of the picture falls on one of the screen.
            source: root.picture;
            width: self.source.width * 1phx;
            height: self.source.height * 1phx;
            x: floor((root.width - self.width) / 2phx) * 1phx;
            y: floor((root.height - self.height) / 2phx) * 1phx;
        }

        TouchArea {
            pointer-event(event) => {
                if (event.kind == PointerEventKind.down) {
                    root.pressed();
                } else if (event.kind == PointerEventKind.up) {
                    root.released();
                } else {
                    // From the corner of the bot, which is in the middle.
                    root.pointed(
                        self.mouse-x - (root.width - root.size) / 2,
                        self.mouse-y - (root.height - root.size) / 2
                    );
                }
            }
            changed has-hover => {
                if (!self.has-hover) {
                    root.left();
                }
            }
        }
    }
}

/// Width and height of the bot, in logical pixels.
const SIZE: f32 = 240.0;
/// Time from one frame to the next.
const FRAME: Duration = Duration::from_millis(16);

/// Turns a picture of botijo into one of Slint.
fn image_of(picture: &Picture) -> Image {
    let side = picture.side();

    Image::from_rgba8_premultiplied(SharedPixelBuffer::clone_from_slice(
        picture.premultiplied(),
        side,
        side,
    ))
}

/// A bot that lives in a page.
struct Actor {
    portrait: RefCell<Portrait>,
    page: Weak<Page>,
    /// Lets time pass while the bot is awake.
    timer: Timer,
    clock: Cell<Instant>,
}

impl Actor {
    fn new(page: &Page) -> Rc<Self> {
        let options = Options::new("ada").size(SIZE.into()).follow(true).interactive(true);
        let actor = Rc::new(Self {
            // Jumps leave the canvas of the bot, so its picture has some room around.
            portrait: RefCell::new(Portrait::new(options).margin(0.3)),
            page: page.as_weak(),
            timer: Timer::default(),
            clock: Cell::new(Instant::now()),
        });
        let weak = Rc::downgrade(&actor);

        actor.timer.start(TimerMode::Repeated, FRAME, move || {
            if let Some(actor) = weak.upgrade() {
                actor.live();
            }
        });
        actor
    }

    /// Moves the bot and shows its picture if it has changed.
    fn live(&self) {
        let Some(page) = self.page.upgrade() else { return };
        let mut portrait = self.portrait.borrow_mut();
        let seconds = self.clock.replace(Instant::now()).elapsed().as_secs_f64();

        // After a rest, it goes on from where it was.
        if !portrait.advance(seconds.min(0.05)) {
            self.timer.stop();
        }

        if let Some(picture) = portrait.paint((SIZE * page.window().scale_factor()).round() as u32)
        {
            page.set_picture(image_of(picture));
        }
    }

    /// Tells the bot something, which may wake it up.
    fn tell(&self, what: impl FnOnce(&mut botijo::Bot)) {
        what(self.portrait.borrow_mut().bot_mut());

        if !self.timer.running() {
            self.timer.restart();
        }
    }
}

fn main() -> Result<(), PlatformError> {
    let page = Page::new()?;
    let actor = Actor::new(&page);
    let [pointed, left, pressed, released] = std::array::from_fn(|_| Rc::clone(&actor));

    page.set_size(SIZE);
    page.on_pointed(move |x, y| pointed.tell(|bot| bot.set_pointer([x.into(), y.into()])));
    page.on_left(move || left.tell(|bot| bot.set_pointer(None)));
    page.on_pressed(move || pressed.tell(botijo::Bot::press));
    page.on_released(move || {
        released.tell(|bot| {
            bot.release();
            bot.play(Gesture::Spin);
        });
    });
    page.run()
}
