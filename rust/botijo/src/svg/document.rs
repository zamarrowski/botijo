use std::{fmt::Write, iter};

use super::{
    frame::still_frame,
    nodes::{Frame, PLACEHOLDER, Value, attrs, print, tag, value_in},
    scene::scene_markup,
};
use crate::{
    core::{
        geometry::{Point, is_sound, round},
        hash::{base36, hash},
    },
    drawing::{Drawing, OUTLINE, quads},
    options::Options,
    render::{
        finishes::Finish,
        fur::{FLUFF, SWING},
        rig::Rig,
        view_box::box_for,
    },
};

/// How far what a body is made of sticks out of its edge. A marker on a sharp
/// corner can point sideways as well as outwards.
const fn margin_of(finish: Finish) -> f64 {
    match finish {
        Finish::Line => OUTLINE / 2.0,
        Finish::Plush => FLUFF + SWING,
        Finish::Crochet => 1.0,
        Finish::Fuzz => 6.0,
        _ => 0.0,
    }
}

/// How far a part is moved by a transform such as `translate(2 -3.5)`.
fn move_of(frame: &Frame, part: &str) -> Point {
    let transform = frame.get(part).and_then(|attrs| value_in(attrs, "transform"));
    let Some(Value::Text(text)) = transform else { return [0.0; 2] };
    let mut numbers = text
        .split(|char: char| !matches!(char, '0'..='9' | '.' | '-'))
        .filter_map(|number| number.parse().ok());

    [0, 1].map(|_| numbers.next().unwrap_or(0.0))
}

/// Where a body and its badge are, one coordinate after another, as they need
/// room in the picture. `spots` are the points of its outline.
pub(crate) fn coordinates_of(
    frame: &Frame,
    rig: &Rig,
    spots: impl IntoIterator<Item = Point>,
) -> Vec<f64> {
    let [right, down] = move_of(frame, "bot");
    let mut coordinates: Vec<f64> =
        spots.into_iter().flat_map(|[x, y]| [x + right, y + down]).collect();

    if let Some(pin) = &rig.badge {
        let [x, y] = move_of(frame, "badge");
        let reach = pin.reach();

        coordinates.extend([
            x - reach + right,
            y - reach + down,
            x + reach + right,
            y + reach + down,
        ]);
    }

    coordinates
}

/// The points that the path of an outline goes through, as they are written.
/// Only the first one that bends it is there too.
fn written_points(outline: &[Point]) -> impl Iterator<Item = Point> {
    let bend = outline.first().copied();

    quads(outline)
        .into_iter()
        .flat_map(move |(start, curves)| {
            iter::once(start).chain(bend).chain(curves.map(|[_, end]| end))
        })
        .map(|point| point.map(round))
}

/// Gives a drawing ids of its own, which begin with a letter. They are a hash
/// of the drawing itself: two bots can only share an id when they are
/// identical, so gradients never leak from one to another.
pub(crate) fn signed(markup: &str, letter: char) -> String {
    markup.replace(PLACEHOLDER, &format!("{letter}{}", base36(hash(markup))))
}

/// What is inside of the SVG of a drawing, which is yet to be [`signed`], and
/// where everything in it is.
pub(crate) fn still_image(drawing: &Drawing) -> (String, Vec<f64>) {
    let frame = still_frame(drawing);
    let spots = written_points(frame.outline("skin"));
    let coordinates = coordinates_of(&frame, &drawing.rig, spots);

    (scene_markup(&drawing.rig, &frame), coordinates)
}

/// A file of its own, with room for all the coordinates of its body. Without a
/// size that makes sense, it takes all the room there is.
pub(crate) fn svg_markup(
    drawing: &Drawing,
    markup: &str,
    coordinates: impl IntoIterator<Item = f64>,
) -> String {
    let label = drawing.label.as_ref().filter(|label| !label.is_empty());
    let size = Some(drawing.size).filter(|size| is_sound(*size) && *size >= 0.0);
    let view_box = box_for(coordinates, margin_of(drawing.rig.finish)).map(print).join(" ");
    let attrs = attrs![
        "xmlns" => "http://www.w3.org/2000/svg",
        "viewBox" => view_box,
        "width" => size,
        "height" => size,
        "overflow" => "visible",
        "role" => label.map(|_| "img"),
        "aria-label" => label.cloned(),
        "aria-hidden" => label.is_none().then_some("true"),
    ];

    tag("svg", &attrs, markup)
}

