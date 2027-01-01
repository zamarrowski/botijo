//! Films as a whole: what they play has to be what the engine drew.

use std::ptr;

use super::{
    film_of,
    loops::Routine,
    markup::film_markup,
    player::{Node, numbers_in},
    record,
    shoot::{Film, shoot},
};
use crate::{
    Animate, Badge, Channel, Drawing, Finish, GestureSpec, Options, Shape, State, StateSpec,
    core::geometry::{Point, middle_of},
    render,
};

/// How long a film takes to get from its end to its beginning.
const SEAM: f64 = 0.4;
/// Where the gradients of a body begin.
const LIGHTS: [Point; 2] = [[34.0, 24.0], [24.0, 12.0]];
/// How far the longest hair of a body can get out of it.
const HAIR: f64 = 6.8;

fn ada() -> Options {
    Options::new("ada")
}

/// Plays a film of a bot, and what the engine drew to make it.
fn play(options: &Options, look: impl FnOnce(&Film, &Node)) {
    let film = film_of(options);
    let markup = film_markup(&film);

    look(&film, &Node::read(&markup));
}

fn furthest(distances: impl IntoIterator<Item = f64>) -> f64 {
    distances.into_iter().fold(0.0, f64::max)
}

fn apart([x, y]: Point, [to_x, to_y]: Point) -> f64 {
    (x - to_x).hypot(y - to_y)
}

/// The group that takes a body to its place.
fn place_in<'a>(svg: &'a Node<'a>) -> &'a Node<'a> {
    let is_clipped = |node: &Node| node.has("clip-path", "-c)") || node.has("mask", "-c)");
    let clipped = svg.find(is_clipped);

    if clipped.attr("transform").is_some() { clipped } else { svg.around(is_clipped) }
}

/// The edge of a body, which everything else is clipped with.
fn edge_in<'a>(svg: &'a Node<'a>) -> &'a Node<'a> {
    svg.find(|node| node.has("id", "-c")).find(|node| node.name == "path")
}

/// How far the furthest point of a part is from where the engine put it, once
/// the loop is closed.
fn stray_of(film: &Film, name: &str, part: &Node, place: &Node) -> f64 {
    let seam = SEAM / film.seconds;
    let moments = film.times.iter().zip(&film.frames);

    furthest(moments.filter(|(time, _)| (seam..=1.0).contains(*time)).flat_map(|(time, frame)| {
        let outline = frame.outline(name);
        let nexts = outline.iter().cycle().skip(1);
        let truth = outline.iter().zip(nexts).map(|(point, next)| middle_of(*point, *next));
        // It begins where it ends.
        let shown = part.stops_at(place, *time).into_iter().skip(1);

        shown.zip(truth).map(|(shown, truth)| apart(shown, truth)).collect::<Vec<_>>()
    }))
}

#[test]
fn should_move_like_the_engine_in_every_state() {
    for state in State::ALL {
        play(&ada().state(*state), |film, svg| {
            let place = place_in(svg);
            let bot = svg.around(|node| ptr::eq(node, place));
            let paths: Vec<&Node> =
                bot.children.iter().filter(|node| node.name == "path").collect();
            let [.., left, right, _sparks] = paths[..] else { panic!("no eyes in {state}") };

            for (name, part, place) in
                [("skin", edge_in(svg), place), ("eyeL", left, left), ("eyeR", right, right)]
            {
                let stray = stray_of(film, name, part, place);

                assert!(stray < 0.6, "{name} is {stray} away in {state}");
            }
        });
    }
}

#[test]
fn should_move_a_body_made_of_fabric_like_the_engine() {
    for finish in [Finish::Plush, Finish::Fuzz, Finish::Crochet] {
        for state in [State::Searching, State::Working, State::Excited] {
            play(&ada().state(state).finish(finish).shape(Shape::Bunny), |film, svg| {
                let stray = stray_of(film, "skin", edge_in(svg), place_in(svg));

                assert!(stray < 0.6, "{finish} is {stray} away in {state}");
            });
        }
    }
}

#[test]
fn should_light_a_body_from_one_place() {
    for state in State::ALL {
        play(&ada().state(*state), |film, svg| {
            let paint = svg.find(|node| node.attr("gradientTransform").is_some());
            let place = place_in(svg);
            let moments = film.times.iter().filter(|time| **time <= 1.0);
            let light_at = |time: f64, spot: Point| {
                place.place_at("transform", time, paint.place_at("gradientTransform", time, spot))
            };
            let strays =
                moments.flat_map(|time| LIGHTS.map(|spot| apart(light_at(*time, spot), spot)));
            let stray = furthest(strays);

            assert!(stray < 1.5, "the light is {stray} away in {state}");
        });
    }
}

