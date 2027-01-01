//! Bots with real pixels in the buffers of ratatui, read as a terminal would.
#![cfg(feature = "pixels")]

use std::{io::Cursor, time::Duration};

use botijo::{
    Color as Dye, Finish, Options, Shape, State,
    terminal::{Colors, Profile},
};
use botijo_ratatui::{Botijo, BotijoState};
use png::{Decoder, Transformations};
use ratatui::{
    buffer::Buffer,
    layout::{Position, Rect},
    style::{Color, Style},
    widgets::StatefulWidget,
};

const FRAME: Duration = Duration::from_millis(33);
const NIGHT: Color = Color::Rgb(20, 20, 40);
const PLACEHOLDER: char = '\u{10EEEE}';

fn profile() -> Profile {
    let mut profile = Profile::default();

    profile.pictures = true;
    profile.cell_size = Some([10, 20]);
    profile
}

fn widget() -> Botijo {
    Botijo::new().profile(profile()).pixels(true)
}

fn circle() -> Options {
    Options::new("ada").shape(Shape::Circle).color(Dye::Milk)
}

fn drawn(widget: &Botijo, area: Rect, bot: &mut BotijoState) -> Buffer {
    let mut buffer = Buffer::empty(Rect::new(0, 0, 80, 30));

    widget.render(area, &mut buffer, bot);
    buffer
}

/// The cells that show a piece of a picture.
fn pieces(buffer: &Buffer) -> Vec<Position> {
    buffer.area.positions().filter(|at| buffer[*at].symbol().contains(PLACEHOLDER)).collect()
}

/// A picture as it gets to a terminal.
struct Sent {
    /// What to do with it.
    keys: String,
    width: usize,
    /// Red, green, blue and alpha.
    pixels: Vec<[u8; 4]>,
}

fn bytes_of(base64: &str) -> Vec<u8> {
    let value = |letter: u8| match letter {
        b'A'..=b'Z' => letter - b'A',
        b'a'..=b'z' => letter - b'a' + 26,
        b'0'..=b'9' => letter - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => 0,
    };
    let group_of = |letters: &[u8]| {
        let bits = letters.iter().fold(0, |bits, letter| bits << 6 | u32::from(value(*letter)));
        let count = letters.iter().filter(|letter| **letter != b'=').count() - 1;

        bits.to_be_bytes().into_iter().skip(1).take(count)
    };

    base64.as_bytes().chunks(4).flat_map(group_of).collect()
}

fn sent(buffer: &Buffer) -> Sent {
    let symbols = buffer.area.positions().map(|at| buffer[at].symbol());
    let messages: Vec<&str> = symbols.filter(|symbol| symbol.contains('\x1b')).collect();

    assert_eq!(messages.len(), 1, "a single cell brings the picture");

    let pieces: Vec<(&str, &str)> = messages[0]
        .split("\x1b_G")
        .filter_map(|piece| piece.split("\x1b\\").next()?.split_once(';'))
        .collect();
    let data: String = pieces.iter().map(|piece| piece.1).collect();
    let mut decoder = Decoder::new(Cursor::new(bytes_of(&data)));

    decoder.set_transformations(Transformations::EXPAND);

    let mut reader = decoder.read_info().expect("it is a PNG");
    let mut bytes = vec![0; reader.output_buffer_size().expect("it has a size")];
    let frame = reader.next_frame(&mut bytes).expect("it has a picture");

    Sent {
        keys: pieces[0].0.to_owned(),
        width: frame.width as usize,
        pixels: bytes.as_chunks().0.to_vec(),
    }
}

#[test]
fn should_send_the_bot_as_it_is_painted() {
    let buffer = drawn(&widget(), Rect::new(2, 1, 16, 8), &mut BotijoState::new(circle()));
    let Sent { keys, width, pixels } = sent(&buffer);
    let [_, _, _, edge] = pixels[0];
    let middle = pixels[90 * 160 + 80];

    assert!(keys.contains("c=16,r=8"), "{keys}");
    assert_eq!([width, pixels.len() / width], [160, 160]);
    assert_eq!(edge, 0);
    assert!(middle.iter().all(|value| *value > 200), "{middle:?} is not milk");
}

