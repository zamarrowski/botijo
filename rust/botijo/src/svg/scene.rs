use super::{
    fabric::LAYERS,
    nodes::{Attr, Frame, attrs, begin, begin_part, end, href, id, stroke_attrs, url},
};
use crate::{
    drawing::OUTLINE,
    render::{
        fabric::{Hollow, hollow_of},
        finishes::{Finish, Recipe},
        fur::{SHEEN, patches_of},
        fuzz::{fuzz_stroke, rings_of},
        rig::Rig,
        shadow::{INSET, SCALE},
    },
};

/// What sweeps over a body when it shines.
const GLEAM: &str = "M-40 -10H-6L-36 110H-70Z";

/// Writes a drawing out of its frame, one tag after another.
pub(super) struct Scene<'a> {
    pub(super) rig: &'a Rig,
    pub(super) frame: &'a Frame,
    pub(super) recipe: Recipe,
    text: String,
}

/// What is always the same in a tag comes with it, and what changes as the bot
/// moves comes from its frame.
impl Scene<'_> {
    pub(super) fn has(&self, part: &str) -> bool {
        self.frame.get(part).is_some()
    }

    /// Something with nothing in it.
    pub(super) fn tag(&mut self, name: &str, attrs: &[Attr]) {
        self.tag_with(name, attrs, |_| {});
    }

    /// Something with more inside.
    pub(super) fn tag_with(&mut self, name: &str, attrs: &[Attr], fill: impl FnOnce(&mut Self)) {
        begin(&mut self.text, name, attrs);
        self.fill(name, fill);
    }

    /// A part of the drawing that changes as the bot moves.
    pub(super) fn live(&mut self, part: &'static str, name: &str, attrs: &[Attr]) {
        self.live_with(part, name, attrs, |_| {});
    }

    /// A part that changes, with more inside.
    pub(super) fn live_with(
        &mut self,
        part: &'static str,
        name: &str,
        attrs: &[Attr],
        fill: impl FnOnce(&mut Self),
    ) {
        let now = self.frame.get(part).map_or(&[][..], |now| now);

        begin_part(&mut self.text, name, (part, now), attrs);
        self.fill(name, fill);
    }

    fn fill(&mut self, name: &str, fill: impl FnOnce(&mut Self)) {
        self.text.push('>');

        let start = self.text.len();

        fill(self);
        end(&mut self.text, name, start);
    }

    /// The edge of the body once more. What makes a body look round needs it
    /// many times, so there it is only written once.
    pub(super) fn outline(&mut self, attrs: &[Attr]) {
        if self.recipe.rim > 0.0 {
            begin(&mut self.text, "use", attrs!["href" => href!("p")].iter().chain(attrs));
            self.fill("use", |_| {});
        } else {
            self.live("skin", "path", attrs);
        }
    }
}

