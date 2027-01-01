use crate::{
    core::{
        color::Rgb,
        geometry::{Point, clamp, is_sound, middle_of, round},
    },
    look::{Look, attention_to, level_of},
    motion::pose::{Channel, Pose},
    options::Options,
    render::{
        badge::{Badge, BadgeCorner, badge_opacity},
        body::{Body, Dent, INTACT},
        eyes::{Ellipse, Face, Gaze, Ink, face_of, gaze_of},
        finishes::Finish,
        glyphs::Glyph,
        rig::Rig,
        shadow::{INSET, SCALE, Shadow, shadow_of},
        tones::Tones,
        view_box::box_for,
    },
};

/// How wide the outline of the `line` finish is.
pub(crate) const OUTLINE: f64 = 5.0;

/// What a drawing needs to know besides the pose.
#[derive(Clone, Debug)]
pub(crate) struct Moment {
    /// Both eyes, before they are put on the face.
    pub(crate) gaze: Gaze,
    pub(crate) glyph: Option<Glyph>,
    /// Seconds the bot has been alive.
    pub(crate) time: f64,
    pub(crate) dent: Dent,
    /// How far a sweep of light has crossed the body, from 0 to 1.
    pub(crate) gleam: f64,
    /// How far loose hair trails behind the body.
    pub(crate) lag: Point,
}

/// A bot at a moment of its life, ready to be drawn. It turns into an SVG
/// file, into plain shapes for a renderer of your own or, with a
/// [`Painter`](crate::Painter), into pixels.
///
/// ```
/// use botijo::{Drawing, Options, State};
///
/// let drawing = Drawing::still(&Options::new("ada").state(State::Love));
///
/// assert!(drawing.svg().starts_with("<svg"));
/// assert_eq!(drawing.shapes().body.len(), 72);
/// ```
#[derive(Clone, Debug)]
pub struct Drawing {
    pub(crate) rig: Rig,
    pub(crate) pose: Pose,
    pub(crate) moment: Moment,
    /// Side of the picture, in pixels.
    pub(crate) size: f64,
    pub(crate) label: Option<String>,
}

impl Drawing {
    /// The pose that best sums up the state of a bot.
    pub fn still(options: &Options) -> Self {
        Self::at(options, options.state.still)
    }

    /// A bot at a second of the movement of its state, without the springs and
    /// the gestures of a [`Bot`](crate::Bot).
    pub fn at(options: &Options, time: f64) -> Self {
        Self::posed(options, time, |_| {})
    }

    /// Like [`at`](Self::at), but you have the last word on the pose.
    ///
    /// ```
    /// use botijo::{Drawing, Options, Pose};
    ///
    /// let wink = Drawing::posed(&Options::new("ada"), 0.0, |pose| pose.wink = 1.0);
    /// # let _ = wink;
    /// ```
    pub fn posed(options: &Options, time: f64, change: impl FnOnce(&mut Pose)) -> Self {
        let look = Look::of(options);
        let time = if is_sound(time) { time } else { 0.0 };
        let attention = options.look_at.and_then(|point| attention_to(options.size, point));
        let usual = look.pose_at(time, level_of(options), attention);
        let mut pose = usual;

        change(&mut pose);

        for channel in Channel::ALL {
            if !is_sound(pose[*channel]) {
                pose[*channel] = usual[*channel];
            }
        }

        let moment = Moment {
            gaze: gaze_of(look.rig.traits.eyes, &pose, time, look.glyph),
            glyph: look.glyph,
            time,
            dent: INTACT,
            gleam: 0.0,
            lag: [0.0, 0.0],
        };

        Self { rig: look.rig, pose, moment, size: options.size, label: options.label.clone() }
    }

    /// Everything that can move, the way it is in this drawing.
    pub fn pose(&self) -> &Pose {
        &self.pose
    }

    /// What it is made of.
    pub fn finish(&self) -> Finish {
        self.rig.finish
    }

