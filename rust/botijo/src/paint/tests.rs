//! What pictures have to be like, whatever they show.

#[cfg(feature = "png")]
use std::io::Cursor;

use std::collections::HashSet;

use super::{Painter, Picture};
use crate::{
    Badge, Bot, Channel, Color, Drawing, Finish, GestureSpec, Options, Rgb, Shape, State,
    options::Animate,
};

const SIZE: u32 = 64;
/// A place of every body, under its eyes.
const BELLY: [u32; 2] = [32, 44];

fn ada(finish: Finish) -> Options {
    Options::new("ada").finish(finish)
}

fn painted(options: &Options) -> Picture {
    Painter::new().paint(&Drawing::still(options), SIZE).clone()
}

fn belly_of(options: &Options) -> [u8; 4] {
    let [x, y] = BELLY;

    painted(options).pixel(x, y)
}

/// The furthest that any number is from the one in the same place of others.
fn furthest(one: &[u8], other: &[u8]) -> u8 {
    assert_eq!(one.len(), other.len());

    one.iter().zip(other).map(|(one, other)| one.abs_diff(*other)).max().unwrap_or(0)
}

#[test]
fn should_leave_what_is_around_a_bot_transparent() {
    for finish in Finish::ALL {
        let picture = painted(&ada(*finish));
        let last = SIZE - 1;

        for [x, y] in [[0, 0], [last, 0], [0, last], [last, last]] {
            assert_eq!(picture.pixel(x, y), [0; 4], "{finish:?}");
        }
    }
}

#[test]
fn should_hide_what_is_behind_a_body() {
    for finish in Finish::ALL.iter().filter(|finish| **finish != Finish::Glass) {
        let alpha = if *finish == Finish::Line { 0 } else { 255 };

        assert_eq!(belly_of(&ada(*finish))[3], alpha, "{finish:?}");
    }
}

/// Whoever mixes pictures would get odd colours from a channel over its alpha.
#[test]
fn should_give_no_pixel_more_colour_than_alpha() {
    for finish in Finish::ALL {
        let picture = painted(&ada(*finish).badge(Badge::Success).shadow(true));
        let (pixels, _) = picture.premultiplied().as_chunks::<4>();

        for [red, green, blue, alpha] in pixels {
            assert!(red.max(green).max(blue) <= alpha, "{finish:?}");
        }
    }
}

#[test]
fn should_let_what_is_behind_glass_through() {
    let [_, _, _, alpha] = belly_of(&ada(Finish::Glass));

    assert!((50..150).contains(&alpha), "{alpha}");
}

#[test]
fn should_paint_a_body_with_its_own_colours() {
    for finish in [Finish::Gloss, Finish::Matte, Finish::Flat, Finish::Plush, Finish::Crochet] {
        for color in [Color::Mint, Color::Cobalt, Color::Ink] {
            let drawing = Drawing::still(&ada(finish).color(color));
            let Rgb(red, green, blue) = drawing.rig.tones.base;
            let belly = belly_of(&ada(finish).color(color));
            let gap = furthest(&belly, &[red, green, blue, 255]);

            assert!(gap < 60, "{finish:?} {color:?} is {gap} away");
        }
    }
}

#[test]
fn should_paint_the_eyes_of_glass_as_the_text_around_it() {
    let text = Rgb(200, 10, 90);
    let drawing = Drawing::still(&ada(Finish::Glass).size(200.0));
    let eye = drawing.shapes().eyes[0].clone();
    let count = eye.len() as f64;
    let [x, y] = [0, 1].map(|axis| {
        let middle = eye.iter().map(|point| point[axis]).sum::<f64>() / count;

        (middle * 2.56) as u32
    });
    let mut painter = Painter::new().text_color(text);

    assert_eq!(painter.paint(&drawing, 256).pixel(x, y), [200, 10, 90, 255]);
    assert!(painter.set_text_color(Rgb::BLACK));
    assert_eq!(painter.paint(&drawing, 256).pixel(x, y), [0, 0, 0, 255]);
}

