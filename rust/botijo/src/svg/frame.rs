use super::nodes::{Attrs, Frame, Value, attrs, print, translate};
use crate::{
    core::geometry::{Point, blob, clamp, round},
    drawing::{Drawing, glow_of},
    render::{
        badge::badge_opacity,
        body::Body,
        eyes::{Ellipse, Face, Ink},
        shadow::shadow_of,
        shine::Soft,
        tones::Tones,
    },
};

/// Draws an outline, as text or as anything else, and how to close it.
pub(crate) type Pen = fn(&[Point], &str) -> Value;

/// Writes an outline as a path.
pub(crate) fn ink(outline: &[Point], close: &str) -> Value {
    blob(outline, close).into()
}

/// Keeps an outline as it is, to work out how it moves.
pub(crate) fn keep(outline: &[Point], _: &str) -> Value {
    Value::Outline(outline.to_vec())
}

const SPOT: f64 = 2.0;
const CROWDED: f64 = 12.0;
const SWEEP: f64 = 184.0;

fn tones_frame(tones: &Tones, frame: &mut Frame) {
    let parts = [
        ("lit", tones.lit),
        ("base", tones.base),
        ("deep", tones.deep),
        ("rim", tones.rim),
        ("dark", tones.dark),
        ("glow", tones.glow),
    ];

    for (part, tone) in parts {
        frame.put(part, attrs!["stop-color" => tone.to_string()]);
    }
}

fn dot(Ellipse { cx: x, cy: y, rx, ry }: &Ellipse) -> String {
    let [rx, ry] = [round(*rx), round(*ry)];
    let [x, y] = [round(x - rx), round(*y)].map(print);
    let [far, back] = [round(rx * 2.0), round(rx * -2.0)].map(print);
    let [rx, ry] = [rx, ry].map(print);

    format!("M{x} {y}a{rx} {ry} 0 1 0 {far} 0a{rx} {ry} 0 1 0 {back} 0")
}

fn eyes_frame(face: &Face, pen: Pen, frame: &mut Frame) {
    let fill = match face.ink {
        Ink::Color(ink) => ink.to_string(),
        Ink::Text => "currentColor".to_owned(),
    };
    let eye = |outline: &[Point]| -> Attrs {
        let path = if outline.is_empty() { Value::from("") } else { pen(outline, "Z") };

        vec![("d", path), ("fill", fill.as_str().into())]
    };

    frame.put("eyeL", eye(&face.eyes[0]));
    frame.put("eyeR", eye(&face.eyes[1]));
    frame.put("sparks", attrs!["d" => face.glints.iter().map(dot).collect::<String>()]);
}

fn polish_frame(body: &Body, room: f64, gleam: f64, pen: Pen, frame: &mut Frame) {
    let soft = Soft::of(body);
    let [x, y] = soft.spot();

    frame.put("streak", vec![("d", pen(&soft.streak(), "Z"))]);
    frame.put(
        "spot",
        attrs![
            "cx" => round(x),
            "cy" => round(y),
            "r" => round(clamp((room - CROWDED) / 5.0, 0.0, SPOT)),
        ],
    );
    frame.put(
        "gleam",
        attrs![
            "transform" => format!("translate({} 0)", print(round(gleam * SWEEP))),
            "fill-opacity" => if gleam > 0.0 && gleam < 1.0 { 0.55 } else { 0.0 },
        ],
    );
}

/// Works out every attribute that changes while a bot moves.
pub(crate) fn paint_frame(drawing: &Drawing, pen: Pen) -> Frame {
    let Drawing { rig, pose, moment, .. } = drawing;
    let recipe = rig.finish.recipe();
    let body = drawing.body();
    let face = drawing.face(&body);
    let mut frame = Frame::default();

    tones_frame(&rig.tones, &mut frame);
    frame.put("skin", vec![("d", pen(&body.outline, "Z"))]);
    frame.put("bot", attrs!["transform" => translate([pose.x, pose.y + pose.float])]);
    eyes_frame(&face, pen, &mut frame);

    if rig.shadow {
        let shadow = shadow_of(rig, pose);

        frame.put(
            "shadow",
            attrs![
                "cx" => shadow.cx,
                "cy" => shadow.cy,
                "rx" => shadow.rx,
                "ry" => shadow.ry,
                "fill-opacity" => shadow.opacity,
            ],
        );
    }

    if let Some(pin) = &rig.badge {
        frame.put(
            "badge",
            attrs![
                "transform" => translate(pin.place(&body.outline, &face.eyes)),
                "opacity" => badge_opacity(pose.puff),
            ],
        );
    }

    if recipe.rim > 0.0 {
        frame.put("light", attrs!["fill-opacity" => glow_of(pose)]);
    }

    if recipe.polish > 0.0 {
        let room = rig.figure.mold.room * pose.puff;

        polish_frame(&body, room, moment.gleam, pen, &mut frame);
    }

    frame
}