    pub(crate) fn body(&self) -> Body {
        Body::new(&self.rig.figure.mold, &self.pose, self.moment.time, self.moment.dent)
    }

    pub(crate) fn face(&self, body: &Body) -> Face {
        face_of(&self.rig, body, &self.pose, &self.moment.gaze, self.moment.glyph)
    }

    /// The drawing as plain shapes, for a renderer of your own. It has all but
    /// the textures and the soft lights.
    pub fn shapes(&self) -> Shapes {
        shapes_of(self)
    }
}

/// A closed outline. Each point bends the line between the middles of its two
/// sides, as [`quads`] says.
pub type Outline = Vec<Point>;

/// A drawing as plain data, where each position has the movement of the body in
/// it already.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[non_exhaustive]
pub struct Shapes {
    /// Seconds into the life of the bot, or into its state if it is not alive.
    pub time: f64,
    /// Everything that can move, the way it is here.
    pub pose: Pose,
    /// The usual 100 × 100 square, extended to fit the drawing: where it
    /// starts, across and down, and its width and height.
    pub view_box: [f64; 4],
    /// What the bot is made of.
    pub finish: Finish,
    /// Its silhouette. See [`quads`].
    pub body: Outline,
    /// Width of the stroke for the `line` finish. Zero for a filled body.
    pub line_width: f64,
    /// Left and right. An eye turned away from you is empty.
    pub eyes: [Outline; 2],
    /// White highlights in the eyes.
    pub glints: Vec<Ellipse>,
    /// Colours of the body and the eyes, with the tint of the state in them.
    pub colors: Tones,
    /// What it casts on the floor, if it does.
    pub shadow: Option<Shadow>,
    /// The sign in its corner, if there is one.
    pub badge: Option<BadgeShapes>,
}

/// A sign made of the same as the body, as plain data.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[non_exhaustive]
pub struct BadgeShapes {
    /// Which one it is.
    pub kind: Badge,
    /// The corner it follows.
    pub corner: BadgeCorner,
    /// Its middle.
    pub center: Point,
    /// Of the circle that holds all of it.
    pub radius: f64,
    /// From 0 to 1.
    pub opacity: f64,
    /// Its main shape, drawn as the body is. See [`quads`].
    pub outline: Outline,
    /// The dot of a `?`, a `!` or an `i`: its middle and its radius.
    pub dot: Option<(Point, f64)>,
    /// Space to cut out of a flat or outlined body around the sign.
    pub gap: f64,
    /// Width of the outline for the `line` finish. Zero for a filled sign.
    pub border_width: f64,
    /// Its colour before the light falls on it.
    pub color: Rgb,
    /// Its colours under the light.
    pub colors: Tones,
}

/// The curves of a closed outline: where it starts, and then the control point
/// and the end of each quadratic curve.
///
/// ```
/// use botijo::{Drawing, Options, quads};
///
/// let body = Drawing::still(&Options::new("ada")).shapes().body;
/// let (start, curves) = quads(&body).expect("a body has an edge");
/// let mut path = format!("M {} {}", start[0], start[1]);
///
/// for [control, end] in curves {
///     path += &format!(" Q {} {} {} {}", control[0], control[1], end[0], end[1]);
/// }
/// # assert!(path.ends_with(&format!("{} {}", start[0], start[1])));
/// ```
pub fn quads(outline: &[Point]) -> Option<(Point, impl Iterator<Item = [Point; 2]> + '_)> {
    let start = middle_of(*outline.last()?, *outline.first()?);
    let curves = outline.iter().enumerate().map(move |(index, point)| {
        [*point, middle_of(*point, outline[(index + 1) % outline.len()])]
    });

    Some((start, curves))
}

/// Where things go on the canvas once the body has moved.
struct Stand {
    corner: Point,
    scale: f64,
    shift: Point,
}

