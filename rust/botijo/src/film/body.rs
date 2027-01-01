use super::{
    movement::Movement,
    outline_part::{anchor_part, place_part},
    part::Part,
    track::Reel,
};
use crate::svg::nodes::{href, tag, url};

/// The copy of the outline that has the colour of a body. Its light comes
/// next, in a group that clips it.
const COPY: &str = concat!("<use href=\"", href!("p"), "\" fill=\"", url!("b"), "\"/>");
/// The same colour everywhere, to be clipped with the light.
const COLOR: &str = concat!("<path fill=\"", url!("b"), "\" d=\"M-99-99H99V99H-99\"/>");
const GLOW: [&str; 2] = ["cx=\"50\" cy=\"50\" r=\"50\"", "r=\"99\""];
const GLEAM: &str = "<path data-b=\"gleam\"";

fn group(Part { attrs, animations }: Part, content: &str) -> String {
    tag("g", &attrs, &(animations + content))
}

/// The light goes along with the body, all but what sweeps over it.
fn light_of(light: &str, movement: &Movement, reel: &Reel) -> String {
    let [usual, large] = GLOW;
    let light = light.replace(usual, large);

    match light.find(GLEAM).map(|at| light.split_at(at)) {
        Some((light, gleam)) => {
            light.to_owned() + &group(anchor_part("transform", movement, reel), gleam)
        }
        None => light,
    }
}

/// Moves the colour of a body, its light and what clips them in one piece. On
/// their own, some browsers show the clip a frame later than the rest.
pub(super) fn unite(scene: String, movement: &Movement, reel: &Reel) -> String {
    let parts = scene.split_once(COPY).and_then(|(before, rest)| {
        let (clip, rest) = rest.split_once('>')?;
        let (light, after) = rest.split_once("</g>")?;

        Some([before, clip, light, after])
    });
    let Some([before, clip, light, after]) = parts else { return scene };
    let light = light_of(light, movement, reel);
    let body = group(place_part(movement, reel), &format!("{clip}>{COLOR}{light}</g>"));

    [before, &body, after].concat()
}
