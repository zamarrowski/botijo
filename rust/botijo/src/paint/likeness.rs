//! Pictures have to look like those of the web version. The ones in
//! `tests/fixtures/pictures` are its SVG, for bots that live but do not move,
//! as [resvg](https://github.com/linebender/resvg) paints it.

use std::fs;

use super::{Painter, tests::open};
use crate::{Animate, Badge, BadgeCorner, Bot, Drawing, Finish, GestureSpec, Options};

const SIDE: usize = 64;
/// Pixels along each side of the squares that are compared. No two programs
/// paint an edge or a hair in the same way, but on a few pixels together they
/// have to agree.
const SQUARE: usize = 4;

/// How far a picture can be from its reference, from 0 to 255: on average, and
/// in the square where they are the furthest. There is just enough room for
/// what resvg rounds, so nothing can be missing.
type Room = [f32; 2];

fn bot(name: &str, finish: Finish) -> Options {
    Options::new(name).finish(finish)
}

/// A bot with some light inside.
fn glowing(options: &Options) -> Drawing {
    Drawing::posed(options, 0.0, |pose| pose.glow = 0.6)
}

/// A bot in the middle of a sweep of light.
fn gleaming(options: Options) -> Drawing {
    let mut bot = Bot::new(options.animate(Animate::Hover));

    bot.play(GestureSpec::new(1.0).gleams(true));
    bot.advance(0.5);
    bot.drawing()
}

/// One bot of each finish, as it comes.
fn plain() -> Vec<(&'static str, Drawing, Room)> {
    [
        ("gloss", bot("ada", Finish::Gloss), [0.4, 6.0]),
        ("matte", bot("kiko", Finish::Matte), [0.4, 6.0]),
        ("pearl", bot("linus", Finish::Pearl), [0.5, 8.0]),
        ("glass", bot("grace", Finish::Glass), [0.6, 6.0]),
        ("flat", bot("marta", Finish::Flat), [0.3, 6.0]),
        ("line", bot("zoë", Finish::Line), [0.8, 10.0]),
        ("plush", bot("ada", Finish::Plush), [2.0, 15.0]),
        ("crochet", bot("kiko", Finish::Crochet), [0.9, 9.5]),
        ("fuzz", bot("linus", Finish::Fuzz), [2.4, 16.0]),
    ]
    .map(|(name, options, room)| (name, Drawing::still(&options), room))
    .into()
}

/// What a bot can have on top of that.
fn dressed() -> Vec<(&'static str, Drawing, Room)> {
    let gloss = bot("marta", Finish::Gloss).badge(Badge::Success).shadow(true);
    let line = bot("grace", Finish::Line).badge(Badge::Dot).badge_color([124, 58, 237]);
    let plush = bot("linus", Finish::Plush).badge(Badge::Question);
    let crochet = bot("zoë", Finish::Crochet).badge(Badge::Warning);
    let fuzz = bot("grace", Finish::Fuzz).badge(Badge::Dot);
    let mut dressed: Vec<(&str, Drawing, Room)> = [
        ("gloss-sign", gloss, [0.4, 10.0]),
        ("line-dot", line, [0.45, 9.0]),
        ("plush-sign", plush.badge_corner(BadgeCorner::BottomRight), [2.8, 29.0]),
        ("crochet-sign", crochet.badge_corner(BadgeCorner::TopLeft), [0.95, 10.5]),
        ("fuzz-dot", fuzz.badge_corner(BadgeCorner::BottomLeft), [3.5, 46.0]),
        ("small-gloss", bot("zoë", Finish::Gloss).badge(Badge::Error).size(24.0), [0.5, 8.0]),
        ("small-plush", bot("marta", Finish::Plush).badge(Badge::Info).size(24.0), [2.1, 23.0]),
    ]
    .map(|(name, options, room)| (name, Drawing::still(&options), room))
    .into();

    dressed.extend([
        ("gleam", gleaming(bot("zoë", Finish::Gloss)), [0.45, 6.0]),
        ("glow", glowing(&bot("grace", Finish::Gloss)), [0.45, 7.0]),
        ("crochet-glow", glowing(&bot("kiko", Finish::Crochet)), [0.85, 8.0]),
    ]);
    dressed
}

fn premultiplied(mut pixels: Vec<u8>) -> Vec<u8> {
    for [red, green, blue, alpha] in pixels.as_chunks_mut().0 {
        for channel in [red, green, blue] {
            *channel = (f32::from(*channel) * f32::from(*alpha) / 255.0).round() as u8;
        }
    }

    pixels
}

/// The mean of red, green, blue and alpha in each square of a picture.
fn squares(pixels: &[u8]) -> Vec<f32> {
    let along = SIDE / SQUARE;
    let mut means = vec![0.0; along * along * 4];

    for (index, value) in pixels.iter().enumerate() {
        let (x, y) = (index / 4 % SIDE / SQUARE, index / 4 / SIDE / SQUARE);

        means[(y * along + x) * 4 + index % 4] += f32::from(*value) / (SQUARE * SQUARE) as f32;
    }

    means
}

/// How far some pixels are from others: on average, and at most.
fn distance(ours: &[u8], theirs: &[u8]) -> Room {
    let (ours, theirs) = (squares(ours), squares(theirs));
    let gaps = ours.iter().zip(&theirs).map(|(ours, theirs)| (ours - theirs).abs());

    [gaps.clone().sum::<f32>() / ours.len() as f32, gaps.fold(0.0, f32::max)]
}

#[track_caller]
fn assert_likeness(references: Vec<(&str, Drawing, Room)>) {
    let mut painter = Painter::new();
    let strangers: Vec<String> = references
        .into_iter()
        .filter_map(|(name, drawing, room)| {
            let path = format!("{}/tests/fixtures/pictures/{name}.png", env!("CARGO_MANIFEST_DIR"));
            let (_, theirs) = open(&fs::read(path).expect("a picture"));
            let ours = painter.paint(&drawing, SIDE as u32).premultiplied();
            let [mean, most] = distance(ours, &premultiplied(theirs));

            (mean > room[0] || most > room[1])
                .then(|| format!("{name} is {mean:.2} away, and {most:.1} at most"))
        })
        .collect();

    assert!(strangers.is_empty(), "{}", strangers.join("\n"));
}

#[test]
fn should_paint_each_finish_as_the_web_version_does() {
    assert_likeness(plain());
}

#[test]
fn should_paint_badges_lights_and_small_bots_as_the_web_version_does() {
    assert_likeness(dressed());
}
