use super::escape::escape;
use crate::{
    core::{color::Rgb, colors::Color},
    look::level_of,
    motion::states::State,
    options::{Animate, Options, Silhouette},
};

/// Everything else is escaped, since it would end the address or break the
/// Markdown or the HTML around it.
const KEPT: &[u8] = b"-_.~";

/// Names that an address would lose or change if they went as they are.
fn is_slippery(name: &str) -> bool {
    matches!(name, "" | "." | "..") || name.to_ascii_lowercase().ends_with(".svg")
}

/// Short even when it is huge or tiny, since nobody reads a value to the end if
/// it is too long. Zero has no sign.
fn number_of(value: f64) -> Option<String> {
    let text = format!("{:?}", value + 0.0);

    value.is_finite().then(|| text.trim_end_matches(".0").to_owned())
}

/// The name of a colour or its digits, without the `#` that ends an address.
fn tint_of(color: Rgb) -> String {
    let Rgb(red, green, blue) = color;
    let named = Color::ALL.iter().find(|named| named.rgb() == color);

    match named {
        Some(named) => named.to_string(),
        None if [red, green, blue].iter().all(|channel| channel % 17 == 0) => {
            format!("{:x}{:x}{:x}", red / 17, green / 17, blue / 17)
        }
        None => format!("{red:02x}{green:02x}{blue:02x}"),
    }
}

fn colors_of([light, shade]: [Rgb; 2]) -> String {
    if light == shade {
        return tint_of(light);
    }

    format!("{},{}", tint_of(light), tint_of(shade))
}