#[test]
fn should_squeeze_the_shadow_of_a_bot_that_jumps() {
    play(&ada().state(State::Waiting).shadow(true), |_, svg| {
        let shadow = svg.named("ellipse")[0];
        let widths: Vec<f64> =
            (0..50).map(|step| shadow.numbers_at("rx", f64::from(step) / 50.0)[0]).collect();
        let narrowest = widths.iter().copied().fold(f64::INFINITY, f64::min);

        assert!(furthest(widths) - narrowest > 1.0, "it is always {narrowest} wide");
    });
}

#[test]
fn should_leave_out_whatever_is_never_seen() {
    for (state, count) in [(State::Idle, 0), (State::Thinking, 1)] {
        play(&ada().state(state), |_, svg| {
            let glows = svg.all().into_iter().filter(|node| node.has("fill", "-l)")).count();

            assert_eq!(glows, count, "{state}");
        });
    }
}

#[test]
fn should_draw_one_outline_of_a_body() {
    for finish in Finish::ALL {
        play(&ada().finish(*finish), |_, svg| {
            let is_colored = |node: &&Node| node.has("fill", "-b)") || node.has("stroke", "-b)");
            let is_filled = |node: &&Node| node.attr("fill").is_some_and(|fill| fill != "none");

            assert_eq!(svg.all().into_iter().filter(is_colored).count(), 1, "{finish}");
            assert_eq!(svg.named("use").into_iter().filter(is_filled).count(), 0, "{finish}");
        });
    }
}

#[test]
fn should_move_a_body_its_light_and_its_clip_in_one_piece() {
    play(&ada().state(State::Love).shape(Shape::Circle), |_, svg| {
        let place = place_in(svg);
        let body = place.find(|node| node.attr("clip-path").is_some());

        assert!(place.children.iter().any(|node| node.name == "animateTransform"));
        assert!(body.named("animateTransform").is_empty());
        assert!(svg.find(|node| node.name == "clipPath").named("animateTransform").is_empty());
    });
}

#[test]
fn should_leave_a_gleam_where_it_was_however_the_body_moves() {
    play(&ada().state(State::Success), |film, svg| {
        let anchor = svg.around(|node| node.has("fill", "-g)"));
        let spot = [20.0, 30.0];
        let stray = furthest(film.times.iter().filter(|time| **time <= 1.0).map(|time| {
            let back = anchor.place_at("transform", *time, spot);

            apart(place_in(svg).place_at("transform", *time, back), spot)
        }));

        assert!(stray < 1.5, "the gleam is {stray} away");
    });
}

#[test]
fn should_take_the_hair_of_a_body_along_with_it() {
    // Three layers, and the felt that is below the fluff.
    for (finish, count) in [(Finish::Plush, 3), (Finish::Fuzz, 4)] {
        let searching = ada().state(State::Searching).shape(Shape::Circle);

        play(&searching.finish(finish), |_, svg| {
            let fur = place_in(svg);
            let layers: Vec<&Node> = fur
                .all()
                .into_iter()
                .filter(|node| !ptr::eq(*node, fur))
                .flat_map(|node| &node.children)
                .filter(|node| node.name == "animateTransform")
                .collect();

            assert!(fur.children.iter().any(|node| node.name == "animateTransform"), "{finish}");
            assert_eq!(layers.len(), count, "{finish}");
            assert!(layers.iter().all(|node| node.attr("type") == Some("translate")), "{finish}");
        });
    }
}

#[test]
fn should_turn_the_stitches_with_the_face() {
    let searching = ada().state(State::Searching).shape(Shape::Circle);

    play(&searching.finish(Finish::Crochet), |_, svg| {
        let turning = svg
            .all()
            .into_iter()
            .filter(|node| node.name == "path" && node.attr("fill").is_none())
            .filter(|node| node.children.iter().any(|node| node.attr("attributeName") == Some("d")))
            .count();
        let rounds = svg.find(|node| node.has("id", "-z"));

        // The body takes them along, and nothing else moves them.
        assert!(turning > 3, "only {turning} paths turn");
        assert!(rounds.named("animateTransform").is_empty());
        assert!(svg.find(|node| node.name == "clipPath").named("animateTransform").is_empty());
    });
}