impl Stand {
    fn of(rig: &Rig, pose: &Pose) -> Self {
        let (corner, scale) = if rig.shadow { (INSET, SCALE) } else { ([0.0, 0.0], 1.0) };

        Self { corner, scale, shift: [pose.x, pose.y + pose.float] }
    }

    fn place(&self, [x, y]: Point) -> Point {
        let Self { corner, scale, shift } = self;

        [corner[0] + (x + shift[0]) * scale, corner[1] + (y + shift[1]) * scale]
    }

    fn outline(&self, outline: &[Point]) -> Outline {
        outline.iter().map(|point| self.place(*point)).collect()
    }
}

fn badge_shapes(drawing: &Drawing, body: &Body, face: &Face, stand: &Stand) -> Option<BadgeShapes> {
    let pin = drawing.rig.badge.as_ref()?;
    let scale = stand.scale;
    let center = stand.place(pin.place(&body.outline, &face.eyes));
    let place = |[x, y]: Point| [center[0] + x * scale, center[1] + y * scale];

    Some(BadgeShapes {
        kind: pin.kind,
        corner: pin.corner,
        center,
        radius: pin.radius * scale,
        opacity: badge_opacity(drawing.pose.puff),
        outline: pin.outline.iter().map(|point| place(*point)).collect(),
        dot: pin.dot.map(|[x, y, radius]| (place([x, y]), radius * scale)),
        gap: pin.gap * scale,
        border_width: pin.border_width * scale,
        color: pin.color,
        colors: pin.colors,
    })
}

fn shapes_of(drawing: &Drawing) -> Shapes {
    let Drawing { rig, pose, moment, .. } = drawing;
    let stand = Stand::of(rig, pose);
    let body = drawing.body();
    let face = drawing.face(&body);
    let outline = stand.outline(&body.outline);
    let badge = badge_shapes(drawing, &body, &face, &stand);
    let scale = stand.scale;
    let shadow = rig.shadow.then(|| {
        let shadow = shadow_of(rig, pose);

        Shadow {
            cx: INSET[0] + shadow.cx * scale,
            cy: INSET[1] + shadow.cy * scale,
            rx: shadow.rx * scale,
            ry: shadow.ry * scale,
            opacity: shadow.opacity,
        }
    });
    let line_width = if rig.finish == Finish::Line { OUTLINE * scale } else { 0.0 };
    let recipe = rig.finish.recipe();
    let has_glints = recipe.fabric || recipe.polish > 0.0;
    let mut bounds: Vec<Point> = outline.clone();

    if let Some(BadgeShapes { center: [x, y], .. }) = badge {
        let reach = rig.badge.as_ref().map_or(0.0, |pin| pin.reach() * scale);

        bounds.extend([[x - reach, y - reach], [x + reach, y + reach]]);
    }

    if let Some(Shadow { cx, cy, rx, ry, .. }) = shadow {
        bounds.extend([[cx - rx, cy - ry], [cx + rx, cy + ry]]);
    }

    Shapes {
        time: moment.time,
        pose: *pose,
        view_box: box_for(bounds.into_iter().flatten(), line_width / 2.0),
        finish: rig.finish,
        body: outline,
        line_width,
        eyes: [stand.outline(&face.eyes[0]), stand.outline(&face.eyes[1])],
        glints: face
            .glints
            .iter()
            .filter(|_| has_glints)
            .map(|glint| {
                let [cx, cy] = stand.place([glint.cx, glint.cy]);

                Ellipse { cx, cy, rx: glint.rx * scale, ry: glint.ry * scale }
            })
            .collect(),
        colors: Tones {
            ink: match face.ink {
                Ink::Color(ink) => ink,
                Ink::Text => Rgb::BLACK,
            },
            ..rig.tones
        },
        shadow,
        badge,
    }
}

/// How visible the light inside a body is.
pub(crate) fn glow_of(pose: &Pose) -> f64 {
    round(clamp(pose.glow, 0.0, 1.0))
}
