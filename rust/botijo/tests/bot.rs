//! What a living bot does, seen from outside.

use std::f64::consts::PI;

use botijo::{
    Animate, Badge, Bot, Channel, Color, Drawing, Eyes, Finish, Gesture, GestureSpec, Options,
    Point, Rgb, Shape, State, StateSpec,
};

const FRAME: f64 = 1.0 / 60.0;
/// How hard a cheer takes off, or lands, in units per frame. Nothing pushes
/// harder.
const TAKE_OFF: f64 = 6.5;

fn ada() -> Options {
    Options::new("ada")
}

/// A bot that does nothing until something happens to it.
fn resting() -> Options {
    ada().animate(Animate::Hover)
}

fn run(bot: &mut Bot, frames: usize) {
    for _ in 0..frames {
        bot.advance(FRAME);
    }
}

fn body_of(bot: &Bot) -> Vec<Point> {
    bot.drawing().shapes().body
}

fn height_of(bot: &Bot) -> f64 {
    bot.drawing().pose().y
}

/// The middle of both eyes, across and down.
fn gaze_of(drawing: &Drawing) -> Point {
    let eyes = drawing.shapes().eyes.concat();
    let middle = |axis: usize| eyes.iter().map(|eye| eye[axis]).sum::<f64>() / eyes.len() as f64;

    [middle(0), middle(1)]
}

fn longest_step(before: &[Point], after: &[Point]) -> f64 {
    before
        .iter()
        .zip(after)
        .map(|(from, to)| (to[0] - from[0]).hypot(to[1] - from[1]))
        .fold(0.0, f64::max)
}

/// How wide and how high the body is.
fn sides_of(bot: &Bot) -> [f64; 2] {
    let body = body_of(bot);

    [0, 1].map(|axis| {
        let places = || body.iter().map(|point| point[axis]);

        places().fold(f64::MIN, f64::max) - places().fold(f64::MAX, f64::min)
    })
}

fn is_drawable(bot: &Bot) -> bool {
    let shapes = bot.drawing().shapes();
    let numbers = shapes.body.iter().chain(shapes.eyes.iter().flatten()).flatten();

    numbers.chain(&shapes.view_box).all(|value| value.is_finite())
}

/// The most that a point turns off its way in a frame once something happens.
fn jolt_after(bot: &mut Bot, happen: impl FnOnce(&mut Bot)) -> f64 {
    let mut bodies = vec![body_of(bot)];

    run(bot, 1);
    bodies.push(body_of(bot));
    happen(bot);

    for _ in 0..60 {
        run(bot, 1);
        bodies.push(body_of(bot));
    }

    let jolts = bodies.windows(3).map(|bodies| {
        let expected: Vec<Point> = bodies[0]
            .iter()
            .zip(&bodies[1])
            .map(|(before, now)| [now[0] * 2.0 - before[0], now[1] * 2.0 - before[1]])
            .collect();

        longest_step(&expected, &bodies[2])
    });

    jolts.fold(0.0, f64::max)
}

#[test]
fn should_begin_as_its_still_drawing() {
    for state in State::ALL {
        let options = ada().state(*state).badge(Badge::Info).look_at([400.0, 10.0]);
        let still = Drawing::still(&options).shapes();

        assert_eq!(Bot::new(options).drawing().shapes(), still, "{state}");
    }
}

#[test]
fn should_never_cut_to_or_from_a_state() {
    for state in State::ALL {
        let mut bot = Bot::new(ada().state(State::Sad));

        run(&mut bot, 20);

        let arrival = jolt_after(&mut bot, |bot| bot.update(ada().state(*state)));
        let farewell = jolt_after(&mut bot, |bot| bot.update(ada().state(State::Angry)));

        assert!(arrival.max(farewell) > 0.2, "{state} does nothing");
        assert!(arrival.max(farewell) < TAKE_OFF, "{state}: {arrival}, {farewell}");
    }
}

