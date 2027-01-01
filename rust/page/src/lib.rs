//! The bots of the website that run on Rust. `site/src/rust/bot.ts` is the other
//! half of this.
//!
//! Only numbers go from one to the other. A text has to be written where [`room`]
//! says, just before the call that reads it. A picture is four bytes for each of
//! its pixels, from where [`cells`] and [`pixels`] say until the next call.

use std::{cell::RefCell, collections::HashMap};

use botijo::{
    Bot, Gesture, Painter, Rgb,
    server::options_in,
    terminal::{Blocks, Cell, CellColor, CellPainter},
};

/// What a bot in an app has around it to jump, in widths of it.
const MARGIN: f64 = 0.3;

struct Life {
    bot: Bot,
    painter: Painter,
    /// One for each kind of blocks.
    cells: Vec<CellPainter>,
}

impl Life {
    fn new(bot: Bot) -> Self {
        let cells = Blocks::ALL.iter().map(|&blocks| CellPainter::new().blocks(blocks));

        Self { bot, painter: Painter::new().margin(MARGIN), cells: cells.collect() }
    }
}

#[derive(Default)]
struct Page {
    text: Vec<u8>,
    lives: Vec<Option<Life>>,
    /// The dots that each character fills, for each kind of blocks.
    dots: [HashMap<char, u8>; Blocks::ALL.len()],
    picture: Vec<u8>,
    side: u32,
}

impl Page {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.text).into_owned()
    }

    fn life(&mut self, index: usize) -> &mut Life {
        life_of(&mut self.lives, index)
    }
}

fn life_of(lives: &mut [Option<Life>], index: usize) -> &mut Life {
    lives[index].as_mut().expect("a bot that is still there")
}

thread_local! {
    static PAGE: RefCell<Page> = RefCell::default();
}

fn page<T>(work: impl FnOnce(&mut Page) -> T) -> T {
    PAGE.with_borrow_mut(work)
}

/// Where to write a text of that many bytes.
#[unsafe(no_mangle)]
pub extern "C" fn room(length: usize) -> *mut u8 {
    page(|page| {
        page.text.clear();
        page.text.resize(length, 0);
        page.text.as_mut_ptr()
    })
}

/// A bot with the options of an address, such as `/ada?state=love&animate`.
#[unsafe(no_mangle)]
pub extern "C" fn create(size: f64) -> usize {
    page(|page| {
        let options = options_in(&page.text()).size(size);

        let index = page.lives.iter().position(Option::is_none).unwrap_or_else(|| {
            page.lives.push(None);
            page.lives.len() - 1
        });

        page.lives[index] = Some(Life::new(Bot::new(options)));
        index
    })
}

/// Lets a bot go. Nobody can speak of it from then on.
#[unsafe(no_mangle)]
pub extern "C" fn destroy(index: usize) {
    page(|page| page.lives[index] = None);
}

/// Gives a bot the options of another address.
#[unsafe(no_mangle)]
pub extern "C" fn update(index: usize, size: f64) {
    page(|page| {
        let options = options_in(&page.text()).size(size);

        page.life(index).bot.update(options);
    });
}

/// Plays a gesture, such as `hop`.
#[unsafe(no_mangle)]
pub extern "C" fn play(index: usize) {
    page(|page| {
        if let Ok(gesture) = page.text().parse::<Gesture>() {
            page.life(index).bot.play(gesture);
        }
    });
}

/// Lets time pass.
#[unsafe(no_mangle)]
pub extern "C" fn advance(index: usize, seconds: f64) {
    page(|page| {
        page.life(index).bot.advance(seconds);
    });
}

/// Something to look at, in pixels from its corner.
#[unsafe(no_mangle)]
pub extern "C" fn look_at(index: usize, x: f64, y: f64) {
    page(|page| page.life(index).bot.look_at([x, y]));
}

/// Nothing to look at any more.
#[unsafe(no_mangle)]
pub extern "C" fn look_away(index: usize) {
    page(|page| page.life(index).bot.look_at(None));
}

/// The dots that each character fills.
fn dots_of(blocks: Blocks) -> HashMap<char, u8> {
    let [across, down] = blocks.dots();
    let last = u8::MAX >> (8 - across * down);

    (0..=last).map(|dots| (blocks.symbol(dots), dots)).collect()
}

/// A colour as a pixel. Without one, it lets see what the terminal has there.
fn pixel_of(color: Option<CellColor>) -> [u8; 4] {
    color
        .and_then(CellColor::rgb)
        .map_or([0; 4], |Rgb(red, green, blue)| [red, green, blue, u8::MAX])
}

/// Draws a line of characters, with a pixel for each of their dots.
fn draw(
    line: &[Cell],
    dots: &HashMap<char, u8>,
    [across, down]: [usize; 2],
    picture: &mut Vec<u8>,
) {
    for row in 0..down {
        for cell in line {
            let filled = dots[&cell.symbol] >> (row * across);
            let [front, back] = [cell.color, cell.background].map(pixel_of);
            let color_of = |dot| if filled >> dot & 1 == 1 { front } else { back };

            picture.extend((0..across).flat_map(color_of));
        }
    }
}

/// A bot as a terminal shows it over a colour, such as `0x17171b`. A pixel is a
/// dot of its characters.
#[unsafe(no_mangle)]
pub extern "C" fn cells(
    index: usize,
    columns: u16,
    rows: u16,
    kind: usize,
    ground: u32,
) -> *const u8 {
    page(|page| {
        let ground = Rgb::hex(ground);
        let Page { lives, dots, picture, .. } = page;
        let Life { bot, cells, .. } = life_of(lives, index);
        let shown = cells[kind].paint_over(&bot.drawing(), columns, rows, |_, _| Some(ground));
        let blocks = Blocks::ALL[kind];
        let dots = &mut dots[kind];

        if dots.is_empty() {
            *dots = dots_of(blocks);
        }

        picture.clear();

        for line in shown.lines() {
            draw(line, dots, blocks.dots(), picture);
        }

        picture.as_ptr()
    })
}

/// A bot as an app shows it, that many pixels wide without its margin.
#[unsafe(no_mangle)]
pub extern "C" fn pixels(index: usize, width: u32) -> *const u8 {
    page(|page| {
        let Life { bot, painter, .. } = life_of(&mut page.lives, index);
        let picture = painter.paint(&bot.drawing(), width);

        page.side = picture.side();
        page.picture = picture.straight();
        page.picture.as_ptr()
    })
}

/// How many pixels wide the last one is, with its margin.
#[unsafe(no_mangle)]
pub extern "C" fn side() -> u32 {
    page(|page| page.side)
}
