use super::{
    badge::paint_badge,
    canvas::{Blend, Canvas},
    cloth::Cloth,
    fabric::paint_fabric,
    light::Lights,
    skin::{paint_shine, paint_skin},
    tint::{Gradient, tint},
    trim::Trim,
    view::{Place, View},
};
use crate::{
    core::{color::Rgb, geometry::Point},
    drawing::Drawing,
    render::{
        badge::Pin,
        body::Body,
        eyes::{Face, Ink},
        fabric::{Hollow, hollow_of},
        fur::Stroke,
        shadow::{INSET, SCALE, shadow_of},
    },
};

/// A bot that is being painted.
pub(super) struct Sitter<'a> {
    pub(super) drawing: &'a Drawing,
    pub(super) body: Body,
    pub(super) face: Face,
    /// Where it goes in the picture.
    pub(super) view: View,
}

impl<'a> Sitter<'a> {
    fn new(drawing: &'a Drawing, view: &View) -> Self {
        let Drawing { pose, .. } = drawing;
        let body = drawing.body();
        let face = drawing.face(&body);

        Self { drawing, body, face, view: view.of_part([pose.x, pose.y + pose.float], 1.0) }
    }

    /// Its badge, if it has one, and where that goes.
    pub(super) fn pin(&self) -> Option<(&'a Pin, View)> {
        let pin = self.drawing.rig.badge.as_deref()?;
        let place = pin.place(&self.body.outline, &self.face.eyes);

        Some((pin, self.view.of_part(place, 1.0)))
    }
}

/// What it takes to paint a bot, which is kept for the next one.
#[derive(Clone, Debug, Default)]
pub(super) struct Studio {
    lights: Lights,
    cloth: Cloth,
    trim: Trim,
}

/// Paints a bot, from what is behind to what is in front.
pub(super) fn paint(
    canvas: &mut Canvas,
    studio: &mut Studio,
    drawing: &Drawing,
    text: Rgb,
    view: &View,
) {
    let has_shadow = drawing.rig.shadow;
    let view = if has_shadow { view.of_part(INSET, SCALE) } else { *view };
    let sitter = Sitter::new(drawing, &view);

    if has_shadow {
        paint_shadow(canvas, drawing, &view);
    }

    if drawing.rig.finish.is_fabric() {
        paint_fabric(canvas, &sitter, &mut studio.cloth);
    } else {
        paint_skin(canvas, &sitter, &mut studio.lights);
        paint_shine(canvas, &sitter);
    }

    paint_eyes(canvas, &sitter, text);
    paint_badge(canvas, &sitter, &mut studio.trim);
}

fn paint_shadow(canvas: &mut Canvas, drawing: &Drawing, view: &View) {
    let shadow = shadow_of(&drawing.rig, &drawing.pose);
    let dark = drawing.rig.tones.dark;
    let gradient = Gradient::new(
        [(0.0, 0.8), (0.55, 0.32), (1.0, 0.0)]
            .map(|(at, opacity): (f32, f64)| (at, dark, opacity * shadow.opacity)),
    );
    let middle = view.place([shadow.cx, shadow.cy]);
    let [across, down] =
        [shadow.rx, shadow.ry].map(|radius| ((radius * view.scale) as f32).max(f32::MIN_POSITIVE));

    canvas.fill(
        |lines| lines.ellipse([shadow.cx, shadow.cy], [shadow.rx, shadow.ry], view),
        &mut Blend(|x: f32, y: f32| {
            let (right, down) = ((x - middle[0]) / across, (y - middle[1]) / down);

            gradient.at((right * right + down * down).sqrt())
        }),
    );
}

/// Makes it darker around an eye, which sinks into the fabric.
fn sink(canvas: &mut Canvas, drawing: &Drawing, eye: &[Point], view: &View) {
    let rig = &drawing.rig;
    let Hollow { stroke: Stroke { width, opacity }, blur } = hollow_of(rig.small);

    canvas.fill_soft(
        |lines| lines.ring(eye, width, view),
        (blur.unwrap_or(0.0) * view.scale) as f32,
        tint(rig.tones.dark, opacity as f32),
    );
}

fn paint_eyes(canvas: &mut Canvas, sitter: &Sitter, text: Rgb) {
    let Sitter { drawing, face, view, .. } = sitter;
    let recipe = drawing.rig.finish.recipe();
    let ink = match face.ink {
        Ink::Color(ink) => ink,
        Ink::Text => text,
    };

    if recipe.fabric {
        for eye in &face.eyes {
            sink(canvas, drawing, eye, view);
        }
    }

    for eye in &face.eyes {
        canvas.fill(|lines| lines.outline(eye, view), &mut tint(ink, 1.0));
    }

    if recipe.fabric || recipe.polish > 0.0 {
        for spark in &face.glints {
            canvas.fill(
                |lines| lines.ellipse([spark.cx, spark.cy], [spark.rx, spark.ry], view),
                &mut tint(Rgb::WHITE, 0.95),
            );
        }
    }
}
