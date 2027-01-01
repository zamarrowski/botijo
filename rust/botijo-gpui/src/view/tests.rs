use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
    thread,
    time::Duration,
};

use botijo::{Animate, Gesture, Options, Pose, State};
use gpui::{
    AnyElement, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, Modifiers,
    MouseButton, ParentElement as _, Pixels, Point, Render, StatefulInteractiveElement as _,
    Styled as _, TestAppContext, VisualTestContext, Window, div, point, px, size,
};

use super::BotijoView;
use crate::botijo;

const FRAME: Duration = Duration::from_millis(16);
const NO_KEYS: Modifiers =
    Modifiers { control: false, alt: false, shift: false, platform: false, function: false };

type Show = dyn Fn(&mut Window, &mut Context<Room>) -> AnyElement;

/// A window with whatever it is told to show.
struct Room(Box<Show>);

impl Render for Room {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        (self.0)(window, cx)
    }
}

fn room<E: IntoElement>(
    cx: &mut TestAppContext,
    show: impl Fn(&mut Window, &mut Context<Room>) -> E + 'static,
) -> (Entity<Room>, &mut VisualTestContext) {
    cx.add_window_view(|_, _| Room(Box::new(move |window, cx| show(window, cx).into_any_element())))
}

/// A bot in the corner of a window.
fn alone(
    cx: &mut TestAppContext,
    options: impl Into<Options>,
) -> (Entity<BotijoView>, &mut VisualTestContext) {
    let view = cx.update(|cx| cx.new(|cx| BotijoView::new(options, cx)));
    let shown = view.clone();
    let (_, cx) = room(cx, move |_, _| div().child(shown.clone()));

    (view, cx)
}

/// Goes through some frames. The windows of tests never ask for them.
fn live(view: &Entity<BotijoView>, cx: &mut VisualTestContext, frames: usize) {
    for _ in 0..frames {
        cx.executor().advance_clock(FRAME);
        view.update_in(cx, |view, window, cx| {
            if let Some(turn) = view.turn.upgrade().filter(|_| view.has_turn(window)) {
                view.live(&turn, window, cx);
            }
        });
    }
}

/// The same, but others take all the time there is.
fn starve(view: &Entity<BotijoView>, cx: &mut VisualTestContext, frames: usize) {
    for _ in 0..frames {
        cx.executor().advance_clock(FRAME);
        view.update_in(cx, |view, window, cx| {
            view.stage.has_time(cx);
            view.stage.charge(|| thread::sleep(Duration::from_millis(5)));

            let turn = view.turn.upgrade().expect("a turn");

            view.live(&turn, window, cx);
        });
    }
}

fn is_waiting(view: &Entity<BotijoView>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |view, _| view.turn.strong_count() > 0)
}

/// The bots that come to life from now on.
fn births(cx: &mut TestAppContext) -> Rc<RefCell<Vec<Entity<BotijoView>>>> {
    let births = Rc::new(RefCell::new(Vec::new()));
    let born = Rc::clone(&births);

    cx.update(|cx| {
        cx.observe_new(move |_: &mut BotijoView, _, cx| born.borrow_mut().push(cx.entity()))
            .detach();
    });
    births
}

fn pose(view: &Entity<BotijoView>, cx: &mut VisualTestContext) -> Pose {
    view.read_with(cx, |view, _| *view.bot().drawing().pose())
}

/// Whether what it shows is what it is.
fn is_up_to_date(view: &Entity<BotijoView>, cx: &mut VisualTestContext) -> bool {
    view.update(cx, |view, _| {
        let side = view.place.expect("a place").side();

        view.portrait.paint(side).is_none()
    })
}

fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

#[gpui::test]
fn should_take_its_size_in_the_layout_and_no_more(cx: &mut TestAppContext) {
    let (_, cx) = room(cx, |_, _| {
        div()
            .flex()
            .child(botijo("ada", Options::new("ada").size(40.0)).debug_selector(|| "ada".into()))
            .child(div().size_4().debug_selector(|| "next".into()))
    });
    let ada = cx.debug_bounds("ada").expect("a bot");

    assert_eq!(ada.size, size(px(40.0), px(40.0)));
    assert_eq!(cx.debug_bounds("next").expect("what comes next").left(), px(40.0));
}