#[test]
fn should_keep_the_edge_of_a_body_that_rolls_in_place_when_it_starts_over() {
    for (finish, shape, seconds) in [
        (Finish::Plush, Shape::Triangle, "2.1s"),
        (Finish::Plush, Shape::Flower, "5.6s"),
        (Finish::Plush, Shape::Star, "3.5s"),
        (Finish::Crochet, Shape::Triangle, "2.1s"),
        (Finish::Crochet, Shape::Star, "3.5s"),
        (Finish::Crochet, Shape::Pill, "2.8s"),
        (Finish::Fuzz, Shape::Triangle, "2.1s"),
        (Finish::Fuzz, Shape::Flower, "5.6s"),
        (Finish::Fuzz, Shape::Hexagon, "4.2s"),
    ] {
        play(&ada().state(State::Working).finish(finish).shape(shape), |_, svg| {
            let [start, end] =
                [0.0, 1.0].map(|progress| edge_in(svg).stops_at(place_in(svg), progress));
            let jump = furthest(start.into_iter().zip(end).map(|(from, to)| apart(from, to)));
            let lasts = svg.find(|node| node.attr("dur").is_some()).attr("dur");

            assert_eq!(lasts, Some(seconds), "{finish} {shape}");
            assert!(jump < 1.0, "a {finish} {shape} jumps {jump}");
        });
    }
}

#[test]
fn should_have_fabric_for_a_body_whatever_it_does() {
    let excited = ada().state(State::Excited).shape(Shape::Bunny);

    play(&excited.finish(Finish::Plush), |film, svg| {
        let side = |node: &Node, name| node.numbers_at(name, 0.0)[0];
        let [mask, skin] = [svg.named("mask")[0], place_in(svg).find(|node| node.name == "rect")]
            .map(|part| ["x", "y", "width", "height"].map(|name| side(part, name)));
        let [x, y, width, height] = skin;
        // Before the body takes it anywhere.
        let fixed = Node::default();

        assert_eq!(mask, skin);

        for time in film.times.iter().filter(|time| **time <= 1.0) {
            for [left, top] in edge_in(svg).stops_at(&fixed, *time) {
                assert!((x + HAIR..x + width - HAIR).contains(&left), "{left} at {time}");
                assert!((y + HAIR..y + height - HAIR).contains(&top), "{top} at {time}");
            }
        }
    });
}

#[test]
fn should_be_a_lot_lighter_than_writing_every_frame() {
    assert!(film_markup(&film_of(&ada().state(State::Idle))).len() < 30_000);
}

fn film(options: &Options, seconds: f64) -> Film {
    shoot(options, &Routine { state: options.state.clone(), seconds })
}

#[test]
fn should_last_a_loop_and_a_bit_more_to_close_it() {
    let Film { seconds, times, frames, .. } = film(&ada(), 2.0);

    assert_eq!((seconds, frames.len(), times[0]), (2.0, times.len(), 0.0));
    assert!(times.contains(&1.0) && times.is_sorted_by(|one, next| one < next));
    assert!((times[times.len() - 1] - 1.2).abs() < 1e-9);
}

#[test]
fn should_leave_out_the_frames_that_add_nothing() {
    let count = |state| film(&ada().state(state), 4.0).frames.len();

    assert!(count(State::Offline) < 50);
    assert!(count(State::Working) > 80);
}

#[test]
fn should_follow_every_step_of_a_bot_that_turns_all_the_way_round() {
    let count = |gesture: GestureSpec| {
        let state = StateSpec::new("own").every(gesture, 3.0);

        film(&ada().state(state), 3.0).frames.len()
    };
    let calm = count(GestureSpec::new(1.0));

    for whirl in [GestureSpec::new(1.0).spins(1), GestureSpec::new(1.0).flips(1)] {
        assert!(count(whirl) > calm + 15);
    }
}

#[test]
fn should_film_a_bot_that_is_not_meant_to_move() {
    let lively = film(&ada(), 2.0);
    let still = film(&ada().animate(Animate::Never).speed(0.0), 2.0);

    assert_eq!((still.times, still.frames), (lively.times, lively.frames));
}

#[test]
fn should_turn_to_where_it_is_told_to_look() {
    let eye_at = |x| film(&ada().look_at([x, 32.0]), 2.0).frames[0].outline("eyeL")[0][0];

    assert!(eye_at(900.0) - eye_at(-900.0) > 5.0);
}

/// On the web nobody can tell it where before it is alive, so it is almost
/// there when the film starts.
#[test]
fn should_be_told_where_to_look_when_it_is_already_alive() {
    let eye = film(&ada().look_at([400.0, -200.0]), 2.0).frames[0].outline("eyeL")[0];

    assert!(apart(eye, [59.1315, 39.1255]) < 0.001, "{eye:?}");
}

