use std::str::FromStr;

use super::escape::{escape, unescape};
use crate::{
    core::{
        color::Rgb,
        geometry::{Point, clamp},
        shapes::Shape,
        traits::traits_of,
    },
    motion::states::State,
    options::{Animate, Options},
};

/// What turns something on. Its name alone is enough.
const ON: [&str; 5] = ["", "1", "true", "on", "yes"];
const LONGEST_NAME: usize = 1024;
const LONGEST_VALUE: usize = 200;
const BIGGEST: f64 = 4096.0;
const FASTEST: f64 = 100.0;
/// What a browser does not escape in a path.
const KEPT: &[u8] = b"!$%&'()*+,-.:;=@[]_|~";

/// The start of a text, as long as the web counts it: most emojis are two.
fn cut(text: &str, most: usize) -> &str {
    let mut length = 0;
    let end = text.char_indices().find(|(_, char)| {
        length += char.len_utf16();
        length > most
    });

    end.map_or(text, |(at, _)| &text[..at])
}

/// A part of a path in plain text. One that is badly written stays as browsers
/// send it.
fn plain(part: &str) -> String {
    let (bytes, is_right) = unescape(part);

    String::from_utf8(bytes).ok().filter(|_| is_right).unwrap_or_else(|| escape(part, KEPT))
}

/// Reads the number that a text begins with, as the web does: `64px` is 64.
fn number_in(text: &str) -> Option<f64> {
    let text = text.trim_start();
    let far = ["Infinity", "+Infinity", "-Infinity"];

    if let Some(far) = far.iter().find(|far| text.starts_with(**far)) {
        return far.parse().ok();
    }

    let is_digit = |char| matches!(char, '0'..='9' | '.' | 'e' | 'E' | '+' | '-');
    let end = text.find(|char| !is_digit(char)).unwrap_or(text.len());

    (1..=end).rev().find_map(|end| text[..end].parse().ok())
}

/// A colour by its name or its digits. A `#` would end the address, so they can
/// go without it.
fn tint_of(text: &str) -> Option<Rgb> {
    text.parse().or_else(|_| format!("#{text}").parse()).ok()
}

/// What XML cannot hold, not even escaped, is left out.
fn is_writable(char: char) -> bool {
    matches!(char, '\t' | '\n' | '\r' | ' '..='\u{FFFD}' | '\u{10000}'..)
}

/// The query of an address. The first value of a param is the one that counts.
struct Params<'a>(&'a str);

impl Params<'_> {
    fn text(&self, key: &str) -> Option<String> {
        let read = |text: &str| {
            let (bytes, _) = unescape(&text.replace('+', " "));

            String::from_utf8_lossy(&bytes).into_owned()
        };

        self.0
            .split('&')
            .map(|pair| pair.split_once('=').unwrap_or((pair, "")))
            .find(|(name, _)| read(name) == key)
            .map(|(_, value)| cut(&read(value), LONGEST_VALUE).to_owned())
    }

    /// One of the values of a list, if it is there.
    fn one<T: FromStr>(&self, key: &str) -> Option<T> {
        self.text(key)?.parse().ok()
    }

    fn is_on(&self, key: &str) -> bool {
        self.text(key).is_some_and(|text| ON.contains(&text.to_ascii_lowercase().as_str()))
    }

    fn number(&self, key: &str, low: f64, high: f64) -> Option<f64> {
        self.text(key).and_then(|text| number_in(&text)).map(|number| clamp(number, low, high))
    }

    /// One colour or two. Whoever does not know a colour has its own.
    fn colors(&self, key: &str, own: impl Fn() -> Rgb) -> Option<[Rgb; 2]> {
        let text = self.text(key)?;
        let mut tints = text.split(',').map(str::trim).filter(|tint| !tint.is_empty()).map(tint_of);
        let light = tints.next()?;
        let shade = tints.next().unwrap_or(light);

        (light.is_some() || shade.is_some())
            .then(|| [light, shade].map(|tint| tint.unwrap_or_else(&own)))
    }

    fn spot(&self, key: &str) -> Option<Point> {
        let text = self.text(key)?;
        let mut axes = text.split(',').map(number_in);
        let spot = [axes.next()??, axes.next()??];

        (spot[0] + spot[1]).is_finite().then_some(spot)
    }

    fn label(&self, key: &str) -> Option<String> {
        let label: String = self.text(key)?.chars().filter(|char| is_writable(*char)).collect();

        (!label.is_empty()).then_some(label)
    }
}

/// The last part of a path, with or without `.svg`. Any text is a name.
fn name_in(path: &str) -> String {
    let mut parts = Vec::new();

    for part in path.split(['/', '\\']) {
        match part.to_ascii_lowercase().replace("%2e", ".").as_str() {
            "." => {}
            ".." => drop(parts.pop()),
            _ => parts.push(part),
        }
    }

    let name = plain(parts.into_iter().rfind(|part| !part.is_empty()).unwrap_or_default());
    let end = name.len().saturating_sub(".svg".len());
    let is_file = name.get(end..).is_some_and(|end| end.eq_ignore_ascii_case(".svg"));

    cut(if is_file { &name[..end] } else { &name }, LONGEST_NAME).to_owned()
}

