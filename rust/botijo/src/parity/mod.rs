//! The Rust version and the web one have to draw the same bots.

mod films;
mod fixtures;
mod server;
mod svgs;

use fixtures::{assert_alike, fixtures};
use serde_json::{Value, json};

use crate::{Bot, Channel, Drawing, Gesture, Mold, Options, Silhouette, traits_of};

const TOLERANCE: f64 = 2e-5;

fn options_in(entry: &Value) -> Options {
    serde_json::from_value(entry["options"].clone()).expect("options that can be read")
}

fn json_of(value: impl serde::Serialize) -> Value {
    serde_json::to_value(value).expect("a value that can be written")
}

#[test]
fn should_turn_names_into_the_same_traits() {
    for entry in fixtures("traits") {
        let name = entry["name"].as_str().expect("a name");

        assert_alike(&json_of(traits_of(name)), &entry["traits"], TOLERANCE, name);
    }
}

#[test]
fn should_pour_the_same_molds() {
    for entry in fixtures("molds") {
        let shape = &entry["shape"];
        let silhouette: Silhouette = serde_json::from_value(shape.clone()).expect("a shape");
        let Mold { radii, size, shift, floor, face, room, sides } = &*silhouette.mold();
        let mold = json!({
            "radii": radii.to_vec(),
            "size": size,
            "shift": shift,
            "floor": floor,
            "face": face,
            "room": room,
            "sides": sides,
        });

        assert_alike(&mold, &entry["mold"], TOLERANCE, &shape.to_string());
    }
}

#[test]
fn should_draw_the_same_shapes() {
    for entry in fixtures("shapes") {
        let options = options_in(&entry);
        let drawing = match entry["time"].as_f64() {
            Some(time) => Drawing::at(&options, time),
            None => Drawing::still(&options),
        };
        let what = format!("{} at {}", entry["options"], entry["time"]);
        let mut theirs = entry["shapes"].clone();

        // The dot of a badge is a circle here and a stroke on the web.
        if let Some(badge) = theirs["badge"].as_object_mut() {
            let width = badge.remove("strokeWidth").and_then(|width| width.as_f64());
            let strokes = badge.remove("strokes").expect("strokes");

            badge.remove("ink");
            badge.insert(
                "dot".into(),
                match width {
                    Some(width) if width > 0.0 => json!([strokes[0][0], width / 2.0]),
                    _ => Value::Null,
                },
            );
        }

        assert_alike(&json_of(drawing.shapes()), &theirs, TOLERANCE, &what);
    }
}

fn point_in(value: &Value) -> Option<[f64; 2]> {
    Some([value[0].as_f64()?, value[1].as_f64()?])
}

fn happen(bot: &mut Bot, event: &Value) {
    if event["update"].is_object() {
        bot.update(serde_json::from_value(event["update"].clone()).expect("options"));
    }
    if let Some(gesture) = event["play"].as_str() {
        bot.play(gesture.parse::<Gesture>().expect("a gesture"));
    }
    if let Some(target) = event.get("lookAt") {
        bot.look_at(point_in(target));
    }
    if let Some(pointer) = event.get("pointer") {
        bot.set_pointer(point_in(pointer));
    }
    match event["press"].as_bool() {
        Some(true) => bot.press(),
        Some(false) => bot.release(),
        None => {}
    }
}

fn sample_of(drawing: &Drawing) -> Value {
    let Drawing { rig, pose, moment, .. } = drawing;
    let mold = &rig.figure.mold;

    json!({
        "time": moment.time,
        "pose": Channel::ALL.iter().map(|channel| pose[*channel]).collect::<Vec<_>>(),
        "eyes": moment.gaze.each_ref().map(|eye| [1, 9, 17, 25].map(|index| eye[index])),
        "body": [
            mold.radii[0],
            mold.radii[20],
            mold.radii[40],
            mold.radii[60],
            mold.room,
            rig.figure.gap,
        ],
        "dent": [moment.dent.angle, moment.dent.depth],
        "lag": moment.lag,
        "gleam": moment.gleam,
        "base": rig.tones.base,
        "ink": rig.tones.ink,
    })
}

/// Lives a life again, and compares it with what the web version did.
fn relive(life: &Value, name: &str) {
    let mut bot = Bot::new(options_in(life));
    let fps = life["fps"].as_f64().expect("frames per second");
    let every = life["every"].as_u64().expect("how often");
    let events = life["events"].as_array().expect("events");
    let samples = life["samples"].as_array().expect("samples");

    for frame in 0..life["frames"].as_u64().expect("frames") {
        for event in events.iter().filter(|event| event["at"] == json!(frame)) {
            happen(&mut bot, event);
        }

        let busy = bot.advance(1.0 / fps);

        if frame % every == 0 {
            let mut sample = sample_of(&bot.drawing());
            let theirs = &samples[(frame / every) as usize];

            sample["busy"] = json!(busy);
            assert_alike(&sample, theirs, TOLERANCE, &format!("{name}, frame {frame}"));
        }
    }
}

#[test]
fn should_live_the_same_lives() {
    for (index, life) in fixtures("lives").iter().enumerate() {
        relive(life, &format!("life {index}"));
    }
}