/// The ids in some markup, and those it refers to.
fn ids_in(svg: &str) -> [Vec<&str>; 2] {
    let after = |start: &'static str| {
        svg.split(start).skip(1).filter_map(|rest| rest.split(['"', ')']).next())
    };

    [after(" id=\"").collect(), after("url(#").chain(after("href=\"#")).collect()]
}

#[test]
fn should_define_every_id_that_a_film_uses_only_once() {
    for finish in Finish::ALL {
        let options = ada().finish(*finish).shadow(true).state(State::Success).badge(Badge::Info);
        let svg = record(&options);
        let other = record(&options.label("bob"));
        let [mut defined, used] = ids_in(&svg);
        let count = defined.len();

        assert!(!used.is_empty() && used.iter().all(|id| defined.contains(id)), "{finish}");
        defined.sort_unstable();
        defined.dedup();
        assert_eq!(defined.len(), count, "{finish}");
        // A label is not part of the drawing, so the same one has the same ids.
        assert_eq!(ids_in(&other), ids_in(&svg));
    }

    let [ours, _] = ids_in(&record(&ada())).map(|ids| ids.join(" "));
    let [theirs, _] = ids_in(&record(&Options::new("bob"))).map(|ids| ids.join(" "));

    assert_ne!(ours.split('-').next(), theirs.split('-').next());
}

#[test]
fn should_never_leave_a_trace_of_how_it_was_made() {
    for finish in Finish::ALL {
        for state in State::ALL {
            let svg = record(&ada().finish(*finish).state(*state).shadow(true));

            for trace in ["data-b", "botijo", "NaN", "inf", "<script"] {
                assert!(!svg.contains(trace), "{trace} in a {finish} {state}");
            }

            Node::read(&svg);
        }
    }
}

#[test]
fn should_record_a_bot_that_moves_by_itself() {
    let svg = record(&ada().size(128.0));

    assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
    assert!(svg.contains("width=\"128\" height=\"128\""));
    assert!(svg.contains(" repeatCount=\"indefinite\""));
}

#[test]
fn should_record_a_bot_that_is_never_seen() {
    for finish in [Finish::Gloss, Finish::Crochet] {
        let state = StateSpec::new("gone").pose([(Channel::Puff, 0.0)]);
        let svg = record(&ada().finish(finish).state(state));

        assert!(!svg.contains("NaN") && !svg.contains("inf"), "{finish}");
    }
}

#[test]
fn should_hold_still_for_whoever_prefers_reduced_motion() {
    let svg = record(&ada());
    let (moving, still) = svg.split_once("display=\"none\">").expect("a still twin");

    assert!(moving.contains("@media(prefers-reduced-motion:reduce)"));
    assert!(moving.contains("<animate"));
    assert!(still.contains("<path") && !still.contains("<animate"));
}

/// How many numbers each command of a path takes.
fn needs(command: char) -> usize {
    match command.to_ascii_uppercase() {
        'M' | 'L' | 'T' => 2,
        'H' | 'V' => 1,
        'Q' => 4,
        'A' => 7,
        'Z' => 0,
        other => panic!("{other} is not a command"),
    }
}

/// Whether every command of a path has all of its numbers.
fn is_whole(path: &str) -> bool {
    let starts = path.char_indices().filter(|(_, char)| char.is_ascii_alphabetic());
    let ends = path.char_indices().filter(|(_, char)| char.is_ascii_alphabetic()).skip(1);

    starts.zip(ends.map(|(at, _)| at).chain([path.len()])).all(|((at, command), end)| {
        let count = numbers_in(&path[at + 1..end]).len();
        let needed = needs(command);

        if needed == 0 { count == 0 } else { count > 0 && count.is_multiple_of(needed) }
    })
}

#[test]
fn should_write_every_path_in_full_while_it_moves() {
    for finish in Finish::ALL {
        let svg = record(&ada().finish(*finish).state(State::Reading).shape(Shape::Cat));
        let svg = Node::read(&svg);
        let paths: Vec<&str> = svg
            .all()
            .into_iter()
            .flat_map(|node| [node.attr("d"), node.attr("values")])
            .flatten()
            .filter(|path| path.starts_with('M'))
            .flat_map(|path| path.split(';'))
            .collect();

        assert_ne!(paths, [] as [&str; 0]);
        assert_eq!(paths.iter().find(|path| !is_whole(path)), None, "{finish}");
    }
}

fn view_box_of(svg: &str) -> Vec<f64> {
    numbers_in(Node::read(svg).children[0].attr("viewBox").expect("a box"))
}