#[test]
fn should_never_cut_a_gesture_halfway() {
    for gesture in Gesture::ALL {
        let seconds = GestureSpec::from(*gesture).seconds;

        for (part, state) in
            [(0.25, State::Sleeping), (0.5, State::Thinking), (0.75, State::Sleeping)]
        {
            let midway = (seconds / FRAME * part).round() as usize;
            let mut bot = Bot::new(ada());

            bot.play(*gesture);
            run(&mut bot, midway);

            let jolt = jolt_after(&mut bot, |bot| bot.play(Gesture::Sigh));
            assert!(jolt < TAKE_OFF, "{gesture} at {part} and a sigh: {jolt}");

            run(&mut bot, 60);
            bot.play(*gesture);
            run(&mut bot, midway);

            let jolt = jolt_after(&mut bot, |bot| bot.update(ada().state(state)));
            assert!(jolt < TAKE_OFF, "{gesture} at {part} and {state}: {jolt}");
        }
    }
}

#[test]
fn should_melt_from_one_shape_and_colour_into_others() {
    let mut bot = Bot::new(ada().shape(Shape::Star).color(Color::Sky));
    let before = body_of(&bot);

    bot.update(ada().shape(Shape::Cloud).color(Color::Cherry));
    run(&mut bot, 1);
    assert!(longest_step(&before, &body_of(&bot)) < 4.0);

    run(&mut bot, 6);

    let halfway = bot.drawing().shapes().colors;
    let [sky, cherry] = [Color::Sky, Color::Cherry]
        .map(|color| Drawing::still(&ada().color(color)).shapes().colors);

    assert!(halfway != sky && halfway != cherry);

    run(&mut bot, 200);
    assert_eq!(bot.drawing().shapes().colors, cherry);
    assert!(longest_step(&before, &body_of(&bot)) > 8.0);
}

#[test]
fn should_jump_and_land_when_it_hops() {
    let mut bot = Bot::new(ada());

    run(&mut bot, 20);
    bot.play(Gesture::Hop);
    run(&mut bot, 10);
    assert!(height_of(&bot) < -5.0);

    run(&mut bot, 80);
    assert_eq!(height_of(&bot), 0.0);
}

#[test]
fn should_finish_a_turn_before_it_starts_another() {
    let mut bot = Bot::new(ada());

    bot.play(Gesture::Spin);
    run(&mut bot, 27);
    assert!(bot.drawing().shapes().eyes[1].is_empty(), "it does not show its back");

    bot.play(Gesture::Spin);
    run(&mut bot, 1);
    assert!(bot.drawing().shapes().eyes[1].is_empty(), "it has started over");

    run(&mut bot, 60);
    assert_ne!(bot.drawing().shapes().eyes[1], [] as [[f64; 2]; 0]);
}

#[test]
fn should_stay_in_one_piece_whatever_it_is_told_to_do() {
    for gesture in Gesture::ALL {
        let mut bot = Bot::new(ada().shape(Shape::Circle));

        for _ in 0..120 {
            bot.play(*gesture);
            run(&mut bot, 1);

            let sides = sides_of(&bot);
            let smallest = if *gesture == Gesture::Pop { 0.0 } else { 48.0 };

            assert!(height_of(&bot) > -45.0, "{gesture} flies away");
            assert!(sides[0].max(sides[1]) < 110.0, "{gesture}: {sides:?}");
            assert!(sides[0].min(sides[1]) >= smallest, "{gesture}: {sides:?}");
        }
    }
}

#[test]
fn should_stay_in_one_piece_when_it_becomes_someone_else_all_the_time() {
    let mut bot = Bot::new(ada());

    for frame in 0..120 {
        let state = [State::Success, State::Surprised][frame % 2];

        bot.update(Options::new(format!("ada {frame}")).state(state));
        run(&mut bot, 1);

        assert!(height_of(&bot) > -45.0);

        for [x, y] in body_of(&bot) {
            assert!((-15.0..115.0).contains(&x), "{x} at frame {frame}");
            assert!((-60.0..115.0).contains(&y), "{y} at frame {frame}");
        }
    }
}

