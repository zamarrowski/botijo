use std::fmt::Write;

use crate::core::geometry::{Point, round, write_number};

/// What an attribute says.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Text(String),
    Number(f64),
    /// An outline that has not been written yet.
    Outline(Vec<Point>),
}

impl From<String> for Value {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<f64> for Value {
    fn from(number: f64) -> Self {
        Self::Number(number)
    }
}

/// Attributes in the order they are written.
pub(crate) type Attrs = Vec<(&'static str, Value)>;

/// Builds [`Attrs`] out of anything that turns into a [`Value`].
macro_rules! attrs {
    ($($name:expr => $value:expr),* $(,)?) => {
        vec![$(($name, $crate::svg::nodes::Value::from($value))),*]
    };
}

pub(crate) use attrs;

/// Gives a name a value. One that was there already keeps its place.
pub(crate) fn put<T>(list: &mut Vec<(&'static str, T)>, name: &'static str, value: T) {
    match list.iter_mut().find(|(other, _)| *other == name) {
        Some((_, old)) => *old = value,
        None => list.push((name, value)),
    }
}

/// What changes in each part of a drawing while it moves.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Frame(Vec<(&'static str, Attrs)>);

impl Frame {
    pub(crate) fn get(&self, part: &str) -> Option<&Attrs> {
        self.0.iter().find(|(name, _)| *name == part).map(|(_, attrs)| attrs)
    }

    /// Changes all the attributes of a part, which keeps its place.
    pub(crate) fn put(&mut self, part: &'static str, attrs: Attrs) {
        put(&mut self.0, part, attrs);
    }

    pub(crate) fn remove(&mut self, part: &str) {
        self.0.retain(|(name, _)| *name != part);
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (&'static str, &Attrs)> {
        self.0.iter().map(|(name, attrs)| (*name, attrs))
    }
}

/// Escapes what would end an attribute or a tag.
pub(crate) fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());

    for char in text.chars() {
        match char {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            _ => escaped.push(char),
        }
    }

    escaped
}

/// A number as the web writes it: as short as it can be.
pub(crate) fn print(value: f64) -> String {
    let mut text = String::new();

    write_number(&mut text, value);
    text
}

pub(crate) fn translate([x, y]: Point) -> String {
    format!("translate({} {})", print(round(x)), print(round(y)))
}

fn write_value(text: &mut String, value: &Value) {
    match value {
        Value::Text(value) => text.push_str(&escape(value)),
        Value::Number(value) => write_number(text, *value),
        Value::Outline(_) => {}
    }
}

pub(crate) fn tag(name: &str, attrs: &[(&'static str, Value)], children: &str) -> String {
    let mut text = format!("<{name}");

    for (name, value) in attrs {
        let _ = write!(text, " {name}=\"");
        write_value(&mut text, value);
        text.push('"');
    }

    if children.is_empty() {
        text.push_str("/>");
    } else {
        let _ = write!(text, ">{children}</{name}>");
    }

    text
}

/// A part of the drawing that changes as the bot moves, with what its frame
/// says of it.
pub(crate) fn live(
    frame: &Frame,
    part: &'static str,
    name: &str,
    attrs: Attrs,
    children: &str,
) -> String {
    let mut all = attrs![DATA => part];

    for (name, value) in attrs.into_iter().chain(frame.get(part).cloned().unwrap_or_default()) {
        put(&mut all, name, value);
    }

    tag(name, &all, children)
}

const DATA: &str = "data-b";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_keep_the_place_of_an_attribute_that_changes() {
        let mut frame = Frame::default();
        frame.put("spot", attrs!["r" => 2.0, "fill" => "#000"]);

        assert_eq!(
            live(&frame, "spot", "circle", attrs!["fill" => "#fff", "cx" => -0.0], ""),
            "<circle data-b=\"spot\" fill=\"#000\" cx=\"0\" r=\"2\"/>"
        );
    }

    #[test]
    fn should_escape_what_would_break_the_markup() {
        let attrs = attrs!["aria-label" => "Ada & \"co\" <3"];

        assert_eq!(tag("g", &attrs, "·"), "<g aria-label=\"Ada &amp; &quot;co&quot; &lt;3\">·</g>");
    }
}
