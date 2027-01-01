use std::borrow::Cow;

pub(crate) use super::numbers::print;
use super::{numbers::write_number, path::write_outline};
use crate::{
    core::{
        color::Rgb,
        geometry::{Point, round},
    },
    render::{crochet::Weave, fur::Stroke},
};

/// What an attribute says.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Text(Cow<'static, str>),
    Number(f64),
    /// An outline and how to close it. It is a path once it is written.
    Outline(Vec<Point>, &'static str),
    /// Nothing, so the attribute is left out.
    Missing,
}

impl From<String> for Value {
    fn from(text: String) -> Self {
        Self::Text(text.into())
    }
}

impl From<&'static str> for Value {
    fn from(text: &'static str) -> Self {
        Self::Text(text.into())
    }
}

impl From<f64> for Value {
    fn from(number: f64) -> Self {
        Self::Number(number)
    }
}

impl From<Rgb> for Value {
    fn from(color: Rgb) -> Self {
        color.to_string().into()
    }
}

impl<T: Into<Self>> From<Option<T>> for Value {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Missing, Into::into)
    }
}

/// A name and what it says.
pub(crate) type Attr = (&'static str, Value);

/// Attributes in the order they are written.
pub(crate) type Attrs = Vec<Attr>;

/// A list of [`Attr`] out of anything that turns into a [`Value`].
macro_rules! attrs {
    ($($name:expr => $value:expr),* $(,)?) => {
        [$(($name, $crate::svg::nodes::Value::from($value))),*]
    };
}

pub(crate) use attrs;

/// What one of them says, if it is there.
pub(crate) fn value_in<'a>(attrs: &'a [Attr], name: &str) -> Option<&'a Value> {
    attrs.iter().find(|(other, _)| *other == name).map(|(_, value)| value)
}

/// How a line is drawn.
pub(super) fn stroke_attrs(Stroke { width, opacity }: Stroke) -> [Attr; 2] {
    attrs!["stroke-width" => width, "stroke-opacity" => opacity]
}

/// What ids begin with until the drawing is done and gets one of its own.
macro_rules! placeholder {
    () => {
        "botijo"
    };
}

/// The id of something that a drawing refers to.
macro_rules! id {
    ($name:literal) => {
        concat!($crate::svg::nodes::placeholder!(), "-", $name)
    };
}

/// What draws it once more.
macro_rules! href {
    ($name:literal) => {
        concat!("#", $crate::svg::nodes::id!($name))
    };
}

/// What paints, clips or filters with it.
macro_rules! url {
    ($name:literal) => {
        concat!("url(", $crate::svg::nodes::href!($name), ")")
    };
}

pub(crate) use {href, id, placeholder, url};

pub(crate) const PLACEHOLDER: &str = placeholder!();