#[test]
fn should_repeat_a_gesture_while_the_state_lasts() {
    let state = StateSpec::new("bouncy").every(Gesture::Hop, 1.5);
    let mut bot = Bot::new(ada().state(state));
    let mut jumps = 0;
    let mut is_grounded = true;

    for _ in 0..(60 * 5) {
        run(&mut bot, 1);

        let is_airborne = height_of(&bot) < -5.0;

        jumps += usize::from(is_airborne && is_grounded);
        is_grounded = !is_airborne;
    }

    assert_eq!(jumps, 3);
}

#[test]
fn should_survive_odd_gestures() {
    let odd = [
        GestureSpec::new(0.0),
        GestureSpec::new(-1.0),
        GestureSpec::new(f64::NAN).kick(Channel::Y, -200.0),
        GestureSpec::new(f64::INFINITY).spins(1),
        GestureSpec::new(1.0).track(Channel::X, []).track(Channel::Puff, [f64::NAN, 1.0]),
        GestureSpec::new(1.0).kick(Channel::Y, f64::NAN).kick(Channel::Puff, f64::INFINITY),
        GestureSpec::new(1.0).motion(|pose, _| pose.yaw = f64::NAN),
    ];

    for gesture in odd {
        let mut bot = Bot::new(ada());

        bot.play(gesture.clone());
        run(&mut bot, 90);
        assert!(is_drawable(&bot), "{gesture:?}");
    }
}

#[test]
fn should_survive_odd_states() {
    let odd = [
        StateSpec::new("breathless").breath(0.0, 0.0),
        StateSpec::new("deep").breath(f64::INFINITY, 3.0),
        StateSpec::new("ageless").still(f64::NAN),
        StateSpec::new("ancient").still(f64::INFINITY),
        StateSpec::new("lost").pose([(Channel::Yaw, f64::NAN), (Channel::Puff, f64::INFINITY)]),
        // There is nothing to divide by when it begins.
        StateSpec::new("sway").motion(|pose, beat| pose.tilt += beat.since.sin() / beat.since),
        StateSpec::new("furious").tint(Color::Cherry, f64::INFINITY),
        StateSpec::new("cold").tint(Color::Sky, f64::NAN),
    ];
    let usual = body_of(&Bot::new(ada()));

    for state in odd {
        for animate in [Animate::Always, Animate::Hover] {
            let options = ada().color(Rgb::hex(0x80_80_80)).state(state.clone()).animate(animate);
            let mut bot = Bot::new(options);

            assert!(is_drawable(&bot), "{state:?}");
            run(&mut bot, 30);
            assert!(is_drawable(&bot), "{state:?} after a while");

            bot.update(ada());
            run(&mut bot, 300);
            assert!(longest_step(&usual, &body_of(&bot)) < 3.0, "{state:?} leaves something");
        }
    }
}

#[test]
fn should_go_on_with_a_state_that_is_written_on_every_frame() {
    let write = || {
        let enter = GestureSpec::new(0.6).motion(|pose, _| pose.x += 10.0);
        let every = GestureSpec::new(0.3).motion(|pose, _| pose.tilt += 8.0);

        ada().state(StateSpec::new("own").enter(enter).every(every, 1.0))
    };
    let [mut once, mut always] = [0; 2].map(|_| Bot::new(ada()));

    once.update(write());

    for frame in 0..150 {
        always.update(write());
        run(&mut once, 1);
        run(&mut always, 1);
        assert_eq!(always.drawing().shapes(), once.drawing().shapes(), "frame {frame}");
    }
}

#[test]
fn should_tell_apart_gestures_that_only_differ_in_their_code() {
    let mut bot = Bot::new(ada());

    bot.play(GestureSpec::new(1.0).motion(|pose, _| pose.x += 20.0));
    bot.play(GestureSpec::new(1.0).motion(|pose, _| pose.tilt += 30.0));
    run(&mut bot, 30);

    let drawing = bot.drawing();

    assert!(drawing.pose().x > 10.0 && drawing.pose().tilt > 15.0);
}