#[test]
fn should_move_a_picture_to_leave_a_margin() {
    for finish in Finish::ALL {
        let drawing = Drawing::still(&ada(*finish).badge(Badge::Success));
        let plain = painted(&ada(*finish).badge(Badge::Success));
        let mut painter = Painter::new().margin(0.25);
        let picture = painter.paint(&drawing, SIZE);

        assert_eq!((picture.side(), picture.margin()), (96, 16));

        let (rows, _) = picture.premultiplied().as_chunks::<{ 96 * 4 }>();
        let middle: Vec<u8> = rows[16..80].iter().flat_map(|row| &row[64..320]).copied().collect();
        let gap = furthest(&middle, plain.premultiplied());

        assert!(gap <= 2, "{finish:?} is {gap} away");
    }
}

#[test]
fn should_show_a_jump_on_the_margin() {
    let jump = Drawing::posed(&ada(Finish::Gloss), 0.0, |pose| pose.y = -30.0);
    let is_above = |picture: &Picture| (0..96).any(|x| picture.pixel(x, 8)[3] > 0);

    assert!(is_above(Painter::new().margin(0.25).paint(&jump, SIZE)));
    assert!(!is_above(Painter::new().margin(0.25).paint(&Drawing::still(&"ada".into()), SIZE)));
}

#[test]
fn should_limit_margins_and_take_those_that_make_no_sense_as_none() {
    let side = |share: f64| {
        Painter::new().margin(share).paint(&Drawing::still(&ada(Finish::Flat)), 1).side()
    };

    assert_eq!([-1.0, f64::NAN, f64::INFINITY].map(side), [1; 3]);
    assert_eq!(side(1e12), 1 + 2 * 2048);
}

#[test]
fn should_paint_from_the_smallest_size_on() {
    for finish in Finish::ALL {
        let drawing = Drawing::still(&ada(*finish).badge(Badge::Question).shadow(true));
        let mut painter = Painter::new();

        for size in [0, 1, 2, 3, 5, 8, 13] {
            assert_eq!(painter.paint(&drawing, size).side(), size.max(1));
        }
    }
}

#[test]
fn should_paint_up_to_the_largest_size() {
    let drawing = Drawing::still(&ada(Finish::Plush).badge(Badge::Dot).size(8192.0));
    let mut painter = Painter::new();
    let picture = painter.paint(&drawing, u32::MAX);

    assert_eq!(picture.side(), 8192);
    assert_eq!(picture.pixel(4096, 5600)[3], 255);
}

#[test]
fn should_paint_any_pose() {
    for finish in Finish::ALL {
        let options = ada(*finish).badge(Badge::Question).shadow(true);
        let mut painter = Painter::new();

        for channel in Channel::ALL {
            for value in [1e300, -1e300, 1e5, -40.0] {
                let drawing = Drawing::posed(&options, 0.0, |pose| pose[*channel] = value);

                assert_eq!(painter.paint(&drawing, 16).side(), 16);
            }
        }
    }
}

#[test]
fn should_paint_each_finish_in_its_own_way() {
    let pictures: HashSet<Vec<u8>> =
        Finish::ALL.iter().map(|finish| painted(&ada(*finish)).premultiplied().to_vec()).collect();

    assert_eq!(pictures.len(), Finish::ALL.len());
}

#[test]
fn should_paint_each_badge_in_its_own_way() {
    for finish in Finish::ALL {
        let pictures: HashSet<Vec<u8>> = Badge::ALL
            .iter()
            .map(|badge| painted(&ada(*finish).badge(*badge)).premultiplied().to_vec())
            .collect();

        assert_eq!(pictures.len(), Badge::ALL.len(), "{finish:?}");
    }
}