impl Drawing {
    /// The drawing as an SVG file, for a page, a template or a plain `<img>`.
    /// It grows to fit a bot that jumps or that wears something in its corner.
    ///
    /// Two drawings in the same page never mix up their colours: their ids
    /// depend on everything that they show.
    ///
    /// ```
    /// use botijo::{Bot, Gesture, Options};
    ///
    /// let mut bot = Bot::new(Options::new("ada"));
    ///
    /// bot.play(Gesture::Hop);
    /// bot.advance(0.3);
    ///
    /// let svg = bot.drawing().svg();
    /// # assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    /// ```
    pub fn svg(&self) -> String {
        let (markup, coordinates) = still_image(self);

        svg_markup(self, &signed(&markup, 'b'), coordinates)
    }
}

/// Draws a bot as an SVG file, in the pose that best sums up its state. It is
/// the same file that `renderBotijo` writes on the web.
///
/// ```
/// use botijo::{Finish, Options, State, render};
///
/// let svg = render(&Options::new("ada").state(State::Success).finish(Finish::Plush));
/// # assert!(svg.starts_with("<svg"));
/// ```
pub fn render(options: &Options) -> String {
    Drawing::still(options).svg()
}

/// The same drawing as [`render`], ready for the `src` of an image or for the
/// `url()` of a style.
///
/// ```
/// use botijo::{Options, data_uri};
///
/// let image = format!("<img src=\"{}\" alt=\"Ada\">", data_uri(&Options::new("ada")));
/// # assert!(image.starts_with("<img src=\"data:image/svg+xml,%3Csvg%20"));
/// ```
pub fn data_uri(options: &Options) -> String {
    let svg = render(options);
    let mut uri = String::with_capacity(svg.len() * 3 / 2);

    uri.push_str("data:image/svg+xml,");

    for byte in svg.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' => uri.push(char::from(byte)),
            b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' => {
                uri.push(char::from(byte));
            }
            _ => {
                let _ = write!(uri, "%{byte:02X}");
            }
        }
    }

    uri
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        core::shapes::Shape,
        engine::Bot,
        motion::{
            gestures::Gesture,
            pose::{Channel, Pose},
            states::State,
        },
        render::badge::Badge,
    };

    fn attr_of<'a>(svg: &'a str, name: &str) -> Option<&'a str> {
        let tag = &svg[..svg.find('>')?];

        tag.split_once(&format!(" {name}=\""))?.1.split('"').next()
    }

    /// Left, top, right and bottom.
    fn box_of(svg: &str) -> [f64; 4] {
        let view_box = attr_of(svg, "viewBox").expect("a box");
        let mut numbers = view_box.split(' ').map(|number| number.parse().expect("a number"));
        let [x, y, width, height]: [f64; 4] = [0; 4].map(|_| numbers.next().expect("four of them"));

        [x, y, x + width, y + height]
    }

    fn id_of(svg: &str) -> &str {
        let (_, rest) = svg.split_once(" id=\"").expect("an id");

        rest.split('-').next().expect("how it begins")
    }

    /// A bot that hops, as time goes by.
    fn live(options: Options) -> impl Iterator<Item = Drawing> {
        let mut bot = Bot::new(options);

        bot.play(Gesture::Hop);
        iter::repeat_with(move || {
            bot.advance(1.0 / 60.0);
            bot.drawing()
        })
    }

    #[test]
    fn should_keep_the_usual_box_while_everything_fits() {
        assert_eq!(attr_of(&render(&Options::new("ada")), "viewBox"), Some("0 0 100 100"));
    }

    /// As the web does, where the first point that bends an outline counts too.
    #[test]
    fn should_grow_to_the_side_a_bot_goes() {
        let options = Options::new("ada").shape(Shape::Circle).finish(Finish::Flat);
        let drawing =
            Drawing::posed(&options, 0.0, |pose| *pose = Pose { x: 24.0, ..Pose::default() });

        assert_eq!(attr_of(&drawing.svg(), "viewBox"), Some("0 -7 114 114"));
    }

    #[test]
    fn should_grow_to_fit_a_bot_that_jumps() {
        let options = Options::new("ada").finish(Finish::Plush).badge(Badge::Warning);
        let mut highest = f64::INFINITY;

        for drawing in live(options).take(60) {
            let [left, top, right, bottom] = box_of(&drawing.svg());

            for [x, y] in drawing.shapes().body {
                let margin = margin_of(Finish::Plush) - 0.01;

                assert!(left <= x - margin && x + margin <= right);
                assert!(top <= y - margin && y + margin <= bottom);
            }

            highest = highest.min(top);
        }

        assert!(highest < -10.0);
    }

    #[test]
    fn should_keep_the_light_that_sweeps_over_a_living_bot() {
        let options = Options::new("ada").state(State::Success);
        let has_gleam = |svg: &str| svg.contains("data-b=\"gleam\"");

        assert!(!has_gleam(&render(&options)));
        assert!(live(options).take(240).any(|drawing| has_gleam(&drawing.svg())));
    }

    #[test]
    fn should_say_its_label_only_if_it_has_one() {
        let named = render(&Options::new("ada").label("Ada & \"co\""));
        let unnamed = render(&Options::new("ada").label(""));

        assert_eq!(attr_of(&named, "role"), Some("img"));
        assert_eq!(attr_of(&named, "aria-label"), Some("Ada &amp; &quot;co&quot;"));
        assert_eq!(attr_of(&named, "aria-hidden"), None);
        assert_eq!(attr_of(&unnamed, "aria-label"), None);
        assert_eq!(attr_of(&unnamed, "aria-hidden"), Some("true"));
    }

    #[test]
    fn should_only_share_an_id_between_drawings_that_are_the_same() {
        let [ada, again, tired] = [State::Idle, State::Idle, State::Sleeping]
            .map(|state| render(&Options::new("ada").state(state)));

        assert_eq!(id_of(&ada), id_of(&again));
        assert_ne!(id_of(&ada), id_of(&tired));
        assert!(!ada.contains(PLACEHOLDER));
    }

    #[test]
    fn should_take_all_the_room_without_a_size_that_makes_sense() {
        let width_at = |size: f64| {
            attr_of(&render(&Options::new("ada").size(size)), "width").map(str::to_owned)
        };

        assert_eq!(width_at(24.5).as_deref(), Some("24.5"));
        assert_eq!([f64::NAN, f64::INFINITY, -3.0].map(width_at), [const { None }; 3]);
    }

    #[test]
    fn should_write_an_address_that_says_the_same() {
        let options = Options::new("ada").label("Ñandú 🤖 100%");
        let uri = data_uri(&options);
        let mut bytes = uri.strip_prefix("data:image/svg+xml,").expect("a prefix").bytes();
        let mut svg = Vec::new();

        while let Some(byte) = bytes.next() {
            assert!(!b"<>\"# ".contains(&byte));

            svg.push(if byte == b'%' {
                let digits = [bytes.next(), bytes.next()].map(|digit| digit.expect("two digits"));
                let digits = str::from_utf8(&digits).expect("plain letters");

                u8::from_str_radix(digits, 16).expect("a number")
            } else {
                byte
            });
        }

        assert_eq!(String::from_utf8(svg).expect("a text"), render(&options));
    }

    #[test]
    fn should_draw_any_pose_however_odd() {
        for finish in Finish::ALL.iter().copied() {
            let options = Options::new("ada").shape(Shape::Star).finish(finish);

            for (channel, value) in Channel::ALL
                .iter()
                .flat_map(|channel| [-9e8, -4.0, 4.0, 9e8].map(|value| (*channel, value)))
            {
                let svg = Drawing::posed(&options, 0.0, |pose| pose[channel] = value).svg();
                let svg = svg.replace(id_of(&svg), "");

                assert!(!svg.contains("NaN") && !svg.contains("inf"), "{finish:?} {channel:?}");
                assert!(svg.len() < 40_000, "{finish:?} {channel:?} {value}: {}", svg.len());
            }
        }
    }
}
