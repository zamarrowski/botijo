//! Bodies of your own, whatever they are made of.

use botijo::{Drawing, Options, Part, Point, Shape, ShapeDefinition, define_shape};

/// Numbers that look random, and are the same every time.
fn dice(seed: u32) -> impl FnMut(f64, f64) -> f64 {
    let mut state = seed.wrapping_mul(2_654_435_769) | 1;

    move |from, to| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;

        from + (to - from) * f64::from(state) / f64::from(u32::MAX)
    }
}

/// Fails unless the body can be drawn with both of its eyes on it.
fn check(definition: &ShapeDefinition) {
    let mold = define_shape(definition);
    let shapes = Drawing::still(&Options::new("ada").shape(mold)).shapes();
    let span = |outline: &[Point], axis: usize| {
        let places = || outline.iter().map(|point| point[axis]);

        [places().fold(f64::MAX, f64::min), places().fold(f64::MIN, f64::max)]
    };

    for axis in [0, 1] {
        let [from, to] = span(&shapes.body, axis);

        assert!(from >= 0.0 && to <= 100.0 && to - from > 10.0, "{definition:?}: {from} to {to}");

        for eye in &shapes.eyes {
            assert!(!eye.is_empty(), "{definition:?} has no eyes");

            let [start, end] = span(eye, axis);

            assert!(start > from && end < to, "{definition:?}: eyes out of it");
        }
    }
}

#[test]
fn should_find_room_for_the_eyes_in_any_handful_of_balls() {
    for seed in 1..400 {
        let mut any = dice(seed);
        let count = any(1.0, 7.0) as usize;
        let parts: Vec<Part> = (0..count)
            .map(|_| Part::from([any(-50.0, 50.0), any(-50.0, 50.0), any(2.0, 30.0)]))
            .collect();
        let definition = ShapeDefinition::parts(parts).softness(any(0.0, 12.0));

        check(&definition);
    }
}

#[test]
fn should_put_up_with_odd_definitions() {
    let (nan, infinity) = (f64::NAN, f64::INFINITY);
    let square: [Point; 4] = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
    let odd = [
        ShapeDefinition::parts([Part::from([0.0, 0.0, 20.0])]).softness(nan),
        ShapeDefinition::parts([Part::from([0.0, 0.0, 20.0])]).softness(infinity),
        ShapeDefinition::parts([Part::from([0.0, 0.0, 20.0])]).softness(-4.0),
        ShapeDefinition::parts([Part::from([nan, 0.0, 20.0]), Part::from([0.0, 0.0, infinity])]),
        ShapeDefinition::parts([Part::from([0.0, 0.0, 0.0]), Part::from([1.0, 1.0, -3.0])]),
        ShapeDefinition::parts([Part::from([1e300, 0.0, 1.0]), Part::from([-1e300, 0.0, 1.0])]),
        ShapeDefinition::parts([Part::from([0.0, 0.0, 1e300])]),
        ShapeDefinition::parts([Part::from([0.0, 0.0, 9.0]), Part::from([1e12, 0.0, 9.0])]),
        ShapeDefinition::parts(Vec::<Part>::new()),
        ShapeDefinition::contour([]),
        ShapeDefinition::contour([[nan, nan], [1.0, infinity], [3.0, 4.0]]),
        ShapeDefinition::contour([[5.0, 5.0]; 9]),
        ShapeDefinition::contour([[1e300, 0.0], [0.0, 1e300], [-1e300, 0.0], [0.0, -1e300]]),
        ShapeDefinition::contour(square).center([nan, 3.0]),
        ShapeDefinition::contour(square).center([500.0, 500.0]),
        ShapeDefinition::radii([]),
        ShapeDefinition::radii([nan, 1.0, 2.0]),
        ShapeDefinition::radii([infinity, 1.0, 2.0]),
        ShapeDefinition::radii([-1.0, -2.0, -3.0]),
        ShapeDefinition::radii([0.0; 72]),
        ShapeDefinition::radii([1e300, 1.0, 1e-300]),
    ];

    for definition in odd {
        check(&definition);
    }
}

#[test]
fn should_draw_every_built_in_shape() {
    for shape in Shape::ALL {
        let shapes = Drawing::still(&Options::new("ada").shape(*shape)).shapes();
        let [left, top, width, height] = shapes.view_box;

        assert_eq!([left, top, width, height], [0.0, 0.0, 100.0, 100.0], "{shape}");
        assert!(shapes.body.iter().flatten().all(|place| (0.0..=100.0).contains(place)), "{shape}");
    }
}
