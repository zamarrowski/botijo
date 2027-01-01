use super::{
    canvas::{Blend, Canvas},
    light::{Lights, Skin},
    scene::Sitter,
    tint::{Tint, tint},
    view::Spot,
};
use crate::{
    core::{color::Rgb, geometry::clamp},
    drawing::OUTLINE,
    render::{badge::badge_opacity, finishes::Finish, shine::Soft},
};

/// Paints a body, with the light on it.
pub(super) fn paint_skin(canvas: &mut Canvas, sitter: &Sitter, lights: &mut Lights) {
    let Sitter { drawing, body, view, .. } = sitter;
    let rig = &drawing.rig;
    let gap = sitter.pin().filter(|(pin, _)| pin.gap > 0.0);

    if let Some((pin, view)) = &gap {
        canvas.cut(|lines| {
            lines.sign(pin, view);
            lines.sign_edge(pin, pin.border_width + pin.gap * 2.0, view);
        });
        canvas.keep_pattern();
    }

    let area = canvas.cut(|lines| match rig.finish {
        Finish::Line => lines.ring(&body.outline, OUTLINE, view),
        _ => lines.outline(&body.outline, view),
    });

    if gap.is_some() {
        canvas.take_pattern(badge_opacity(drawing.pose.puff) as f32);
    }

    if rig.finish.recipe().rim > 0.0 {
        canvas.paint(&mut lights.on(sitter, area));
    } else {
        let skin = Skin::of(rig.finish, &rig.tones, view);

        match skin.plain() {
            Some(mut color) => canvas.paint(&mut color),
            None => canvas.paint(&mut Blend(|x, y| skin.at(x, y))),
        }
    }
}

/// How the large reflection fades, from one corner of its box to the other.
fn streak_ink([low, high]: [Spot; 2], polish: f32) -> impl Fn(f32, f32) -> Tint {
    let [width, height] = [0, 1].map(|axis| (high[axis] - low[axis]).max(f32::MIN_POSITIVE));

    move |x, y| {
        let (across, down) = ((x - low[0]) / width - 0.2, (y - low[1]) / height + 0.2);
        let way = (across * 0.6 + down * 1.45) * (1.0 / 2.4625);

        tint(Rgb::WHITE, polish * (1.0 - 0.88 * way.clamp(0.0, 1.0)))
    }
}

/// Paints the reflections on a smooth body.
pub(super) fn paint_shine(canvas: &mut Canvas, sitter: &Sitter) {
    let Sitter { drawing, body, view, .. } = sitter;
    let polish = drawing.rig.finish.recipe().polish as f32;

    if polish == 0.0 {
        return;
    }

    let soft = Soft::of(body);
    let room = drawing.rig.figure.mold.room * drawing.pose.puff;
    let radius = clamp((room - 12.0) / 5.0, 0.0, 2.0);

    canvas.cut(|lines| lines.outline(&soft.streak(), view));
    canvas.paint(&mut Blend(streak_ink(canvas.bounds(), polish)));
    canvas.fill(
        |lines| lines.ellipse(soft.spot(), [radius; 2], view),
        &mut tint(Rgb::WHITE, polish * 0.7),
    );
}