/// Gives a name a value. One that was there already keeps its place.
fn put<T>(list: &mut Vec<(&'static str, T)>, name: &'static str, value: T) {
    match list.iter_mut().find(|(other, _)| *other == name) {
        Some((_, old)) => *old = value,
        None => list.push((name, value)),
    }
}

/// What changes in each part of a drawing while it moves.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Frame {
    parts: Vec<(&'static str, Attrs)>,
    /// What tells where the stitches of a knitted body go.
    pub(crate) weave: Option<Weave>,
}

impl Frame {
    pub(crate) fn get(&self, part: &str) -> Option<&Attrs> {
        self.parts.iter().find(|(name, _)| *name == part).map(|(_, attrs)| attrs)
    }

    /// Changes all the attributes of a part, which keeps its place.
    pub(crate) fn put(&mut self, part: &'static str, attrs: impl Into<Attrs>) {
        put(&mut self.parts, part, attrs.into());
    }

    pub(crate) fn remove(&mut self, part: &str) {
        self.parts.retain(|(name, _)| *name != part);
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (&'static str, &Attrs)> {
        self.parts.iter().map(|(name, attrs)| (*name, attrs))
    }

    /// The points of the outline of a part, or none if it has no outline.
    pub(crate) fn outline(&self, part: &str) -> &[Point] {
        match self.get(part).and_then(|attrs| value_in(attrs, "d")) {
            Some(Value::Outline(points, _)) => points,
            _ => &[],
        }
    }
}

pub(crate) fn translate([x, y]: Point) -> String {
    format!("translate({} {})", print(round(x)), print(round(y)))
}

/// Writes a text without what would end an attribute or a tag.
fn write_escaped(text: &mut String, value: &str) {
    let is_special = |byte: u8| matches!(byte, b'&' | b'<' | b'>' | b'"');

    // Almost no text has any of them, and some are very long.
    if !value.bytes().fold(false, |found, byte| found | is_special(byte)) {
        text.push_str(value);

        return;
    }

    for char in value.chars() {
        match char {
            '&' => text.push_str("&amp;"),
            '<' => text.push_str("&lt;"),
            '>' => text.push_str("&gt;"),
            '"' => text.push_str("&quot;"),
            _ => text.push(char),
        }
    }
}

fn write_attr(text: &mut String, name: &str, value: &Value) {
    if matches!(value, Value::Missing) {
        return;
    }

    text.push(' ');
    text.push_str(name);
    text.push_str("=\"");

    match value {
        Value::Text(value) => write_escaped(text, value),
        Value::Number(value) => write_number(text, *value),
        Value::Outline(points, close) => write_outline(text, points, close),
        Value::Missing => {}
    }

    text.push('"');
}

/// Begins a tag, which is not closed yet: more attributes can follow.
pub(super) fn begin<'a>(text: &mut String, name: &str, attrs: impl IntoIterator<Item = &'a Attr>) {
    text.push('<');
    text.push_str(name);

    for (name, value) in attrs {
        write_attr(text, name, value);
    }
}

/// Begins a part of the drawing that changes as the bot moves, with what its
/// frame says of it.
pub(super) fn begin_part(
    text: &mut String,
    name: &str,
    (part, now): (&'static str, &[Attr]),
    attrs: &[Attr],
) {
    begin(text, name, &attrs!["data-b" => part]);

    for (name, value) in attrs {
        write_attr(text, name, value_in(now, name).unwrap_or(value));
    }

    for (name, value) in now.iter().filter(|(name, _)| value_in(attrs, name).is_none()) {
        write_attr(text, name, value);
    }
}

/// Ends a tag that has nothing in it, unless something was written since it
/// began.
pub(super) fn end(text: &mut String, name: &str, start: usize) {
    if text.len() == start {
        text.pop();
        text.push_str("/>");
    } else {
        text.push_str("</");
        text.push_str(name);
        text.push('>');
    }
}

/// A tag with something in it, or with nothing.
pub(crate) fn tag(name: &str, attrs: &[Attr], children: &str) -> String {
    let mut text = String::with_capacity(children.len() + 64);

    begin(&mut text, name, attrs);
    text.push('>');

    let start = text.len();

    text.push_str(children);
    end(&mut text, name, start);
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_keep_the_place_of_an_attribute_that_changes() {
        let now = attrs!["r" => 2.0, "fill" => "#000"];
        let mut text = String::new();

        begin_part(&mut text, "circle", ("spot", &now), &attrs!["fill" => "#fff", "cx" => -0.0]);

        assert_eq!(text, "<circle data-b=\"spot\" fill=\"#000\" cx=\"0\" r=\"2\"");
    }

    #[test]
    fn should_keep_the_place_of_a_part_that_changes() {
        let mut frame = Frame::default();

        frame.put("lit", attrs!["r" => 1.0]);
        frame.put("base", attrs!["r" => 2.0]);
        frame.put("lit", attrs!["r" => 3.0]);

        assert_eq!(frame.iter().map(|(part, _)| part).collect::<Vec<_>>(), ["lit", "base"]);
        assert_eq!(frame.get("lit"), Some(&attrs!["r" => 3.0].into()));
    }

    #[test]
    fn should_escape_what_would_break_the_markup() {
        let attrs = attrs!["aria-label" => "<Ada> & \"co\""];

        assert_eq!(
            tag("g", &attrs, "·"),
            "<g aria-label=\"&lt;Ada&gt; &amp; &quot;co&quot;\">·</g>"
        );
    }

    #[test]
    fn should_leave_out_what_is_missing() {
        let attrs = attrs!["r" => None::<f64>, "x" => Some(1.5)];

        assert_eq!(tag("rect", &attrs, ""), "<rect x=\"1.5\"/>");
    }
}
