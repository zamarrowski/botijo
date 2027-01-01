//! Both versions have to write the same markup, number by number.

use serde_json::Value;

use super::{fixtures::fixtures, options_in};
use crate::{
    Badge, Channel, Drawing, Eyes, Finish, Options, Pose, Rgb, Shape, State, StateSpec, render,
    render::body::Dent,
};

/// Attributes whose numbers come out of sines. Those can differ in their last
/// bit from the ones of the web, and now and then that changes a rounding.
const MEASURED: [&str; 3] = [" d=", " transform=", " viewBox="];
/// They have two decimals at most.
const TOLERANCE: f64 = 0.011;

fn svg_in(entry: &Value) -> &str {
    entry["svg"].as_str().expect("an SVG")
}

/// Ids depend on every digit of a drawing. Without them, a digit that differs
/// is only that.
fn without_ids(svg: &str) -> String {
    let start = svg.find(" id=\"").expect("an id") + 5;
    let id = svg[start..].split('-').next().expect("an id with a name");

    svg.replace(id, "id")
}

/// Cuts a text where its numbers begin and end.
fn pieces_of(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let is_digit = |at: usize| matches!(bytes.get(at), Some(b'0'..=b'9' | b'.'));
    let begins = |at: usize| is_digit(at) || (bytes[at] == b'-' && is_digit(at + 1));
    let mut pieces = Vec::new();
    let mut start = 0;

    while start < text.len() {
        let is_number = begins(start);
        let is_end = |at: &usize| if is_number { !is_digit(*at) } else { begins(*at) };
        let end = (start + 1..text.len()).find(is_end).unwrap_or(text.len());

        pieces.push(&text[start..end]);
        start = end;
    }

    pieces
}

/// Whether two texts say the same, with numbers that can be a rounding apart.
fn are_alike(ours: &str, theirs: &str) -> bool {
    let [ours, theirs] = [ours, theirs].map(pieces_of);
    let number = |piece: &str| piece.parse::<f64>().ok();
    let is_near = |(ours, theirs): (&&str, &&str)| {
        let numbers = number(ours).zip(number(theirs));

        ours == theirs || numbers.is_some_and(|(ours, theirs)| (ours - theirs).abs() <= TOLERANCE)
    };

    ours.len() == theirs.len() && ours.iter().zip(&theirs).all(is_near)
}

/// Fails with the first place where two drawings differ.
#[track_caller]
fn assert_same_markup(ours: &str, theirs: &str, what: &str) {
    let [ours, theirs] = [ours, theirs].map(without_ids);
    // Each value goes between quotes, after its name.
    let [ours, theirs] = [&ours, &theirs].map(|svg| svg.split('"').collect::<Vec<_>>());
    let mut name = "";

    for (our, their) in ours.iter().zip(&theirs) {
        let is_measured = MEASURED.iter().any(|measured| name.ends_with(measured));

        if our != their && !(is_measured && are_alike(our, their)) {
            let same = our.chars().zip(their.chars()).take_while(|(our, their)| our == their);
            let first = same.count().saturating_sub(20);
            let [our, their] =
                [our, their].map(|text| text.chars().skip(first).take(50).collect::<String>());

            panic!("{what}\n in {name}\n  ours: {our}\ntheirs: {their}");
        }

        name = our;
    }

    assert_eq!(ours.len(), theirs.len(), "{what}");
}

#[test]
fn should_write_the_same_svg() {
    for entry in fixtures("svgs") {
        assert_same_markup(
            &render(&options_in(&entry)),
            svg_in(&entry),
            &entry["options"].to_string(),
        );
    }
}

/// With its ids, which are a hash of the rest. Here they all are the same, but
/// on another machine a rounding could change in one of them.
#[test]
fn should_write_almost_every_svg_byte_for_byte() {
    let entries = fixtures("svgs");
    let others: Vec<String> = entries
        .iter()
        .filter(|entry| render(&options_in(entry)) != svg_in(entry))
        .map(|entry| entry["options"].to_string())
        .collect();

    assert!(others.len() <= 1, "{} of {} differ: {others:#?}", others.len(), entries.len());
}

/// A state of our own, as `scripts/rust/fixtures.ts` defines it.
#[test]
fn should_write_the_same_svg_of_a_state_that_is_not_built_in() {
    let focused = StateSpec::from(State::Working)
        .tint(Rgb::hex(0x7c_5c_ff), 0.4)
        .pose([(Channel::Open, 0.4), (Channel::Tilt, -4.0), (Channel::Grow, 1.3)])
        .eyes(Eyes::Big)
        .badge(Badge::Info)
        .motion(|pose, beat| pose.yaw = (beat.time * 2.0 + beat.phase).sin() * 0.4);
    let options = Options::new("ada").state(focused);

    for entry in fixtures("focused") {
        assert_same_markup(&render(&options), svg_in(&entry), "focused");
    }
}

/// A bot with a sign that turns, tips over or melts more than in any picture of
/// the web, as those that are alive do.
struct Move {
    finish: Finish,
    pose: &'static [(Channel, f64)],
    /// What the web calls it, which is a hash of the whole drawing.
    id: &'static str,
    view_box: &'static str,
}

const MOVES: [Move; 4] = [
    Move {
        finish: Finish::Gloss,
        pose: &[
            (Channel::X, 24.0),
            (Channel::Y, -22.0),
            (Channel::Squash, -0.2),
            (Channel::Glow, 0.7),
            (Channel::Yaw, 0.9),
        ],
        id: "b46wm06",
        view_box: "-19.89 -68.53 169 169",
    },
    Move {
        finish: Finish::Plush,
        pose: &[
            (Channel::Yaw, 1.3),
            (Channel::Pitch, -0.9),
            (Channel::Roll, 0.7),
            (Channel::Squash, 0.2),
        ],
        id: "bq0fsm4",
        view_box: "-27.9 -26.05 133 133",
    },
    Move {
        finish: Finish::Crochet,
        pose: &[
            (Channel::Yaw, -1.1),
            (Channel::Pitch, 0.8),
            (Channel::Roll, -0.4),
            (Channel::Melt, 0.5),
            (Channel::Sag, 0.4),
        ],
        id: "by016ev",
        view_box: "-19.62 -25.99 126 126",
    },
    Move {
        finish: Finish::Fuzz,
        pose: &[
            (Channel::Yaw, 1.3),
            (Channel::Pitch, -0.9),
            (Channel::Roll, 2.5),
            (Channel::Ripple, 0.6),
        ],
        id: "bch5vm2",
        view_box: "-18.9 -28.81 129 129",
    },
];

#[test]
fn should_write_the_same_svg_in_the_middle_of_a_move() {
    for Move { finish, pose: change, id, view_box } in MOVES {
        let options = Options::new("ada").shape(Shape::Cat).finish(finish).badge(Badge::Question);
        let mut drawing = Drawing::posed(&options, 2.0, |pose| {
            *pose = Pose::default();

            for (channel, value) in change {
                pose[*channel] = *value;
            }
        });

        drawing.moment.dent = Dent { angle: 0.8, depth: 5.0 };
        drawing.moment.lag = [1.5, -0.8];
        drawing.moment.gleam = 0.5;

        let svg = drawing.svg();

        assert!(svg.contains(&format!(" viewBox=\"{view_box}\"")), "{finish}: {}", &svg[..120]);
        assert!(svg.contains(&format!(" id=\"{id}-b\"")), "{finish}: {}", &svg[..320]);
    }
}
