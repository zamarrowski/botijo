use std::sync::LazyLock;

use super::{
    nodes::{Attrs, attrs, href},
    numbers::sharp,
    path::{from_to, write_all},
    scene::Scene,
};
use crate::{
    core::geometry::Point,
    render::fur::{Lock, Patch, Tuft, WISP, coat_of, patches_of, tuft_of},
};

fn locks_path(locks: &[Lock]) -> String {
    let mut path = String::with_capacity(locks.len() * 64);

    for lock in locks {
        let steps: Vec<Point> = lock.windows(2).map(|ends| from_to(ends[0], ends[1])).collect();

        path.push('M');
        write_all(&mut path, &lock[..1]);
        path.push('l');
        write_all(&mut path, &steps);
    }

    path
}

/// The hair of every plush, which is only written once.
pub(super) fn coat_path(small: bool) -> &'static str {
    static COAT: LazyLock<String> = LazyLock::new(|| locks_path(coat_of(false)));
    static SMALL_COAT: LazyLock<String> = LazyLock::new(|| locks_path(coat_of(true)));

    if small { &SMALL_COAT } else { &COAT }
}

/// An outline with straight sides.
fn sharp_path(outline: &[Point]) -> String {
    let mut path = "M".to_owned();

    for (index, number) in outline.as_flattened().iter().enumerate() {
        if index > 0 && *number >= 0.0 {
            path.push(' ');
        }

        path.push_str(&sharp(*number));
    }

    path
}

/// The hairs of the edge, which are also only written once. Small ones are the
/// same, only larger.
pub(super) fn tuft(small: bool) -> Attrs {
    static TUFT: LazyLock<String> = LazyLock::new(|| sharp_path(tuft_of(false).outline));

    dressed(tuft_of(small), &TUFT)
}

/// Those that swing loose.
pub(super) fn wisp() -> Attrs {
    static LONG: LazyLock<String> = LazyLock::new(|| sharp_path(WISP.outline));

    dressed(WISP, &LONG)
}

fn dressed(Tuft { scale, opacity, .. }: Tuft, path: &'static str) -> Attrs {
    attrs![
        "d" => path,
        "transform" => (scale != 1.0).then(|| format!("scale({scale})")),
        "fill-opacity" => (opacity < 1.0).then_some(opacity),
    ]
    .into()
}

impl Scene<'_> {
    /// Hair that is drawn over and over, each time turned a bit more.
    pub(super) fn hair(&mut self, Patch { scale, thick, turns }: Patch) {
        let attrs = attrs!["transform" => format!("scale({scale})"), "stroke-width" => thick];

        self.tag_with("g", &attrs, |scene| {
            for turn in turns {
                let turn = format!("rotate({turn})");

                scene.tag("use", &attrs!["href" => href!("h"), "transform" => turn]);
            }
        });
    }

    /// All the hair of a coat, in the middle of whatever wears it.
    pub(super) fn hairs(&mut self) {
        for patch in patches_of(self.rig.small) {
            self.hair(patch);
        }
    }
}