fn is_scheme(text: &str) -> bool {
    !text.is_empty()
        && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"+-.".contains(&byte))
}

/// The path and the query of an address, without where its server is.
fn split(address: &str) -> (&str, &str) {
    let address = address.split_once('#').map_or(address, |(address, _)| address);
    let (path, query) = address.split_once('?').unwrap_or((address, ""));
    let path = match path.split_once("://") {
        Some((scheme, rest)) if is_scheme(scheme) => {
            rest.split_once('/').map_or("", |(_, path)| path)
        }
        _ => path,
    };

    (path, query)
}

/// Reads the options of a bot from its address: a whole URL, its path with its
/// query or only the query, with its `?`. What it does not know, it ignores, so
/// an image never breaks.
///
/// Unlike any other bot, it holds still unless the address says `animate`.
///
/// ```
/// use botijo::{Animate, Options, State, server::options_in};
///
/// let ada = options_in("https://me.dev/bots/ada?state=love&size=96");
///
/// assert_eq!(ada, Options::new("ada").state(State::Love).size(96.0).animate(Animate::Never));
/// ```
pub fn options_in(address: &str) -> Options {
    let (path, query) = split(address.trim());
    let params = Params(query);
    let usual = Options::new(name_in(path));

    Options {
        state: params.one("state").unwrap_or(State::Idle).into(),
        shape: params.one::<Shape>("shape").map(Into::into),
        color: params.colors("color", || traits_of(&usual.name).color.rgb()),
        eyes: params.one("eyes"),
        finish: params.one("finish").unwrap_or_default(),
        badge: params.one("badge"),
        badge_corner: params.one("badgeCorner").unwrap_or_default(),
        badge_color: params.text("badgeColor").and_then(|color| tint_of(&color)),
        shadow: params.is_on("shadow"),
        size: params.number("size", 1.0, BIGGEST).unwrap_or(usual.size),
        animate: if params.is_on("animate") { Animate::Always } else { Animate::Never },
        look_at: params.spot("lookAt"),
        level: params.number("level", 0.0, 1.0),
        speed: params.number("speed", 0.0, FASTEST).unwrap_or(usual.speed),
        label: params.label("label"),
        ..usual
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Badge, BadgeCorner, Color, Eyes, Finish};

    fn still(name: &str) -> Options {
        Options::new(name).animate(Animate::Never)
    }

    #[track_caller]
    fn assert_name(address: &str, name: &str) {
        assert_eq!(options_in(address).name, name, "{address}");
    }

    #[test]
    fn should_take_the_end_of_the_path_as_the_name() {
        for address in [
            "ada",
            "/ada",
            "/botijo/ada",
            "/api/v1/botijo/ada/",
            "/botijo/ada.svg",
            "/botijo/ada.SVG?state=happy",
            "/botijo/bob/../ada#top",
            "/botijo/ada/./%2E/",
            r"\botijo\ada\",
            "https://me.dev/ada?label=https://bob.dev/bob",
            "/https://ada",
        ] {
            assert_name(address, "ada");
        }
    }

    #[test]
    fn should_take_any_text_as_a_name() {
        assert_name("/botijo/Ada%20Lovelace", "Ada Lovelace");
        assert_name("/botijo/Ada+Lovelace", "Ada+Lovelace");
        assert_name("/botijo/José", "José");
        assert_name("/botijo/🦊", "🦊");
        assert_name("/botijo/ada@lovelace.dev", "ada@lovelace.dev");
        assert_name("/botijo/a%2Fb", "a/b");
        assert_name("/botijo/ada.svg.svg", "ada.svg");
        assert_name("/", "");
        assert_name("", "");
        assert_name("?state=love", "");
        assert_name("https://me.dev", "");
        assert_name("/botijo/..", "");
    }

    #[test]
    fn should_survive_a_name_that_is_badly_written() {
        assert_name("/botijo/100%", "100%");
        assert_name("/botijo/a%20b%", "a%20b%");
        assert_name("/botijo/%E0%A4%A", "%E0%A4%A");
        assert_name("/botijo/%+1%-1%", "%+1%-1%");
        assert_name("/botijo/<José 100%>", "%3CJos%C3%A9%20100%%3E");
        assert_name(&format!("/botijo/{}", "a".repeat(9000)), &"a".repeat(1024));
        assert_name(&format!("/{}🦊", "a".repeat(1023)), &"a".repeat(1023));
    }

    #[test]
    fn should_read_every_option_by_its_name() {
        let address = "/ada?state=happy&shape=cat&color=sky&eyes=big&finish=pearl&badge=dot\
                       &badgeCorner=top-left&badgeColor=rose&shadow&size=96&animate&speed=1.5\
                       &level=.4&lookAt=10,-20&label=Ada+L%C3%B3pez";
        let ada = Options::new("ada")
            .state(State::Happy)
            .shape(Shape::Cat)
            .color(Color::Sky)
            .eyes(Eyes::Big)
            .finish(Finish::Pearl)
            .badge(Badge::Dot)
            .badge_corner(BadgeCorner::TopLeft)
            .badge_color(Color::Rose)
            .shadow(true)
            .size(96.0)
            .speed(1.5)
            .level(0.4)
            .look_at([10.0, -20.0])
            .label("Ada López");

        assert_eq!(options_in(address), ada);
    }

    #[test]
    fn should_ignore_what_it_does_not_know() {
        for query in [
            "",
            "&&=&",
            "follow&interactive&animate=hover",
            "state=bored&shape=cone&color=beige&eyes=nose&finish=wood&badge=hat&size=huge",
            "State=love&state=Love&shape=__proto__&badgeCorner=middle&badgeColor=",
            "speed=&level=loud&lookAt=here&label=&shadow=no",
        ] {
            assert_eq!(options_in(&format!("/ada?{query}")), still("ada"), "{query}");
        }
    }

    #[test]
    fn should_listen_to_the_first_value_of_a_param() {
        assert_eq!(options_in("/ada?state=love&state=sad"), still("ada").state(State::Love));
        assert_eq!(options_in("/ada?state=&state=sad"), still("ada"));
        assert_eq!(options_in("/ada?st%61te=s%61d"), still("ada").state(State::Sad));
    }

    #[test]
    fn should_take_colours_with_or_without_a_hash_one_or_two() {
        let [orange, sky, rose] = [Rgb::hex(0xff_8800), Color::Sky.rgb(), Color::Rose.rgb()];
        let own = traits_of("ada").color.rgb();

        for (text, color) in [
            ("sky", Some([sky, sky])),
            ("ff8800", Some([orange, orange])),
            ("F80", Some([orange, orange])),
            ("%23ff8800", Some([orange, orange])),
            ("sky,ff8800", Some([sky, orange])),
            ("sky,+rose", Some([sky, rose])),
            ("sky,,rose,lime", Some([sky, rose])),
            ("sky,", Some([sky, sky])),
            ("sky,beige", Some([sky, own])),
            ("beige,sky", Some([own, sky])),
            ("beige,wood", None),
            (",", None),
            ("", None),
        ] {
            assert_eq!(options_in(&format!("/ada?color={text}")).color, color, "{text}");
        }
    }

    #[test]
    fn should_understand_every_way_of_turning_something_on() {
        for query in ["shadow", "shadow=", "shadow=1", "shadow=TRUE", "shadow=on", "shadow=Yes"] {
            assert!(options_in(&format!("/ada?{query}")).shadow, "{query}");
        }
        for query in ["", "shadow=0", "shadow=false", "shadow=off", "shadow=maybe"] {
            assert!(!options_in(&format!("/ada?{query}")).shadow, "{query}");
        }
    }

    #[test]
    fn should_keep_numbers_within_reason() {
        for (text, size) in [
            ("1e99", 4096.0),
            ("1e999", 4096.0),
            ("Infinity", 4096.0),
            ("-Infinity", 1.0),
            ("-3", 1.0),
            ("64px", 64.0),
            ("+20+30", 20.0),
            ("%2B20", 20.0),
            ("1e1e1", 10.0),
            ("2.5.5", 2.5),
            ("3e", 3.0),
            ("big", 64.0),
            ("NaN", 64.0),
            ("inf", 64.0),
            ("-.", 64.0),
        ] {
            assert_eq!(options_in(&format!("/ada?size={text}")).size, size, "{text}");
        }

        let ada = options_in("/ada?speed=-4&level=80");

        assert_eq!((ada.speed, ada.level), (0.0, Some(1.0)));
        assert_eq!(options_in("/ada?speed=1e9").speed, 100.0);
    }

    #[test]
    fn should_ignore_a_place_that_is_nowhere() {
        for place in ["", "3", "3,", "a,b", "NaN,3", "1e999,3", "3 4"] {
            assert_eq!(options_in(&format!("/ada?lookAt={place}")).look_at, None, "{place}");
        }

        assert_eq!(options_in("/ada?lookAt=3,4,a").look_at, Some([3.0, 4.0]));
    }

    #[test]
    fn should_only_keep_the_part_of_a_label_that_can_be_written() {
        let long = "a".repeat(199);

        for (text, label) in [
            ("A%00d%07a%1B%EF%BF%BF", "Ada"),
            (&"a".repeat(500), &"a".repeat(200)),
            (&format!("{long}🦊"), &long),
            ("%FF", "\u{FFFD}"),
            ("100%", "100%"),
        ] {
            assert_eq!(options_in(&format!("/ada?label={text}")).label.as_deref(), Some(label));
        }
    }
}