/// Some bots one after another, on the same painter.
fn walk(painter: &mut Painter) -> Vec<Vec<u8>> {
    let states = [State::Idle, State::Success, State::Sleeping];
    let drawings = Finish::ALL.iter().flat_map(|finish| {
        states.map(|state| {
            let shape = if state == State::Idle { Shape::Cat } else { Shape::Cloud };

            Drawing::still(&ada(*finish).state(state).shape(shape))
        })
    });

    drawings.map(|drawing| painter.paint(&drawing, SIZE).premultiplied().to_vec()).collect()
}

#[test]
fn should_paint_the_same_whatever_it_remembers() {
    let mut painter = Painter::new();
    let pictures = walk(&mut painter);

    assert_eq!(walk(&mut painter.clone()), pictures);
    painter.paint(&Drawing::still(&ada(Finish::Fuzz)), 200);
    assert_eq!(walk(&mut painter), pictures);
}

#[test]
fn should_paint_in_bands_what_it_paints_at_once() {
    for finish in Finish::ALL {
        let options = ada(*finish).badge(Badge::Warning).shadow(true);
        let drawing = Drawing::posed(&options, 0.0, |pose| pose.roll = 0.4);
        let whole = Painter::new().paint(&drawing, 100).clone();
        let mut painter = Painter::new();
        let bands = painter.paint_in_bands(&drawing, 100, 1300);
        let gap = furthest(whole.premultiplied(), bands.premultiplied());

        assert!(gap <= 1, "{finish:?} is {gap} away");
    }
}

#[test]
fn should_only_sweep_light_over_what_shines() {
    for finish in Finish::ALL {
        let options = ada(*finish).animate(Animate::Hover);
        let mut bot = Bot::new(options);
        let before = bot.drawing();

        bot.play(GestureSpec::new(1.0).gleams(true));
        bot.advance(0.5);

        let [before, after] =
            [before, bot.drawing()].map(|drawing| Painter::new().paint(&drawing, SIZE).clone());
        let shines = matches!(finish, Finish::Gloss | Finish::Pearl | Finish::Glass);

        assert_eq!(before != after, shines, "{finish:?}");
    }
}

#[test]
fn should_take_colours_back_to_what_they_are_without_alpha() {
    let picture = Picture {
        side: 2,
        margin: 0,
        pixels: vec![100, 50, 0, 128, 9, 9, 9, 255, 0, 0, 0, 0, 7, 0, 0, 7],
    };

    assert_eq!(picture.straight(), [199, 100, 0, 128, 9, 9, 9, 255, 0, 0, 0, 0, 255, 0, 0, 7]);
    assert_eq!(picture.pixel(1, 0), [9, 9, 9, 255]);
    assert_eq!([picture.pixel(2, 0), picture.pixel(0, 2)], [[0; 4]; 2]);
}

#[cfg(feature = "png")]
#[test]
fn should_save_pictures_that_open_as_they_were() {
    let glass = painted(&ada(Finish::Glass));

    assert_eq!(open(&glass.png()), (SIZE, glass.straight()));
    assert_eq!(open(&Picture::default().png()), (1, vec![0; 4]));
}

/// How many pixels a PNG file has on each side, and what they are without
/// being multiplied by their alpha.
#[cfg(feature = "png")]
pub(super) fn open(file: &[u8]) -> (u32, Vec<u8>) {
    let mut reader = png::Decoder::new(Cursor::new(file)).read_info().expect("a PNG");
    let mut pixels = vec![0; reader.output_buffer_size().expect("a size that makes sense")];
    let info = reader.next_frame(&mut pixels).expect("its pixels");

    assert_eq!((info.color_type, info.bit_depth), (png::ColorType::Rgba, png::BitDepth::Eight));
    (info.width, pixels)
}

#[test]
fn should_say_little_when_it_is_debugged() {
    let mut painter = Painter::new();

    walk(&mut painter);

    assert!(format!("{painter:?}").len() < 4096);
    assert!(format!("{:?}", painter.picture()).len() < 64);
}