/// Everything there is to see.
impl Scene<'_> {
    fn bot(&mut self) {
        let rig = self.rig;

        self.live_with("bot", "g", &[], |scene| {
            if rig.badge.as_ref().is_some_and(|pin| pin.gap > 0.0) {
                scene.tag_with("g", &attrs!["mask" => url!("gap")], Self::body);
            } else {
                scene.body();
            }

            scene.eyes();

            if let Some(pin) = &rig.badge {
                scene.badge(pin);
            }
        });
    }

    fn body(&mut self) {
        let Recipe { rim, polish, fabric, .. } = self.recipe;

        if fabric {
            self.fabric();

            return;
        }

        self.skin();

        if rim > 0.0 {
            self.volume();
        }

        if polish > 0.0 {
            self.polish(polish);
        }
    }

    fn skin(&mut self) {
        let paint = url!("b");

        if self.rig.finish == Finish::Line {
            self.outline(&attrs!["fill" => "none", "stroke" => paint, "stroke-width" => OUTLINE]);
        } else {
            self.outline(&attrs!["fill" => paint]);
        }
    }

    /// All the lights that a smooth body has inside of its edge.
    fn volume(&mut self) {
        let clip = attrs!["clip-path" => url!("c"), "fill" => "none"];

        self.tag_with("g", &clip, |scene| {
            if scene.has("light") {
                let light = attrs!["cx" => 50.0, "cy" => 50.0, "r" => 50.0, "fill" => url!("l")];

                scene.live("light", "circle", &light);
            }

            scene.lights();

            if scene.has("gleam") {
                scene.live("gleam", "path", &attrs!["d" => GLEAM, "fill" => url!("g")]);
            }
        });
    }

    fn polish(&mut self, polish: f64) {
        self.live("streak", "path", &attrs!["fill" => url!("s"), "fill-opacity" => polish]);
        self.live("spot", "circle", &attrs!["fill" => "#fff", "fill-opacity" => polish * 0.7]);
    }

    /// The dye, the texture and on top of it what makes the body look round. A
    /// mask only hides: what sticks out of it would still take the pointer.
    fn fabric(&mut self) {
        if self.rig.finish == Finish::Crochet {
            let clip = attrs!["clip-path" => url!("c"), "fill" => "none"];

            self.live_with("hide", "g", &clip, |scene| {
                scene.live_with("ground", "g", &[], Self::sheet);
                scene.yarn();
                scene.glow();
                scene.lights();
            });

            return;
        }

        let mask = attrs!["mask" => url!("c"), "fill" => "none", "pointer-events" => "none"];
        let dye = attrs!["fill" => url!("b"), "pointer-events" => "auto"];
        let has_felt = self.rig.finish == Finish::Fuzz && !self.rig.small;

        self.live_with("hide", "g", &mask, |scene| {
            scene.tag_with("g", &dye, Self::sheet);

            if has_felt {
                scene.felt();
            }

            scene.live_with("pelt", "g", &[], Self::coat);
            scene.glow();
            scene.lights();
        });
    }

    /// As much fabric as the body takes, in the colour of whatever it is in.
    pub(super) fn sheet(&mut self) {
        self.live("fabric", "rect", &[]);
    }

    /// The light inside a body made of fabric.
    fn glow(&mut self) {
        if self.has("light") {
            self.live_with("light", "g", &attrs!["fill" => url!("l")], Self::sheet);
        }
    }

    /// Hair or fluff in several layers, which slide over each other.
    fn coat(&mut self) {
        let small = self.rig.small;

        if self.rig.finish == Finish::Fuzz {
            self.live_with("shine", "g", &stroke_attrs(fuzz_stroke(small)), |scene| {
                scene.layers(rings_of(small), Self::fluff);
            });
        } else {
            self.live_with("shine", "g", &attrs!["stroke-opacity" => SHEEN], |scene| {
                scene.layers(patches_of(small), Self::hair);
            });
        }
    }

    fn layers<T>(&mut self, layers: [T; 3], draw: impl Fn(&mut Self, T)) {
        for (part, layer) in LAYERS.into_iter().zip(layers) {
            self.live_with(part, "g", &[], |scene| draw(scene, layer));
        }
    }

    fn eyes(&mut self) {
        let Recipe { polish, fabric, .. } = self.recipe;

        if fabric {
            self.hollow();
            self.tag_with("g", &attrs!["id" => id!("y")], Self::eye_paths);
        } else {
            self.eye_paths();
        }

        if fabric || polish > 0.0 {
            self.live("sparks", "path", &attrs!["fill" => "#fff", "fill-opacity" => 0.95]);
        }
    }

    fn eye_paths(&mut self) {
        self.live("eyeL", "path", &[]);
        self.live("eyeR", "path", &[]);
    }

    /// Where the eyes sink into a fabric, it gets darker around them.
    fn hollow(&mut self) {
        let Hollow { stroke, blur } = hollow_of(self.rig.small);
        let shade = attrs![
            "fill-opacity" => 0.0,
            "stroke-width" => stroke.width,
            "opacity" => stroke.opacity,
            "filter" => blur.map(|_| url!("f")),
        ];

        self.live_with("shade", "g", &shade, |scene| {
            scene.tag("use", &attrs!["href" => href!("y")]);
        });
    }
}

/// Draws a frame from scratch. A light that is not in it is not drawn.
///
/// Its ids begin with [`PLACEHOLDER`](super::nodes::PLACEHOLDER), to be changed
/// once the drawing is done.
pub(crate) fn scene_markup(rig: &Rig, frame: &Frame) -> String {
    let text = String::with_capacity(8192);
    let mut scene = Scene { rig, frame, recipe: rig.finish.recipe(), text };

    scene.defs();

    if rig.shadow {
        let [right, down] = INSET;
        let room = format!("translate({right} {down}) scale({SCALE})");

        scene.tag_with("g", &attrs!["transform" => room], |scene| {
            scene.live("shadow", "ellipse", &attrs!["fill" => url!("d")]);
            scene.bot();
        });
    } else {
        scene.bot();
    }

    scene.text
}