#[gpui::test]
fn should_fill_the_box_that_a_style_gives_it(cx: &mut TestAppContext) {
    let births = births(cx);
    let (_, cx) = room(cx, |_, _| div().child(botijo("ada", "ada").w(px(96.0)).h(px(32.0))));
    let ada = births.borrow()[0].clone();
    let side = ada.read_with(cx, |view, _| view.place.map(|place| place.side()));

    // The windows of tests have two pixels for each one.
    assert_eq!(side, Some(64));
}

#[gpui::test]
fn should_take_its_new_size_while_it_holds_still(cx: &mut TestAppContext) {
    // It is awake, but nothing in it ever moves.
    let offline = Options::new("ada").state(State::Offline);
    let (view, cx) = alone(cx, offline.clone());

    view.update(cx, |view, cx| view.set_options(offline.size(128.0), cx));
    live(&view, cx, 2);

    assert_eq!(view.read_with(cx, |view, _| view.place.map(|place| place.side())), Some(256));
}

#[gpui::test]
fn should_leave_every_click_to_the_app(cx: &mut TestAppContext) {
    let [bot, row] = [(); 2].map(|()| Rc::new(Cell::new(0)));
    let clicks = [Rc::clone(&bot), Rc::clone(&row)];
    let (_, cx) = room(cx, move |_, _| {
        let [bot, row] = clicks.clone();
        let ada = Options::new("ada").interactive(true).follow(true);

        div()
            .id("row")
            .on_click(move |_, _, _| row.set(row.get() + 1))
            .child(div().child(botijo("ada", ada).on_click(move |_, _, _| bot.set(bot.get() + 1))))
    });

    cx.simulate_click(at(20.0, 20.0), NO_KEYS);
    cx.simulate_click(at(200.0, 20.0), NO_KEYS);

    assert_eq!((bot.get(), row.get()), (1, 2));
}

#[gpui::test]
fn should_follow_the_pointer_wherever_it_is(cx: &mut TestAppContext) {
    let (view, cx) = alone(cx, Options::new("ada").follow(true));

    cx.simulate_mouse_move(at(600.0, 500.0), None, NO_KEYS);
    live(&view, cx, 60);

    let Pose { yaw, pitch, .. } = pose(&view, cx);

    assert!(yaw > 0.2 && pitch < -0.2, "{yaw} {pitch}");
}

#[gpui::test]
fn should_look_where_it_is_told_while_it_holds_still(cx: &mut TestAppContext) {
    let (view, cx) = alone(cx, Options::new("ada").state(State::Offline));

    view.update(cx, |view, cx| view.look_at(at(600.0, 32.0), cx));
    live(&view, cx, 60);

    assert!(pose(&view, cx).yaw > 0.2, "{}", pose(&view, cx).yaw);
}

#[gpui::test]
fn should_feel_the_pointer_once_it_is_interactive(cx: &mut TestAppContext) {
    let offline = Options::new("ada").state(State::Offline);
    let (view, cx) = alone(cx, offline.clone());
    let before = pose(&view, cx).grow;

    view.update(cx, |view, cx| view.set_options(offline.interactive(true), cx));
    live(&view, cx, 2);
    cx.simulate_mouse_move(at(32.0, 32.0), None, NO_KEYS);
    live(&view, cx, 60);

    assert!(pose(&view, cx).grow > before + 0.05);
}

#[gpui::test]
fn should_give_way_when_it_is_pressed_and_hop_when_it_is_let_go(cx: &mut TestAppContext) {
    let (view, cx) = alone(cx, Options::new("ada").interactive(true));
    let middle = at(32.0, 32.0);

    cx.simulate_mouse_move(middle, None, NO_KEYS);
    live(&view, cx, 60);

    let before = pose(&view, cx).squash;

    cx.simulate_mouse_down(middle, MouseButton::Left, NO_KEYS);
    live(&view, cx, 15);
    assert!(pose(&view, cx).squash > before + 0.05);

    cx.simulate_mouse_up(middle, MouseButton::Left, NO_KEYS);
    live(&view, cx, 15);
    assert!(pose(&view, cx).y < -1.0);
}

