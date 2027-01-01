use super::{
    movement::{BEND, Movement},
    outline::{Outline, write_path},
    part::Part,
    track::{Reel, Track},
    transforms::{Trip, Way, transform_part},
};

const SLIP: f64 = 0.07;
const DIM: f64 = 0.5;

fn reach_of(shapes: &[Outline]) -> f64 {
    shapes[0].iter().map(|[x, y]| x.hypot(*y)).fold(f64::NEG_INFINITY, f64::max)
}

/// The shape of an outline, which never changes if it can be helped. `close` is
/// how its path ends.
pub(super) fn shape_part(
    Movement { shapes, .. }: &Movement,
    reel: &Reel,
    close: &str,
    tolerance: f64,
) -> Part {
    let frames = shapes.as_slice().into();
    let bend = Track { attribute: "d", kind: None, frames, tolerance };
    let mut now = String::new();
    let animations = if shapes.len() > 1 {
        bend.animation(reel, false, |text, outline| write_path(text, outline, close))
    } else {
        String::new()
    };

    write_path(&mut now, &shapes[0], close);

    Part::new("d", now, animations)
}

/// Takes a shape to its place.
pub(super) fn place_part(Movement { shapes, placements }: &Movement, reel: &Reel) -> Part {
    let trip = Trip { way: Way::There, placements, slip: SLIP, reach: reach_of(shapes) };

    transform_part("transform", &trip, reel)
}

/// An outline, as a shape and where it goes.
pub(super) fn outline_part(movement: &Movement, reel: &Reel) -> Part {
    place_part(movement, reel).and(shape_part(movement, reel, "z", BEND))
}

/// Keeps something where it was, however the shape that carries it moves.
pub(super) fn anchor_part(
    attribute: &'static str,
    Movement { shapes, placements }: &Movement,
    reel: &Reel,
) -> Part {
    let trip = Trip { way: Way::Back, placements, slip: DIM, reach: reach_of(shapes) };

    transform_part(attribute, &trip, reel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{core::geometry::TAU, film::movement::Placement, svg::nodes::attrs};

    const REST: Placement =
        Placement { spot: [50.0, 50.0], turn: 0.0, skew: 0.0, stretch: [1.0, 1.0] };

    fn reel() -> Reel {
        Reel { seconds: 1.0, times: vec![0.0, 0.5, 1.0] }
    }

    fn square(width: f64) -> Outline {
        vec![[-width, -10.0], [width, -10.0], [width, 10.0], [-width, 10.0]]
    }

    fn stiff(placements: [Placement; 3]) -> Movement {
        Movement { shapes: vec![square(10.0)], placements: placements.to_vec() }
    }

    fn kinds_in(markup: &str) -> Vec<&str> {
        markup
            .split(" type=\"")
            .skip(1)
            .filter_map(|rest| rest.split_once('"').map(|(kind, _)| kind))
            .collect()
    }

    #[test]
    fn should_not_animate_an_outline_that_stays_still() {
        assert_eq!(
            outline_part(&stiff([REST; 3]), &reel()),
            Part::still(attrs![
                "transform" => "translate(50 50)",
                "d" => "M-10 0q0-10 10-10t10 10-10 10-10-10z",
            ])
        );
    }

    #[test]
    fn should_only_animate_the_transforms_that_change() {
        let turning = stiff([REST, Placement { turn: 1.0, ..REST }, REST]);
        let leaning = stiff([
            Placement { skew: 0.3, ..REST },
            Placement { stretch: [1.2, 0.8], ..REST },
            REST,
        ]);

        assert_eq!(kinds_in(&outline_part(&turning, &reel()).animations), ["translate", "rotate"]);
        assert_eq!(
            kinds_in(&outline_part(&leaning, &reel()).animations),
            ["translate", "skewX", "scale"]
        );
    }

    #[test]
    fn should_start_where_the_first_frame_is() {
        let turned = Placement { turn: TAU / 4.0, ..REST };
        let Part { attrs, animations } = outline_part(&stiff([turned, REST, turned]), &reel());

        assert_eq!(attrs[0], ("transform", "translate(50 50)rotate(90)".into()));
        assert!(animations.contains("type=\"rotate\" additive=\"sum\""));
        assert!(animations.contains("values=\"90;0;90\""));
    }

    #[test]
    fn should_bend_an_outline_in_its_place() {
        let shapes = vec![square(10.0), square(7.0), square(10.0)];
        let bending = Movement { shapes, placements: vec![REST; 3] };
        let Part { animations, .. } = outline_part(&bending, &reel());

        assert_eq!(kinds_in(&animations), [""; 0]);
        assert!(animations.starts_with("<animate attributeName=\"d\""));
    }

    #[test]
    fn should_undo_each_step_of_a_body_from_the_last_to_the_first() {
        let moved = Placement { turn: 1.0, skew: 0.3, stretch: [0.5, 0.8], ..REST };
        let Part { animations, .. } =
            anchor_part("gradientTransform", &stiff([REST, moved, REST]), &reel());

        assert_eq!(kinds_in(&animations), ["scale", "skewX", "rotate", "translate"]);
        assert!(animations.contains("values=\"1 1;2 1.25;1 1\""));
    }

    #[test]
    fn should_not_lose_the_light_of_a_body_that_shrinks_to_nothing() {
        let sizes = [1.0, 0.0, 0.5].map(|size| Placement { stretch: [size; 2], ..REST });
        let Part { animations, .. } = anchor_part("gradientTransform", &stiff(sizes), &reel());

        assert!(animations.contains("values=\"1 1;1 1;2 2\""), "{animations}");
    }

    #[test]
    fn should_keep_the_light_where_it_was_while_the_body_turns() {
        let turned = Placement { turn: TAU / 2.0, ..REST };
        let Part { attrs, animations } =
            anchor_part("gradientTransform", &stiff([REST, turned, turned]), &reel());

        assert_eq!(attrs, attrs!["gradientTransform" => "rotate(0)translate(-50 -50)"]);
        assert_eq!(kinds_in(&animations), ["rotate", "translate"]);
        assert!(animations.contains("values=\"0;-180;-180\""));
        assert_eq!(anchor_part("transform", &stiff([REST; 3]), &reel()).animations, "");
    }
}