#[test]
fn should_keep_what_is_around_and_behind() {
    let area = Rect::new(0, 0, 16, 8);
    let mut buffer = Buffer::empty(area);

    for y in 0..8 {
        buffer.set_string(0, y, "text text text t", Style::new().bg(NIGHT));
    }

    let before = buffer.clone();

    widget().render(area, &mut buffer, &mut BotijoState::new(circle()));

    assert_eq!(buffer[(15, 0)], before[(15, 0)]);
    assert!(buffer[(0, 0)].symbol().ends_with('t'), "the one that brings it too");
    assert!(pieces(&buffer).contains(&Position::new(8, 4)));
    assert!(area.positions().all(|at| buffer[at].bg == NIGHT));
}

#[test]
fn should_use_blocks_where_there_cannot_be_pictures() {
    let area = Rect::new(0, 0, 16, 8);
    let mut few = profile();

    few.colors = Colors::Ansi256;

    for profile in [Profile::default(), few] {
        let widget = Botijo::new().profile(profile);
        let [with, without] = [widget.clone().pixels(true), widget]
            .map(|widget| drawn(&widget, area, &mut BotijoState::new(circle())));

        assert_eq!(with, without);
        assert_eq!(pieces(&with), [] as [Position; 0]);
    }
}

#[test]
fn should_send_nothing_while_it_is_still() {
    let area = Rect::new(0, 0, 24, 12);
    let mut bot = BotijoState::new(circle());
    let [before, after] = [(); 2].map(|()| drawn(&widget(), area, &mut bot));

    assert_eq!(before.diff(&after).len(), 0);
}

#[test]
fn should_replace_a_small_picture_and_take_turns_with_large_ones() {
    let names = |area: Rect| {
        let mut bot = BotijoState::new(circle().state(State::Thinking));

        [(); 2].map(|()| {
            bot.advance(FRAME * 10);

            let buffer = drawn(&widget(), area, &mut bot);

            buffer[pieces(&buffer)[0]].fg
        })
    };
    let small = names(Rect::new(0, 0, 6, 3));
    let large = names(Rect::new(0, 0, 24, 12));

    assert_eq!(small[0], small[1]);
    assert_ne!(large[0], large[1]);
}

#[test]
fn should_stay_within_any_area() {
    for area in [
        Rect::ZERO,
        Rect::new(3, 3, 1, 1),
        Rect::new(0, 29, 80, 1),
        Rect::new(79, 0, 1, 30),
        Rect::new(70, 20, 30, 30),
        Rect::new(100, 100, 16, 8),
    ] {
        for finish in [Finish::Gloss, Finish::Plush] {
            let mut bot = BotijoState::new(circle().finish(finish).state(State::Excited));
            let buffer = drawn(&widget(), area, &mut bot);

            assert!(pieces(&buffer).iter().all(|at| area.contains(*at)), "{area}");
        }
    }
}

#[test]
fn should_look_at_the_pointer() {
    let area = Rect::new(20, 5, 24, 12);
    let eyes_with = |pointer: Position| {
        let mut bot = BotijoState::new(circle().follow(true));

        drawn(&widget(), area, &mut bot);
        bot.set_pointer(pointer);

        for _ in 0..30 {
            bot.advance(FRAME);
        }

        let Sent { width, pixels, .. } = sent(&drawn(&widget(), area, &mut bot));
        let is_dark = |pixel: &[u8; 4]| pixel[0] < 90 && pixel[3] == 255;
        let eyes: Vec<f64> = (0..pixels.len())
            .filter(|at| is_dark(&pixels[*at]))
            .map(|at| (at % width) as f64)
            .collect();

        eyes.iter().sum::<f64>() / eyes.len() as f64
    };
    let [left, right] = [(0, 11), (79, 11)].map(|at| eyes_with(at.into()));

    assert!(left + 10.0 < 120.0 && 120.0 < right - 10.0, "{left} and {right}");
}