#[test]
fn should_never_move_when_it_is_not_allowed_to() {
    let mut bot = Bot::new(ada().animate(Animate::Never).interactive(true));
    let before = bot.drawing().shapes();

    bot.play(Gesture::Hop);
    bot.set_pointer([32.0, 32.0]);
    bot.press();
    bot.release();
    run(&mut bot, 30);
    assert_eq!(bot.drawing().shapes(), before);
    assert!(!bot.is_awake());

    let love = ada().animate(Animate::Never).state(State::Love).color(Color::Cherry);

    bot.update(love.clone());
    assert_eq!(bot.drawing().shapes(), Drawing::still(&love).shapes());
    assert!(!bot.is_awake());
}

#[test]
fn should_come_to_life_only_under_the_pointer() {
    let mut bot = Bot::new(resting());
    let still = bot.drawing().shapes();

    assert!(!bot.is_awake());
    run(&mut bot, 30);
    assert_eq!(bot.drawing().shapes(), still);

    bot.set_pointer([32.0, 32.0]);
    assert!(bot.is_awake());
    run(&mut bot, 200);
    assert!(bot.is_awake());
    assert_ne!(bot.drawing().shapes(), still);

    bot.set_pointer(None);
    run(&mut bot, 200);
    assert!(!bot.is_awake());
    assert!(longest_step(&still.body, &body_of(&bot)) < 0.5);
}

#[test]
fn should_give_way_where_it_is_pressed_and_hop_when_released() {
    let mut bot = Bot::new(resting().interactive(true).shape(Shape::Circle));

    bot.set_pointer([60.0, 32.0]);
    run(&mut bot, 120);

    let right_edge = |bot: &Bot| body_of(bot)[0][0];
    let before = right_edge(&bot);

    bot.press();
    run(&mut bot, 30);
    assert!(before - right_edge(&bot) > 3.0);

    bot.release();
    run(&mut bot, 10);
    assert!(height_of(&bot) < -5.0);
}

#[test]
fn should_let_go_when_the_pointer_leaves() {
    let mut bot = Bot::new(resting().interactive(true));

    bot.set_pointer([60.0, 32.0]);
    bot.press();
    run(&mut bot, 20);
    bot.set_pointer([200.0, 32.0]);
    bot.release();
    run(&mut bot, 10);
    assert_eq!(height_of(&bot), 0.0);
}

#[test]
fn should_not_mind_being_pressed_unless_it_is_interactive() {
    let [mut pressed, mut alone] = [Bot::new(ada()), Bot::new(ada())];

    pressed.set_pointer([60.0, 32.0]);
    pressed.press();
    run(&mut pressed, 20);
    pressed.release();
    run(&mut pressed, 20);
    run(&mut alone, 40);
    assert_eq!(pressed.drawing().shapes(), alone.drawing().shapes());
}

#[test]
fn should_follow_the_pointer_when_asked_to() {
    for (x, side) in [(600.0, 1.0), (-600.0, -1.0)] {
        let mut bot = Bot::new(ada().follow(true));
        let before = gaze_of(&bot.drawing())[0];

        bot.set_pointer([x, 32.0]);
        run(&mut bot, 60);
        assert!((gaze_of(&bot.drawing())[0] - before) * side > 5.0);
    }
}

#[test]
fn should_turn_to_what_it_looks_at_from_any_side() {
    for yaw in [1.0, 2.2, PI, -PI, 40.0] {
        let mut bot = Bot::new(ada().state(StateSpec::new("away").pose([(Channel::Yaw, yaw)])));

        run(&mut bot, 10);
        bot.look_at([6000.0, 32.0]);
        run(&mut bot, 300);

        // It keeps a hint of where it was looking.
        let turned = bot.drawing().pose().yaw - yaw / 4.0;

        assert!((0.5..0.7).contains(&turned), "{turned} from {yaw}");
    }
}

