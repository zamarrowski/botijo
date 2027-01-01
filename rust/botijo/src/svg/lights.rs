use super::{
    nodes::{attrs, stroke_attrs, url},
    scene::Scene,
};
use crate::render::{
    fabric::{Folds, folds_of},
    finishes::Finish,
    fuzz::HALO,
};

impl Scene<'_> {
    /// The soft light and shade along the edge that make a body look round.
    pub(super) fn lights(&mut self) {
        if self.recipe.fabric { self.folds() } else { self.edge() }
    }

    fn edge(&mut self) {
        let small = self.rig.small;
        let blur = |filter: &'static str| (!small).then_some(filter);

        self.outline(&attrs![
            "stroke" => url!("r"),
            "stroke-width" => if small { 11.0 } else { 17.0 },
            "stroke-opacity" => self.recipe.rim * if small { 0.6 } else { 1.0 },
            "filter" => blur(url!("f")),
        ]);
        self.outline(&attrs![
            "stroke" => url!("e"),
            "stroke-width" => 5.0,
            "stroke-opacity" => self.recipe.edge * if small { 0.7 } else { 1.0 },
            "filter" => blur(url!("h")),
        ]);
    }

    fn halo(&mut self) {
        for light in HALO {
            self.outline(&stroke_attrs(light));
        }
    }

    fn folds(&mut self) {
        let Folds { widths, opacity } = folds_of(self.rig.finish, self.rig.small);

        self.tag_with("g", &attrs!["stroke" => url!("r"), "stroke-opacity" => opacity], |scene| {
            for width in widths {
                scene.outline(&attrs!["stroke-width" => *width]);
            }
        });

        if self.rig.finish == Finish::Fuzz {
            self.live_with("shine", "g", &[], Self::halo);
        }
    }
}
