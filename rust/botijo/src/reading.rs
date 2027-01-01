//! Options as JSON or any other format that serde knows, with the same names
//! and values as on the web.

use std::{borrow::Cow, sync::Arc};

use serde::{Deserialize, Deserializer, de::Error};

use crate::{
    core::{
        color::Rgb,
        define_shape::{ShapeDefinition, define_shape},
        shapes::Shape,
        traits::Eyes,
    },
    motion::states::{State, StateSpec},
    options::{Animate, Options, Silhouette},
    render::{
        badge::{Badge, BadgeCorner},
        finishes::Finish,
    },
};

#[derive(Deserialize)]
#[serde(untagged)]
enum Tint {
    One(Rgb),
    Two([Rgb; 2]),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Spot {
    Named { x: f64, y: f64 },
    Pair([f64; 2]),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Body {
    Shape(Shape),
    Definition(ShapeDefinition),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum When {
    Plain(bool),
    Named(Animate),
}

#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Written<'a> {
    name: Cow<'a, str>,
    state: Option<State>,
    shape: Option<Body>,
    color: Option<Tint>,
    eyes: Option<Eyes>,
    finish: Finish,
    badge: Option<Badge>,
    badge_corner: BadgeCorner,
    badge_color: Option<Rgb>,
    shadow: bool,
    size: f64,
    animate: When,
    follow: bool,
    look_at: Option<Spot>,
    interactive: bool,
    level: Option<f64>,
    speed: f64,
    label: Option<String>,
}

impl Default for Written<'_> {
    fn default() -> Self {
        let Options { finish, badge_corner, size, speed, .. } = Options::default();

        Self {
            name: Cow::Borrowed(""),
            state: None,
            shape: None,
            color: None,
            eyes: None,
            finish,
            badge: None,
            badge_corner,
            badge_color: None,
            shadow: false,
            size,
            animate: When::Plain(true),
            follow: false,
            look_at: None,
            interactive: false,
            level: None,
            speed,
            label: None,
        }
    }
}

impl From<Written<'_>> for Options {
    fn from(written: Written<'_>) -> Self {
        Self {
            name: written.name.into_owned(),
            state: written.state.unwrap_or(State::Idle).into(),
            shape: written.shape.map(|shape| match shape {
                Body::Shape(shape) => shape.into(),
                Body::Definition(definition) => define_shape(&definition).into(),
            }),
            color: written.color.map(|color| match color {
                Tint::One(color) => [color; 2],
                Tint::Two(colors) => colors,
            }),
            eyes: written.eyes,
            finish: written.finish,
            badge: written.badge,
            badge_corner: written.badge_corner,
            badge_color: written.badge_color,
            shadow: written.shadow,
            size: written.size,
            animate: match written.animate {
                When::Plain(true) => Animate::Always,
                When::Plain(false) => Animate::Never,
                When::Named(animate) => animate,
            },
            follow: written.follow,
            look_at: written.look_at.map(|spot| match spot {
                Spot::Named { x, y } => [x, y],
                Spot::Pair(point) => point,
            }),
            interactive: written.interactive,
            level: written.level,
            speed: written.speed,
            label: written.label,
        }
    }
}

/// Reads the same options as on the web, such as
/// `{ "name": "ada", "state": "thinking", "badgeCorner": "top-left" }`.
/// A shape can also be the definition of one.
impl<'de> Deserialize<'de> for Options {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Written::deserialize(deserializer).map(Self::from)
    }
}

/// Reads the definition of a shape and builds it.
impl<'de> Deserialize<'de> for Silhouette {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match Body::deserialize(deserializer).map_err(Error::custom)? {
            Body::Shape(shape) => shape.into(),
            Body::Definition(definition) => define_shape(&definition).into(),
        })
    }
}

/// Reads the name of a built-in state. One of your own has to be built.
impl<'de> Deserialize<'de> for StateSpec {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        State::deserialize(deserializer).map(|state| Self::clone(&Arc::from(state)))
    }
}