#[gpui::test]
fn should_get_its_shape_back_when_it_stops_being_interactive(cx: &mut TestAppContext) {
    let offline = Options::new("ada").state(State::Offline);
    let (view, cx) = alone(cx, offline.clone().interactive(true));
    let drawing = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.bot().drawing());
    let before = drawing(cx);

    cx.simulate_mouse_move(at(50.0, 32.0), None, NO_KEYS);
    cx.simulate_mouse_down(at(50.0, 32.0), MouseButton::Left, NO_KEYS);
    live(&view, cx, 60);
    assert!(drawing(cx).drift(&before) > 1.0);

    // From now on it does not hear of the pointer.
    view.update(cx, |view, cx| view.set_options(offline, cx));
    cx.simulate_mouse_up(at(50.0, 32.0), MouseButton::Left, NO_KEYS);
    live(&view, cx, 120);
    assert!(drawing(cx).drift(&before) < 0.2, "{}", drawing(cx).drift(&before));
}

#[gpui::test]
fn should_not_notice_a_pointer_that_is_on_something_else(cx: &mut TestAppContext) {
    let (view, cx) = alone(cx, Options::new("ada").animate(Animate::Hover));
    let under = view.clone();
    let (_, cx) = room(cx, move |_, _| {
        let lid = div().absolute().top_0().left_0().w(px(32.0)).h_full().occlude();

        div().size_full().child(under.clone()).child(lid)
    });

    cx.simulate_mouse_move(at(16.0, 32.0), None, NO_KEYS);
    assert!(!view.read_with(cx, |view, _| view.bot().is_awake()));

    cx.simulate_mouse_move(at(48.0, 32.0), None, NO_KEYS);
    assert!(view.read_with(cx, |view, _| view.bot().is_awake()));
}

#[gpui::test]
fn should_go_on_from_where_it_was_when_its_options_change(cx: &mut TestAppContext) {
    let births = births(cx);
    let state = Rc::new(Cell::new(State::Idle));
    let told = Rc::clone(&state);
    let (room, cx) =
        room(cx, move |_, _| div().child(botijo("ada", Options::new("ada").state(told.get()))));
    let ada = births.borrow()[0].clone();

    state.set(State::Happy);
    room.update(cx, |_, cx| cx.notify());

    let options = ada.read_with(cx, |view, _| view.options().clone());

    assert_eq!(births.borrow().len(), 1);
    assert_eq!(options, Options::new("ada").state(State::Happy));
    assert!(pose(&ada, cx).arc.abs() < 0.01);

    live(&ada, cx, 60);
    assert!(pose(&ada, cx).arc > 0.5);
}

#[gpui::test]
fn should_ask_for_nothing_when_it_has_nothing_to_do(cx: &mut TestAppContext) {
    for animate in [Animate::Never, Animate::Hover] {
        let (view, cx) = alone(cx, Options::new("ada").animate(animate));

        assert!(!is_waiting(&view, cx));
        assert!(view.read_with(cx, |view, _| view.print.is_some()));

        view.update(cx, |view, cx| view.play(Gesture::Nod, cx));
        cx.run_until_parked();
        assert_eq!(is_waiting(&view, cx), animate == Animate::Hover);

        live(&view, cx, 600);
        assert!(!is_waiting(&view, cx));
    }
}

#[gpui::test]
fn should_rest_as_it_is_when_the_window_is_drawn_again(cx: &mut TestAppContext) {
    let (view, cx) = alone(cx, Options::new("ada").state(State::Dizzy).animate(Animate::Hover));
    let print = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.print.clone());

    cx.simulate_mouse_move(at(32.0, 32.0), None, NO_KEYS);
    live(&view, cx, 77);
    cx.simulate_mouse_move(at(300.0, 300.0), None, NO_KEYS);
    live(&view, cx, 600);

    let last = print(cx).expect("a picture");

    cx.update(|window, _| window.refresh());
    assert!(print(cx).is_some_and(|print| Rc::ptr_eq(&print, &last)));
}

#[gpui::test]
fn should_only_draw_the_window_again_for_other_options(cx: &mut TestAppContext) {
    let view = cx.update(|cx| cx.new(|cx| BotijoView::new("ada", cx)));
    let draws = Rc::new(Cell::new(0));
    let (shown, count) = (view.clone(), Rc::clone(&draws));
    let (_, cx) = room(cx, move |_, _| {
        count.set(count.get() + 1);
        div().child(shown.clone())
    });

    draws.set(0);

    for state in [State::Idle, State::Happy, State::Happy] {
        view.update(cx, |view, cx| view.set_options(Options::new("ada").state(state), cx));
    }

    assert_eq!(draws.get(), 1);
}

