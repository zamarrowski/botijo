use super::{
    canvas::{Blend, Canvas},
    scene::Sitter,
    tint::{Gradient, Tint, tint},
    trim::Trim,
    view::{Place, Spot, View},
};
use crate::{
    core::{
        color::{Rgb, coated},
        geometry::Point,
        matrix::SAME,
    },
    render::{
        badge::{Badge, Pin, badge_opacity},
        finishes::Finish,
        fur::fine_hair_of,
    },
};

/// Short reflections that follow the bends of each sign, as curves by their
/// control points.
const fn glints_of(kind: Badge) -> &'static [&'static [Point]] {
    match kind {
        Badge::Hidden => &[],
        Badge::Dot => &[&[[-7.0, -2.0], [-5.0, -7.0], [-0.8, -7.0]]],
        Badge::Question => &[
            &[[-8.8, -7.1], [-6.0, -13.3], [1.0, -13.0]],
            &[[-1.8, 10.8], [-1.4, 9.7], [-0.2, 9.4]],
        ],
        Badge::Exclamation => &[
            &[[-1.0, -4.9], [-0.9, -11.7], [1.0, -12.1]],
            &[[-6.0, 10.2], [-5.5, 8.8], [-4.1, 8.7]],
        ],
        Badge::Warning => &[
            &[[-2.5, -6.4], [-3.2, -11.3], [-0.7, -11.7]],
            &[[-1.9, 10.0], [-1.7, 8.8], [-0.3, 8.4]],
        ],
        Badge::Error => &[
            &[[-10.6, -7.0], [-12.0, -9.0], [-10.0, -11.9], [-7.4, -10.3]],
            &[[3.6, -7.5], [6.8, -10.2]],
        ],
        Badge::Success => &[
            &[[-11.4, -3.3], [-10.0, -5.2], [-7.7, -3.4]],
            &[[3.3, -4.3], [7.7, -9.3], [11.0, -9.9]],
        ],
        Badge::Info => &[
            &[[-3.6, -11.0], [-3.2, -13.0], [-1.4, -13.6]],
            &[[-2.9, 4.0], [-3.0, -1.0], [-0.6, -1.0]],
        ],
    }
}

const GLINT_WIDTH: f64 = 1.56;
/// What a badge casts on the body, and how far from it.
const CAST: Rgb = Rgb(0x28, 0x0f, 0x3b);
const CAST_SHIFT: Point = [-0.6, 1.55];
const CAST_BLUR: f64 = 1.05;
/// The edge of a badge that faces the light.
const LIP_WIDTH: f64 = 1.5;
const LIP_SHIFT: Point = [0.42, 0.95];
/// Room for the shadow around a badge.
const ROOM: f64 = 5.0;

/// Paints the badge, if there is one.
pub(super) fn paint_badge(canvas: &mut Canvas, sitter: &Sitter, trim: &mut Trim) {
    let Some((pin, view)) = sitter.pin() else { return };
    let opacity = badge_opacity(sitter.drawing.pose.puff) as f32;
    let reach = pin.reach() + ROOM;
    let area = canvas.area().between([view.place([-reach; 2]), view.place([reach; 2])]);
    let before = (opacity < 1.0).then(|| canvas.copy(area));

    if pin.border_width > 0.0 {
        canvas
            .fill(|lines| lines.sign_edge(pin, pin.border_width, &view), &mut tint(pin.color, 1.0));
    } else if pin.gap > 0.0 {
        canvas.fill(|lines| lines.sign(pin, &view), &mut tint(pin.color, 1.0));
    } else {
        paint_relief(canvas, sitter, pin, &view, trim);
    }

    if let Some(before) = before {
        canvas.fade(area, &before, opacity);
    }
}

/// Colours of a badge in its box, from where the light falls.
fn dye(pin: &Pin, [low, high]: [Spot; 2], opacity: f64) -> impl Fn(f32, f32) -> Tint + use<> {
    let tones = &pin.colors;
    let stops = [(0.0, tones.lit), (0.47, tones.base), (0.84, tones.deep), (1.0, tones.dark)];
    let gradient = Gradient::new(stops.map(|(at, color)| (at, color, opacity)));
    let [width, height] = [0, 1].map(|axis| (high[axis] - low[axis]).max(f32::MIN_POSITIVE));

    move |x, y| {
        let (right, down) = ((x - low[0]) / width - 0.25, (y - low[1]) / height - 0.12);

        gradient.at((right * right + down * down).sqrt() * (1.0 / 0.91))
    }
}

/// A badge with its own light and shade, which also falls on the body.
fn paint_relief(canvas: &mut Canvas, sitter: &Sitter, pin: &Pin, view: &View, trim: &mut Trim) {
    let rig = &sitter.drawing.rig;
    let is_glass = rig.finish == Finish::Glass;
    let blur = if rig.small { 0.0 } else { CAST_BLUR * view.scale };

    canvas.fill_soft(
        |lines| lines.sign(pin, &view.of_part(CAST_SHIFT, 1.0)),
        blur as f32,
        tint(CAST, if is_glass { 0.15 } else { 0.28 }),
    );
    canvas.cut(|lines| lines.sign(pin, view));

    let dye = dye(pin, canvas.bounds(), if is_glass { 0.68 } else { 1.0 });

    canvas.keep_pattern();

    if rig.finish.is_fabric() {
        trim.sew(pin, rig, view.scale);
        paint_fabric(canvas, rig.finish, pin, view, (trim, &dye));
    } else {
        canvas.paint_pattern(&mut Blend(dye));
    }

    paint_lights(canvas, rig.finish, pin, view);
}

/// A sign covered with threads, some of which stick out of its edge.
fn paint_fabric(
    canvas: &mut Canvas,
    finish: Finish,
    pin: &Pin,
    view: &View,
    (trim, dye): (&Trim, &impl Fn(f32, f32) -> Tint),
) {
    let place = view.turned([0.0; 2], SAME);
    let reach = pin.reach() + ROOM;
    let area = canvas.area().between([view.place([-reach; 2]), view.place([reach; 2])]);
    let light = if finish == Finish::Plush { fine_hair_of(&pin.colors) } else { pin.colors.rim };

    if finish == Finish::Fuzz {
        canvas.press(&trim.hem, &place, area, &mut Blend(dye));
    } else {
        canvas.press(&trim.hem, &place, area, &mut tint(pin.colors.base, 1.0));
    }

    canvas.paint_pattern(&mut Blend(dye));
    canvas.press_pattern(&trim.dark, &place, &mut tint(pin.colors.dark, 1.0));
    canvas.press_pattern(&trim.light, &place, &mut tint(light, 1.0));
}

/// The light along the edge of a badge and, if it shines, its reflections.
fn paint_lights(canvas: &mut Canvas, finish: Finish, pin: &Pin, view: &View) {
    let polish = finish.recipe().polish as f32;
    let lip = match finish {
        Finish::Glass => 0.87,
        Finish::Fuzz => 0.12,
        _ if finish.is_fabric() => 0.28,
        _ => 0.55,
    };

    canvas.fill_pattern(
        |lines| lines.sign_edge(pin, LIP_WIDTH, &view.of_part(LIP_SHIFT, 1.0)),
        &mut tint(coated(pin.colors.rim, Rgb::WHITE, 0.57), lip),
    );

    if polish > 0.0 {
        canvas.fill_pattern(
            |lines| {
                for glint in glints_of(pin.kind) {
                    lines.wire(glint, GLINT_WIDTH, view);
                }
            },
            &mut tint(Rgb::WHITE, polish * 0.88),
        );
    }
}
