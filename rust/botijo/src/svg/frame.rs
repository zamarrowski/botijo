use super::{
    fabric::fabric_frame,
    nodes::{Attrs, Frame, Value, attrs, print, translate, value_in},
};
use crate::{
    core::geometry::{Point, clamp, round},
    drawing::{Drawing, glow_of},
    render::{
        badge::badge_opacity,
        body::Body,
        crochet::Take,
        eyes::{Ellipse, Face, Ink},
        shadow::shadow_of,
        shine::Soft,
        tones::Tones,
    },
};

const SPOT: f64 = 2.0;
const CROWDED: f64 = 12.0;
const SWEEP: f64 = 184.0;

/// The colours that each of the lights of a body has.
pub(super) fn tones_frame(tones: &Tones, frame: &mut Frame) {
    let parts = [
        ("lit", tones.lit),
        ("base", tones.base),
        ("deep", tones.deep),
        ("rim", tones.rim),
        ("dark", tones.dark),
        ("glow", tones.glow),
    ];

    for (part, tone) in parts {
        frame.put(part, attrs!["stop-color" => tone]);
    }
}

fn dot(Ellipse { cx: x, cy: y, rx, ry }: &Ellipse) -> String {
    let [rx, ry] = [round(*rx), round(*ry)];
    let [x, y] = [round(x - rx), round(*y)].map(print);
    let [far, back] = [round(rx * 2.0), round(rx * -2.0)].map(print);
    let [rx, ry] = [rx, ry].map(print);

    format!("M{x} {y}a{rx} {ry} 0 1 0 {far} 0a{rx} {ry} 0 1 0 {back} 0")
}

fn eyes_frame(face: &Face, frame: &mut Frame) {
    let fill = match face.ink {
        Ink::Color(ink) => Value::from(ink),
        Ink::Text => "currentColor".into(),
    };
    let eye = |outline: &[Point]| -> Attrs {
        vec![("d", Value::Outline(outline.into(), "Z")), ("fill", fill.clone())]
    };

    frame.put("eyeL", eye(&face.eyes[0]));
    frame.put("eyeR", eye(&face.eyes[1]));
    frame.put("sparks", attrs!["d" => face.glints.iter().map(dot).collect::<String>()]);
}

fn polish_frame(body: &Body, room: f64, gleam: f64, frame: &mut Frame) {
    let soft = Soft::of(body);
    let [x, y] = soft.spot();

    frame.put("streak", [("d", Value::Outline(soft.streak(), "Z"))]);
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
fn paint_frame(drawing: &Drawing, take: Take) -> Frame {
    let Drawing { rig, pose, moment, .. } = drawing;
    let recipe = rig.finish.recipe();
    let body = drawing.body();
    let face = drawing.face(&body);
    let mut frame = Frame::default();

    tones_frame(&rig.tones, &mut frame);

    if recipe.fabric {
        fabric_frame(drawing, &body, take, &mut frame);
    } else {
        frame.put("skin", [("d", Value::Outline(body.outline.into(), "Z"))]);
    }

    frame.put("bot", attrs!["transform" => translate([pose.x, pose.y + pose.float])]);
    eyes_frame(&face, &mut frame);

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
        polish_frame(&body, rig.figure.mold.room * pose.puff, moment.gleam, &mut frame);
    }

    frame
}

/// The frame of a picture of its own. A light that is off is not in it.
pub(crate) fn still_frame(drawing: &Drawing) -> Frame {
    let mut frame = paint_frame(drawing, Take::Still);

    for part in ["light", "gleam"] {
        let light = frame.get(part).and_then(|attrs| value_in(attrs, "fill-opacity"));

        if light == Some(&Value::Number(0.0)) {
            frame.remove(part);
        }
    }

    frame
}

/// One of the frames of a film. They all have the same parts, whatever can be
/// seen of each one, and their outlines tell how a body moves.
pub(crate) fn film_frame(drawing: &Drawing) -> Frame {
    paint_frame(drawing, Take::Film)
}