#[test]
fn should_look_where_it_is_told_rather_than_at_the_pointer() {
    let mut bot = Bot::new(ada().follow(true).look_at([-600.0, 32.0]));

    bot.set_pointer([600.0, 32.0]);
    run(&mut bot, 60);
    assert!(bot.drawing().pose().yaw < -0.2);

    bot.look_at([600.0, 32.0]);
    run(&mut bot, 60);
    assert!(bot.drawing().pose().yaw > 0.2);

    bot.look_at(None);
    run(&mut bot, 60);
    assert!(bot.drawing().pose().yaw < -0.2);
}

#[test]
fn should_turn_to_what_it_looks_at_even_if_it_does_not_move() {
    let mut bot = Bot::new(ada().animate(Animate::Never));

    bot.look_at([600.0, 32.0]);
    assert!(bot.drawing().pose().yaw > 0.2);
    assert!(!bot.is_awake());

    let options = ada().animate(Animate::Never).look_at([600.0, 32.0]);

    assert_eq!(bot.drawing().shapes(), Drawing::still(&options).shapes());
}

#[test]
fn should_never_rest_with_its_eyes_shut() {
    for name in ["ada", "linus", "grace", "kiko"] {
        let open = Drawing::still(&Options::new(name)).shapes().eyes;

        for frames in (0..600).step_by(7) {
            let mut bot = Bot::new(Options::new(name).animate(Animate::Hover));

            bot.set_pointer([32.0, 32.0]);
            run(&mut bot, frames);
            bot.set_pointer(None);

            while bot.advance(FRAME) {}

            let eyes = bot.drawing().shapes().eyes;

            assert!(longest_step(&open[0], &eyes[0]) < 0.5, "{name} after {frames} frames");
        }
    }
}

#[test]
fn should_change_its_eyes_even_if_it_rests() {
    let big = resting().eyes(Eyes::Big);
    let mut bot = Bot::new(resting().eyes(Eyes::Pill));

    bot.update(big.clone());

    while bot.advance(FRAME) {}

    let [goal, eyes] =
        [Drawing::still(&big), bot.drawing()].map(|drawing| drawing.shapes().eyes.concat());

    assert!(longest_step(&goal, &eyes) < 0.01, "{}", longest_step(&goal, &eyes));
}

#[test]
fn should_stay_in_one_piece_however_fast_it_lives() {
    for speed in [2.0, 8.0, 1e8] {
        let mut bot = Bot::new(ada().shape(Shape::Circle).interactive(true).speed(speed));

        bot.set_pointer([60.0, 32.0]);
        bot.press();

        for frame in 0..40 {
            bot.advance(0.05);

            let sides = sides_of(&bot);

            assert!(sides[0].max(sides[1]) < 110.0, "{speed}, {frame}: {sides:?}");
            assert!(sides[0].min(sides[1]) > 48.0, "{speed}, {frame}: {sides:?}");
        }
    }
}

#[test]
fn should_live_at_the_speed_it_is_told_to() {
    let time = |speed: f64| {
        let mut bot = Bot::new(ada().speed(speed));
        let before = bot.drawing().shapes().time;

        run(&mut bot, 60);
        bot.drawing().shapes().time - before
    };

    assert!((time(1.0) - 1.0).abs() < 1e-9);
    assert!((time(0.5) - 0.5).abs() < 1e-9);
    assert!((time(3.0) - 3.0).abs() < 1e-9);
    assert_eq!(time(0.0), 0.0);
    assert_eq!(time(-2.0), 0.0);
    assert!((time(f64::NAN) - 1.0).abs() < 1e-9);
}

#[test]
fn should_not_mind_odd_amounts_of_time() {
    let mut bot = Bot::new(ada());
    let before = bot.drawing().shapes().time;

    bot.advance(-1.0);
    bot.advance(f64::NAN);
    bot.advance(0.0);
    assert_eq!(bot.drawing().shapes().time, before);

    bot.advance(3600.0);
    assert!((bot.drawing().shapes().time - before - 1.0).abs() < 1e-9);
}

