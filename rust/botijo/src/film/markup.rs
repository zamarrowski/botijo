use std::{collections::BTreeMap, fmt::Write};

use super::{
    body::unite,
    movement::{BEND, Movement},
    movement_loop::movement_loop,
    outline_part::{anchor_part, outline_part, place_part, shape_part},
    part::Part,
    shoot::Film,
    track::Reel,
    written_part::written_part,
};
use crate::{
    core::geometry::Point,
    svg::{
        fabric::fabric_of,
        nodes::{Attrs, Frame, Value, attrs, href, id, tag, value_in},
        scene::scene_markup,
    },
};

type Parts = BTreeMap<&'static str, Part>;

/// Nobody sees where hair grows as well as they see a clean edge.
const FUZZY: f64 = 0.5;
/// Gradients that are seen on the body, and would move with it.
const PAINTS: [&str; 4] = [id!("b"), id!("r"), id!("e"), id!("l")];
/// What the scene writes before the name of a part that changes.
const MARK: &str = " data-b=\"";

/// How a part moves, if it ever has an outline.
fn movement_in(frames: &[Frame], name: &str, last: usize, rolls: bool) -> Option<Movement> {
    let outlines: Vec<&[Point]> = frames.iter().map(|frame| frame.outline(name)).collect();
    let is_seen = outlines.iter().any(|outline| !outline.is_empty());

    is_seen.then(|| movement_loop(&outlines, last, rolls))
}

/// What goes around with the stitches of a knitted body.
fn is_stitch(part: &str) -> bool {
    part.starts_with("strand") || part.starts_with("fibre")
}

/// What an outline does is told apart from the rest of its attributes.
fn part_of(name: &str, steps: &[&Attrs], movement: Option<&Movement>, reel: &Reel) -> Part {
    let written = steps[0]
        .iter()
        .map(|(attribute, _)| *attribute)
        .filter(|attribute| movement.is_none() || *attribute != "d")
        .map(|attribute| written_part(steps, attribute, reel, is_stitch(name)))
        .fold(Part::default(), Part::and);

    match movement {
        Some(movement) => written.and(outline_part(movement, reel)),
        None => written,
    }
}

/// Stitches go around with a knitted body, so what they are drawn on has to
/// stay where it was. Hair and fluff slide on their own.
fn pelt_part(frame: &Frame, anchor: &Part) -> Part {
    let pelt = frame.weave.as_ref().and_then(|_| frame.get("pelt"));
    let places = [anchor.attrs.first(), pelt.and_then(|pelt| pelt.first())];
    let [Some((_, Value::Text(back))), Some((_, Value::Text(there)))] = places else {
        return Part::default();
    };

    Part::still(attrs!["transform" => format!("{back} {there}")])
}

/// The parts of a body that are not told from one frame to the next, as it
/// moves in one piece and takes what it is made of with it.
fn body_parts(film: &Film, body: &Movement, anchor: &Part, reel: &Reel) -> Parts {
    let recipe = film.rig.finish.recipe();
    let last = &film.frames[reel.times.len() - 1];

    if recipe.fabric {
        let skin = match last.weave {
            Some(_) => shape_part(body, reel, "z", BEND),
            None => shape_part(body, reel, "", FUZZY),
        };

        Parts::from([
            ("skin", skin),
            ("fabric", Part::still(fabric_of(&body.shapes.concat()))),
            ("hide", place_part(body, reel)),
            ("pelt", pelt_part(last, anchor)),
        ])
    } else if recipe.rim > 0.0 {
        Parts::from([("skin", shape_part(body, reel, "z", BEND))])
    } else {
        Parts::new()
    }
}

/// Everything that can be seen at some moment of a film.
fn parts_of(film: &Film, body: &Movement, anchor: &Part, reel: &Reel) -> Parts {
    let Film { frames, .. } = film;
    let last = reel.times.len() - 1;
    let mut parts = body_parts(film, body, anchor, reel);

    for (name, _) in frames[0].iter() {
        let steps: Vec<&Attrs> = frames.iter().filter_map(|frame| frame.get(name)).collect();
        let is_off = |attrs: &&Attrs| value_in(attrs, "fill-opacity") == Some(&Value::Number(0.0));

        if parts.contains_key(name) || steps.iter().all(is_off) {
            continue;
        }

        let part = if name == "skin" {
            part_of(name, &steps, Some(body), reel)
        } else {
            part_of(name, &steps, movement_in(frames, name, last, false).as_ref(), reel)
        };

        parts.insert(name, part);
    }

    parts
}

/// Puts what happens to each part inside of its tag, and takes its name off.
pub(super) fn animate<'a>(markup: &str, animations_of: impl Fn(&str) -> &'a str) -> String {
    let mut pieces = markup.split(MARK);
    let mut text = pieces.next().unwrap_or_default().to_owned();

    for piece in pieces {
        let (part, rest) = piece.split_once('"').unwrap_or((piece, ""));
        let (attrs, rest) = rest.split_once('>').unwrap_or((rest, ""));
        let animations = animations_of(part);
        let name = text.rsplit_once('<').map_or("", |(_, name)| name).to_owned();

        // Writing to a text never fails.
        let _ = match attrs.strip_suffix('/').filter(|_| !animations.is_empty()) {
            Some(attrs) => write!(text, "{attrs}>{animations}</{name}>{rest}"),
            None => write!(text, "{attrs}>{animations}{rest}"),
        };
    }

    text
}

/// Draws a film as SVG that plays by itself, even inside of an `<img>`.
pub(super) fn film_markup(film: &Film) -> String {
    let Film { rig, seconds, times, frames } = film;
    let last = times.iter().position(|time| *time == 1.0).unwrap_or(times.len() - 1);
    let reel = Reel { seconds: *seconds, times: times[..=last].to_vec() };
    // Turning a symmetrical body still turns every stitch and hair.
    let Some(body) = movement_in(frames, "skin", last, !rig.finish.is_fabric()) else {
        return String::new();
    };
    let anchor = anchor_part("gradientTransform", &body, &reel);
    let parts = parts_of(film, &body, &anchor, &reel);
    let mut frame = Frame::default();

    frame.weave = frames[last].weave;

    for (name, part) in &parts {
        frame.put(name, part.attrs.clone());
    }

    let scene = unite(scene_markup(rig, &frame), &body, &reel);
    let scene = PAINTS.iter().fold(scene, |scene, paint| {
        let id = format!("Gradient id=\"{paint}\"");

        scene.replace(&id, &id.replace(" id=", concat!(" href=\"", href!("t"), "\" id=")))
    });
    let light = [&attrs!["id" => id!("t")], &anchor.attrs[..]].concat();

    tag("linearGradient", &light, &anchor.animations)
        + &animate(&scene, |part| parts.get(part).map_or("", |part| &part.animations))
}