#[gpui::test]
fn should_stop_when_nobody_shows_it(cx: &mut TestAppContext) {
    let view = cx.update(|cx| cx.new(|cx| BotijoView::new("ada", cx)));
    let is_shown = Rc::new(Cell::new(true));
    let (shown, told) = (view.clone(), Rc::clone(&is_shown));
    let (room, cx) = room(cx, move |_, _| div().children(told.get().then(|| shown.clone())));

    live(&view, cx, 30);
    assert!(is_waiting(&view, cx));

    is_shown.set(false);
    room.update(cx, |_, cx| cx.notify());
    live(&view, cx, 30);
    assert!(!is_waiting(&view, cx));

    is_shown.set(true);
    room.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert!(is_waiting(&view, cx));
}

#[gpui::test]
fn should_go_on_from_where_it_was_when_it_comes_back(cx: &mut TestAppContext) {
    let view = cx.update(|cx| cx.new(|cx| BotijoView::new("ada", cx)));
    let is_shown = Rc::new(Cell::new(true));
    let (shown, told) = (view.clone(), Rc::clone(&is_shown));
    let (room, cx) = room(cx, move |_, _| div().children(told.get().then(|| shown.clone())));

    view.update(cx, |view, cx| view.set_state(State::Happy, cx));
    live(&view, cx, 2);

    for is_visible in [false, true] {
        is_shown.set(is_visible);
        room.update(cx, |_, cx| cx.notify());
        live(&view, cx, 1);
        cx.executor().advance_clock(Duration::from_secs(10));
    }

    // Halfway to its new face, as it was ten seconds ago.
    assert!((0.05..0.6).contains(&pose(&view, cx).arc), "{}", pose(&view, cx).arc);
}

#[gpui::test]
fn should_go_on_from_where_it_was_when_its_window_was_hidden(cx: &mut TestAppContext) {
    let (view, cx) = alone(cx, "ada");

    view.update(cx, |view, cx| view.set_state(State::Happy, cx));
    live(&view, cx, 2);
    // Until it is seen again, a window gives no frames.
    cx.executor().advance_clock(Duration::from_secs(10));
    live(&view, cx, 1);

    assert!((0.05..0.6).contains(&pose(&view, cx).arc), "{}", pose(&view, cx).arc);
}

#[gpui::test]
fn should_keep_up_with_time_in_a_window_that_is_always_slow(cx: &mut TestAppContext) {
    let (view, cx) = alone(cx, "ada");

    view.update(cx, |view, cx| view.set_state(State::Happy, cx));

    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_secs(2));
        live(&view, cx, 1);
    }

    assert!(pose(&view, cx).arc > 0.5, "{}", pose(&view, cx).arc);
}

#[gpui::test]
fn should_go_on_from_where_it_was_when_its_window_closes(cx: &mut TestAppContext) {
    let (view, cx) = alone(cx, "ada");

    view.update(cx, |view, cx| view.set_state(State::Happy, cx));
    live(&view, cx, 2);
    cx.update(|window, _| window.remove_window());
    cx.executor().advance_clock(Duration::from_secs(10));

    let shown = view.clone();
    let (_, cx) = room(cx, move |_, _| div().child(shown.clone()));

    live(&view, cx, 1);
    assert!((0.05..0.6).contains(&pose(&view, cx).arc), "{}", pose(&view, cx).arc);
}

#[gpui::test]
fn should_ask_again_for_a_frame_that_was_lost(cx: &mut TestAppContext) {
    let (view, cx) = alone(cx, "ada");

    // gpui drops what there was to do in a frame if the app is busy when it comes.
    view.update(cx, |view, _| view.turn = Weak::new());
    view.update(cx, |view, cx| view.set_state(State::Happy, cx));
    live(&view, cx, 30);

    assert!(pose(&view, cx).arc > 0.5, "{}", pose(&view, cx).arc);
}

#[gpui::test]
fn should_still_listen_to_the_app_when_its_window_closes(cx: &mut TestAppContext) {
    let speaking = Options::new("ada").state(State::Speaking);
    let (view, cx) = alone(cx, speaking.clone());

    // That window never gives it the frame that it was waiting for.
    cx.update(|window, _| window.remove_window());
    view.update(cx, |view, cx| view.set_options(speaking.animate(Animate::Never), cx));

    let shown = view.clone();
    let (_, cx) = room(cx, move |_, _| div().child(shown.clone()));

    view.update(cx, |view, cx| view.set_level(1.0, cx));
    live(&view, cx, 2);
    assert!(is_up_to_date(&view, cx));
}