#[test]
fn should_live_alike_on_a_slow_screen_and_on_a_fast_one() {
    let after = |fps: usize| {
        let mut bot = Bot::new(ada().state(State::Working));

        for _ in 0..fps * 2 {
            bot.advance(1.0 / fps as f64);
        }

        body_of(&bot)
    };
    let fast = after(120);

    for fps in [60, 30, 20, 10] {
        let step = longest_step(&fast, &after(fps));

        assert!(step < 2.0, "{fps} frames per second: {step}");
    }
}

#[test]
fn should_do_nothing_when_the_options_are_the_same() {
    let options = ada().state(State::Success);
    let [mut told, mut alone] = [0; 2].map(|_| Bot::new(options.clone()));

    for _ in 0..40 {
        told.update(options.clone());
        run(&mut told, 1);
        run(&mut alone, 1);
    }

    assert_eq!(told.drawing().shapes(), alone.drawing().shapes());
}

#[test]
fn should_survive_odd_options() {
    let odd = [
        Options::new(""),
        Options::new("👩‍🚀 ñandú \u{0}"),
        ada().size(0.0).follow(true).look_at([1.0, 1.0]),
        ada().size(-3.0).interactive(true),
        ada().size(f64::NAN).look_at([1.0, 1.0]),
        ada().size(f64::INFINITY).look_at([1.0, 1.0]),
        ada().look_at([f64::NAN, f64::INFINITY]),
        ada().state(State::Speaking).level(f64::NAN),
        ada().state(State::Listening).level(1e300),
        ada().speed(f64::INFINITY),
        ada().speed(1e300),
    ];

    for options in odd {
        let mut bot = Bot::new(options.clone());

        bot.set_pointer([2.0, f64::NAN]);
        bot.press();
        bot.release();
        run(&mut bot, 30);

        assert!(is_drawable(&bot), "{options:?}");
    }
}

/// How far the point that moves the most went.
fn moved(before: &Drawing, after: &Drawing) -> f64 {
    let [before, after] = [before, after].map(Drawing::shapes);
    let eyes = before.eyes.iter().zip(&after.eyes).filter(|(old, now)| old.len() == now.len());

    eyes.map(|(old, now)| longest_step(old, now))
        .fold(longest_step(&before.body, &after.body), f64::max)
}

#[test]
fn should_never_say_that_it_moved_less_than_it_did() {
    let bots = Shape::ALL
        .iter()
        .flat_map(|shape| State::ALL.iter().map(|state| ada().shape(*shape).state(*state)));

    for (index, options) in bots.enumerate() {
        let what = format!("{:?}, {}", options.shape, options.state.name);
        let size = if index % 2 == 0 { 96.0 } else { 32.0 };
        let mut bot = Bot::new(options.size(size).finish(Finish::Plush));
        let mut shown = bot.drawing();

        for frame in 0..240 {
            if frame == 60 {
                bot.play(Gesture::Flip);
            }

            bot.advance(FRAME);

            let drawing = bot.drawing();
            let [drift, moved] = [drawing.drift(&shown), moved(&shown, &drawing)];

            assert!(drift + 1e-9 >= moved, "{what}, frame {frame}: {drift} is less than {moved}");

            if drift > 1.0 {
                shown = drawing;
            }
        }
    }
}

#[test]
fn should_tell_a_drawing_that_has_changed_from_one_that_has_not() {
    let still = Drawing::still(&ada());

    assert_eq!(Drawing::still(&ada()).drift(&still), 0.0);

    for other in [
        ada().color(Color::Cherry),
        ada().finish(Finish::Matte),
        ada().shape(Shape::Star),
        ada().badge(Badge::Success),
        ada().shadow(true),
        ada().size(32.0),
        ada().state(State::Love),
    ] {
        assert_eq!(Drawing::still(&other).drift(&still), f64::INFINITY, "{other:?}");
    }
}