/// What is not as usual, by its name. Nothing says it if it has no value.
fn params_of(options: &Options) -> [(&'static str, Option<String>); 15] {
    let usual = Options::default();
    let state = State::ALL.iter().find(|state| *state.spec() == options.state);
    let shape = match &options.shape {
        Some(Silhouette::Shape(shape)) => Some(shape.to_string()),
        _ => None,
    };
    let on = |is_on: bool| is_on.then(String::new);
    let changed = |now: f64, before: f64| (now != before).then(|| number_of(now)).flatten();

    [
        ("state", state.filter(|state| **state != State::Idle).map(State::to_string)),
        ("shape", shape),
        ("color", options.color.map(colors_of)),
        ("eyes", options.eyes.map(|eyes| eyes.to_string())),
        ("finish", (options.finish != usual.finish).then(|| options.finish.to_string())),
        ("badge", options.badge.map(|badge| badge.to_string())),
        (
            "badgeCorner",
            (options.badge_corner != usual.badge_corner).then(|| options.badge_corner.to_string()),
        ),
        ("badgeColor", options.badge_color.map(tint_of)),
        ("shadow", on(options.shadow)),
        ("size", changed(options.size, usual.size)),
        ("animate", on(options.animate == Animate::Always)),
        ("speed", changed(options.speed, usual.speed)),
        ("level", level_of(options).and_then(number_of)),
        (
            "lookAt",
            options.look_at.and_then(|[x, y]| Some(format!("{},{}", number_of(x)?, number_of(y)?))),
        ),
        ("label", options.label.clone().filter(|label| !label.is_empty())),
    ]
}

fn print((key, value): (&str, Option<String>)) -> Option<String> {
    let value = value?;

    Some(if value.is_empty() {
        key.to_owned()
    } else {
        format!("{key}={}", escape(&value, KEPT).replace("%2C", ","))
    })
}

/// Writes the address of a bot, for a server that answers with
/// [`serve`](super::serve). `base` is where it is, such as `/bots`.
///
/// It says what is not as usual. States and shapes of your own do not fit in an
/// address, and neither does what an image cannot do, such as `follow`.
///
/// A bot that is allowed to move all the time, as all are unless you say
/// otherwise, moves in its image too. One that is not weighs far less.
///
/// ```
/// use botijo::{Animate, Color, Options, Rgb, State, server::url};
///
/// let ada = Options::new("ada").state(State::Love).colors(Color::Sky, Rgb::hex(0xff8800));
///
/// assert_eq!(url("/bots", &ada), "/bots/ada?state=love&color=sky,f80&animate");
/// assert_eq!(url("/bots", &Options::new("José").animate(Animate::Never)), "/bots/Jos%C3%A9");
/// ```
pub fn url(base: &str, options: &Options) -> String {
    let name = escape(&options.name, KEPT);
    let end = if is_slippery(&options.name) { ".svg" } else { "" };
    let query: Vec<String> = params_of(options).into_iter().filter_map(print).collect();
    let mark = if query.is_empty() { "" } else { "?" };

    format!("{}/{name}{end}{mark}{}", base.trim_end_matches('/'), query.join("&"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Badge, BadgeCorner, Eyes, Finish, Shape, ShapeDefinition, StateSpec, core::hash::unit,
        define_shape, server::options_in,
    };

    const NAMES: [&str; 18] = [
        "",
        ".",
        "..",
        "ada",
        "ada.svg",
        ".svg",
        "a/b\\c",
        "Ada Lovelace",
        "José Ñandú",
        "🦊 fox",
        "ada@lovelace.dev",
        "100%",
        "%2e%2e",
        "?state=sad#top",
        "it's (not) *fine*!",
        "a+b&c=d",
        "\n\t",
        "7f3c9a52-1d0b-4a6e-9f0e-3b1f0c9d2e11",
    ];

    fn still(name: &str) -> Options {
        Options::new(name).animate(Animate::Never)
    }

    /// Options that change from one seed to another, always the same ones.
    fn random_options(seed: u32) -> Options {
        fn one<T: Clone>(values: &[T], roll: f64) -> T {
            values[(roll * values.len() as f64) as usize].clone()
        }
        fn maybe<T: Clone>(values: &[T], seed: &str, key: &str) -> Option<T> {
            (unit(seed, &format!("{key}?")) > 0.5).then(|| one(values, unit(seed, key)))
        }

        let seed = &seed.to_string();
        let roll = |key: &str| unit(seed, key);
        let tints: Vec<Rgb> = Color::ALL
            .iter()
            .map(|color| color.rgb())
            .chain([Rgb::hex(0x00_aaff), Rgb::hex(0xff_8801)])
            .collect();
        let mut options = still(one(&NAMES, roll("name")));

        options.state = maybe(State::ALL, seed, "state").unwrap_or(State::Idle).into();
        options.shape = maybe(Shape::ALL, seed, "shape").map(Into::into);
        options.color =
            maybe(&tints, seed, "light").map(|light| [light, one(&tints, roll("shade"))]);
        options.eyes = maybe(Eyes::ALL, seed, "eyes");
        options.finish = one(Finish::ALL, roll("finish"));
        options.badge = maybe(Badge::ALL, seed, "badge");
        options.badge_corner = one(BadgeCorner::ALL, roll("corner"));
        options.badge_color = maybe(&tints, seed, "tint");
        options.shadow = roll("shadow") > 0.5;
        options.size = (roll("size") * 512.0).ceil();
        options.animate = if roll("animate") > 0.5 { Animate::Always } else { Animate::Never };
        options.speed = roll("speed") * 4.0;
        options.level = (roll("level?") > 0.5).then(|| roll("level"));
        options.look_at =
            (roll("look?") > 0.5).then(|| [roll("x") * 900.0 - 400.0, roll("y") * 1e-9]);
        options.label = maybe(&NAMES[1..], seed, "label").map(str::to_owned);
        options
    }

    #[test]
    fn should_write_a_short_address_that_anybody_can_read() {
        let ada = Options::new("ada")
            .state(State::Love)
            .colors(Color::Sky, Rgb::hex(0xff_8801))
            .badge_color(Rgb::hex(0xff_8800))
            .shadow(true)
            .look_at([10.0, 20.0]);

        assert_eq!(url("/botijo", &still("ada")), "/botijo/ada");
        assert_eq!(url("/botijo", &still("a-b_c.d~2")), "/botijo/a-b_c.d~2");
        assert_eq!(
            url("https://me.dev/botijo//", &ada),
            "https://me.dev/botijo/ada?state=love&color=sky,ff8801&badgeColor=f80&shadow&animate\
             &lookAt=10,20",
        );
    }

    #[test]
    fn should_bring_any_name_back_as_it_was() {
        for name in NAMES {
            assert_eq!(options_in(&url("/botijo", &still(name))), still(name));
        }
    }

    #[test]
    fn should_be_read_back_as_it_was_written() {
        for seed in 0..300 {
            let options = random_options(seed);
            let address = url("https://me.dev/a/b", &options);

            assert_eq!(options_in(&address), options, "{address}");
        }
    }

    #[test]
    fn should_bring_back_places_that_are_very_far() {
        let spot = [-1.25e300, 3e-300];

        assert_eq!(options_in(&url("", &still("ada").look_at(spot))).look_at, Some(spot));
    }

    #[test]
    fn should_not_break_the_text_it_is_pasted_into() {
        let address = url("/botijo", &still("(a) \"b\" <c> 'd' [e] *f*\n"));
        let is_risky = |char: char| char.is_whitespace() || "()\"<>'[]*".contains(char);

        assert!(!address.contains(is_risky), "{address}");
    }

    #[test]
    fn should_leave_out_what_an_address_cannot_say() {
        let ada = Options::new("ada")
            .state(StateSpec::new("happy"))
            .shape(define_shape(&ShapeDefinition::parts([[0.0, 0.0, 10.0]])))
            .size(f64::NAN)
            .speed(f64::INFINITY)
            .animate(Animate::Hover)
            .follow(true)
            .interactive(true)
            .look_at([f64::NAN, 3.0])
            .label("");

        assert_eq!(url("/botijo", &ada), "/botijo/ada");
    }
}