#[gpui::test]
fn should_keep_up_with_time_when_it_waits_for_its_turn(cx: &mut TestAppContext) {
    let [late, prompt] = [30, 0].map(|frames| {
        let (view, cx) = alone(cx, "ada");

        view.update(cx, |view, cx| view.set_state(State::Happy, cx));

        starve(&view, cx, frames);
        live(&view, cx, 31 - frames);
        pose(&view, cx)
    });

    assert!(prompt.arc > 0.5);
    assert!((late.arc - prompt.arc).abs() < 0.05);
}

#[gpui::test]
fn should_show_what_it_is_told_when_there_is_no_time_for_it(cx: &mut TestAppContext) {
    let speaking = Options::new("ada").state(State::Speaking);
    let (view, cx) = alone(cx, speaking.clone());

    // It was waiting for a frame, and now it has nothing to do in it.
    view.update(cx, |view, cx| view.set_options(speaking.animate(Animate::Never), cx));
    view.update(cx, |view, cx| view.set_level(1.0, cx));
    starve(&view, cx, 1);

    assert!(is_up_to_date(&view, cx));
}

#[gpui::test]
fn should_keep_no_picture_that_is_not_on_the_screen(cx: &mut TestAppContext) {
    let (view, cx) = alone(cx, Options::new("ada").state(State::Dizzy));
    let mut prints = Vec::new();

    for _ in 0..300 {
        prints.extend(view.read_with(cx, |view, _| view.print.as_ref().map(Rc::downgrade)));
        live(&view, cx, 1);
    }

    prints.dedup_by(|one, other| one.ptr_eq(other));

    let stage = view.read_with(cx, |view, _| view.stage.clone());

    assert!(prints.len() > 100, "{}", prints.len());
    assert!(prints.iter().filter(|print| print.strong_count() > 0).count() <= 1);
    assert!(stage.waste() >= prints.len() - 1);

    cx.update(|window, cx| stage.sweep(Some(window), cx));
    assert_eq!(stage.waste(), 0);
}

#[gpui::test]
fn should_leave_nothing_behind_when_it_goes(cx: &mut TestAppContext) {
    let (view, cx) = alone(cx, "ada");
    let stage = view.read_with(cx, |view, _| view.stage.clone());
    let print = view.read_with(cx, |view, _| view.print.as_ref().map(Rc::downgrade));

    drop(view);
    cx.update(|window, cx| {
        window.replace_root(cx, |_, _| Room(Box::new(|_, _| div().into_any_element())));
    });
    // gpui lets go of what the last frame had when something else happens.
    cx.update(|_, _| ());

    assert_eq!(print.map(|print| print.strong_count()), Some(0));
    assert_eq!(stage.waste(), 0);
}

#[gpui::test]
fn should_have_no_picture_while_it_is_out_of_sight(cx: &mut TestAppContext) {
    let view = cx.update(|cx| cx.new(|cx| BotijoView::new("ada", cx)));
    let top = Rc::new(Cell::new(0.0));
    let (shown, told) = (view.clone(), Rc::clone(&top));
    let (room, cx) = room(cx, move |_, _| {
        let moved = div().absolute().top(px(told.get())).child(shown.clone());

        div().size_24().overflow_hidden().relative().child(moved)
    });
    let has_print = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.print.is_some());

    assert!(has_print(cx));

    top.set(300.0);
    room.update(cx, |_, cx| cx.notify());
    assert!(!has_print(cx));

    top.set(20.0);
    room.update(cx, |_, cx| cx.notify());
    assert!(has_print(cx));
}

#[gpui::test]
fn should_send_its_picture_again_when_many_others_have_come(cx: &mut TestAppContext) {
    let (view, cx) = alone(cx, Options::new("ada").animate(Animate::Never));
    let print = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.print.clone());
    let first = print(cx).expect("a picture");

    cx.update(|window, _| window.refresh());
    assert!(print(cx).is_some_and(|print| Rc::ptr_eq(&print, &first)));

    view.read_with(cx, |view, _| view.stage.give(5 * 1024 * 1024));
    cx.update(|window, _| window.refresh());
    assert!(print(cx).is_some_and(|print| !Rc::ptr_eq(&print, &first)));
}
