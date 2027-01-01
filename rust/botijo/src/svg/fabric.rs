use super::{
    frame::tones_frame,
    nodes::{Attrs, Frame, Value, attrs, print, translate},
};
use crate::{
    core::geometry::{Point, TAU, round},
    drawing::Drawing,
    render::{
        body::Body,
        crochet::{COUNTS, Round, Take, Weave},
        fabric::Fabric,
        finishes::Finish,
        fur::{FLUFF, SWING, skin_of},
    },
    svg::crochet::{fibres_path, names_of, strands_path},
};

/// Fabric is cut in steps, so it does not change with every breath.
const CUT: f64 = 10.0;

/// The fabric a body is cut from, for all the points its edge goes through.
/// Whatever is left over is drawn for nothing.
pub(crate) fn fabric_of(edge: &[Point]) -> Attrs {
    let room = FLUFF + SWING + 1.0;
    let [[left, right], [top, bottom]] = [0, 1].map(|axis| {
        let places = edge.iter().map(|point| point[axis]);
        let low = places.clone().fold(f64::INFINITY, f64::min);
        let high = places.fold(f64::NEG_INFINITY, f64::max);

        [((low - room) / CUT).floor() * CUT, ((high + room) / CUT).ceil() * CUT]
    });

    attrs!["x" => left, "y" => top, "width" => right - left, "height" => bottom - top].into()
}

/// The stitches of a body. Rounds with as many of them share the same ones.
fn yarn_frame(drawing: &Drawing, take: Take, frame: &mut Frame) {
    let weave = Weave::of(&drawing.rig, &drawing.pose, take);
    let rounds = weave.rounds(&drawing.rig.figure.mold);

    for count in COUNTS {
        if !rounds.iter().any(|round| round.count == count) {
            continue;
        }

        let yarn = weave.knit(&[Round::plain(count)]);
        let names = names_of(count);

        frame.put(names.strands, attrs!["d" => strands_path(&yarn.strands)]);

        if !yarn.fibres.is_empty() {
            frame.put(names.fibres, attrs!["d" => fibres_path(&yarn.fibres)]);
        }
    }

    frame.weave = Some(weave);
}

/// What changes in a fabric, which turns and stretches with its body and slides
/// with the face.
pub(super) fn fabric_frame(drawing: &Drawing, body: &Body, take: Take, frame: &mut Frame) {
    let Drawing { rig, pose, moment, .. } = drawing;
    let fabric = Fabric::of(rig, body, pose, take);
    let tones = &rig.tones;
    let [right, down] = fabric.stretch.map(|axis| print(round(axis)));
    let scale = format!("scale({right} {down})");
    let rotate = format!("rotate({})", print(round((fabric.turn * 360.0) / TAU)));
    let pelt = format!("{} {scale} {rotate}", translate(fabric.middle));
    // Some browsers draw a stray marker where a closed path ends.
    let close = if rig.finish == Finish::Crochet { "Z" } else { "" };

    frame.put("fabric", fabric_of(&body.outline));
    frame.put("pelt", attrs!["transform" => pelt]);
    frame.put("shade", attrs!["fill" => tones.dark, "stroke" => tones.dark]);
    frame.put("shine", attrs!["stroke" => tones.rim]);
    frame.put("skin", [("d", Value::Outline(fabric.edge.into(), close))]);

    if rig.finish == Finish::Crochet {
        frame.put("ground", attrs!["fill" => tones.dark]);
        yarn_frame(drawing, take, frame);

        return;
    }

    for (part, place) in LAYERS.into_iter().zip(fabric.layers) {
        frame.put(part, attrs!["transform" => translate(place)]);
    }

    if rig.finish == Finish::Fuzz {
        let felt = format!("{} {rotate}", translate(fabric.felt));

        frame.put("felt", attrs!["transform" => felt]);
    } else {
        tones_frame(&skin_of(tones), frame);
        frame.put("wisps", attrs!["transform" => translate(moment.lag)]);
        frame.put("shine", attrs!["stroke" => tones.lit]);
    }
}

/// The layers of hair or fluff, from the one below to the one on top.
pub(super) const LAYERS: [&str; 3] = ["coat0", "coat1", "coat2"];