#[test]
fn should_have_room_for_all_that_happens() {
    for (state, shape) in [
        (State::Waiting, Shape::Bunny),
        (State::Excited, Shape::Circle),
        (State::Confused, Shape::Triangle),
        (State::Writing, Shape::Heart),
    ] {
        let svg = record(&ada().state(state).shape(shape));
        let [left, top, side, _] = view_box_of(&svg)[..] else { panic!("no box") };
        let svg = Node::read(&svg);
        let place = place_in(&svg);
        let bot = svg.around(|node| ptr::eq(node, place));

        for step in 0..=60 {
            let progress = f64::from(step) / 60.0;

            for stop in edge_in(&svg).stops_at(place, progress) {
                let [x, y] = bot.place_at("transform", progress, stop);

                assert!((left - 0.1..left + side + 0.1).contains(&x), "{x} in {state}");
                assert!((top - 0.1..top + side + 0.1).contains(&y), "{y} in {state}");
            }
        }
    }
}

#[test]
fn should_keep_a_notification_in_frame_even_when_it_holds_still() {
    let options =
        Options::default().state(State::Waiting).shape(Shape::Squircle).badge(Badge::Question);
    let reach = Drawing::still(&options).shapes().badge.expect("a badge").radius;
    let svg = record(&options);
    let [left, top, side, _] = view_box_of(&svg)[..] else { panic!("no box") };
    let svg = Node::read(&svg);
    let is_badge = |node: &Node| node.attr("pointer-events") == Some("none");
    let bots: Vec<&Node> =
        svg.all().into_iter().filter(|node| node.children.iter().any(is_badge)).collect();

    assert_eq!(bots.len(), 2);

    for bot in bots {
        let badge = bot.children.iter().find(|node| is_badge(node)).expect("a badge");

        for step in 0..=90 {
            let progress = f64::from(step) / 90.0;
            let middle = badge.place_at("transform", progress, [0.0; 2]);
            let [x, y] = bot.place_at("transform", progress, middle);

            assert!(x + reach <= left + side + 0.2 && y - reach >= top - 0.2, "{x} {y}");
        }
    }
}

#[test]
fn should_leave_room_for_the_still_pose_even_when_the_loop_never_reaches_it() {
    let state = StateSpec::new("gone").still(0.0).motion(|pose, beat| {
        if beat.since == 0.0 {
            pose.x = -30.0;
        }
    });
    let svg = record(&Options::default().shape(Shape::Circle).finish(Finish::Crochet).state(state));

    // The edge of its body gets to -20, and its loops stick out of it.
    assert!(view_box_of(&svg)[0] < -20.5);
}

#[test]
fn should_not_be_smaller_than_a_still_if_it_stays_in_its_box() {
    let svg = record(&Options::default().shape(Shape::Circle).state(State::Idle));

    assert_eq!(view_box_of(&svg), [0.0, 0.0, 100.0, 100.0]);
}

#[test]
fn should_always_film_the_same_bot_for_the_same_options() {
    assert_eq!(record(&ada()), record(&ada()));
}

#[test]
fn should_play_at_another_speed() {
    let lasts = |speed| {
        let svg = record(&Options::default().state(State::Error).speed(speed));

        Node::read(&svg).find(|node| node.attr("dur").is_some()).attr("dur").map(str::to_owned)
    };

    for (speed, seconds) in [(1.0, "4s"), (2.0, "2s"), (0.5, "8s"), (1e9, "1s"), (1e-9, "40s")] {
        assert_eq!(lasts(speed).as_deref(), Some(seconds), "at {speed}");
    }
}

#[test]
fn should_be_a_still_drawing_when_time_does_not_pass() {
    for speed in [0.0, -1.0, f64::NAN] {
        assert_eq!(record(&ada().speed(speed)), render(&ada()));
    }
}

#[test]
fn should_say_its_name_and_escape_it() {
    let svg = record(&ada().label("\"><script>botijo</script>"));

    assert!(svg.contains(" role=\"img\"") && !svg.contains("<script"));
    assert!(svg.contains("botijo"), "a name is not one of the ids of a drawing");
}

#[test]
fn should_put_up_with_numbers_that_make_no_sense() {
    for finish in [Finish::Gloss, Finish::Crochet, Finish::Fuzz] {
        for channel in [Channel::X, Channel::Roll, Channel::Open, Channel::Puff, Channel::Grow] {
            for value in [f64::NAN, f64::INFINITY, -1e9, 0.0] {
                let state = StateSpec::new("odd").motion(move |pose, _| pose[channel] = value);

                assert!(record(&ada().finish(finish).state(state)).ends_with("</svg>"));
            }
        }
    }
}
