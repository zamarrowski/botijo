//! From gpui 0.3 on, nothing is hovered from when people type until the pointer
//! moves, and the pointer stays where a finger was. These tests need what it has
//! to test with, and Rust 1.100:
//!
//! ```bash
//! cargo test -p botijo-gpui --no-default-features \
//!     --features gpui-0-3,gpui-0-3/test-support --test pointer
//! ```

extern crate gpui_0_3 as gpui;

use std::time::Duration;

use botijo_gpui::{Animate, BotijoView, Options};
use gpui::{
    AppContext as _, Context, Div, Entity, InteractiveElement as _, IntoElement, Modifiers,
    MouseButton, ParentElement as _, Pixels, Point, Render, Styled as _, TestAppContext,
    TouchEvent, TouchId, TouchPhase, VisualTestContext, Window, div, point, px,
};

const FRAME: Duration = Duration::from_millis(16);
const NO_KEYS: Modifiers =
    Modifiers { control: false, alt: false, shift: false, platform: false, function: false };

/// A bot in the corner of a window, and what its left half is under.
struct Room {
    ada: Entity<BotijoView>,
    lid: Option<fn(Div) -> Div>,
}

impl Render for Room {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let lid = self.lid.map(|lid| lid(div().absolute().top_0().left_0().w(px(32.0)).h_full()));

        div().size_full().child(self.ada.clone()).children(lid)
    }
}

fn room(cx: &mut TestAppContext, ada: Options) -> (Entity<Room>, &mut VisualTestContext) {
    cx.add_window_view(|_, cx| Room { ada: cx.new(|cx| BotijoView::new(ada, cx)), lid: None })
}

fn cover(room: &Entity<Room>, cx: &mut VisualTestContext, lid: fn(Div) -> Div) {
    room.update(cx, |room, cx| {
        room.lid = Some(lid);
        cx.notify();
    });
}

fn live(cx: &mut VisualTestContext, frames: usize) {
    for _ in 0..frames {
        cx.executor().advance_clock(FRAME);
        cx.update(Window::simulate_next_frame);
    }
}

fn tap(cx: &mut VisualTestContext, position: Point<Pixels>) {
    for phase in [TouchPhase::Started, TouchPhase::Ended] {
        cx.simulate_event(TouchEvent { id: TouchId(1), phase, position, ..Default::default() });
    }
}

fn is_awake(room: &Entity<Room>, cx: &mut VisualTestContext) -> bool {
    room.read_with(cx, |room, cx| room.ada.read(cx).bot().is_awake())
}

/// Whether it is off the ground.
fn is_up(room: &Entity<Room>, cx: &mut VisualTestContext) -> bool {
    room.read_with(cx, |room, cx| room.ada.read(cx).bot().drawing().pose().y < -1.0)
}

fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

#[gpui::test]
fn should_feel_the_pointer_while_people_type(cx: &mut TestAppContext) {
    let (room, cx) = room(cx, Options::new("ada").animate(Animate::Hover));

    cx.simulate_mouse_move(at(32.0, 32.0), None, NO_KEYS);
    cx.simulate_keystrokes("a");
    live(cx, 600);

    assert!(is_awake(&room, cx));
}

#[gpui::test]
fn should_hop_when_it_is_let_go_after_a_key(cx: &mut TestAppContext) {
    let (room, cx) = room(cx, Options::new("ada").interactive(true));
    let middle = at(32.0, 32.0);

    cx.simulate_mouse_move(middle, None, NO_KEYS);
    cx.simulate_mouse_down(middle, MouseButton::Left, NO_KEYS);
    cx.simulate_keystrokes("a");
    live(cx, 15);
    cx.simulate_mouse_up(middle, MouseButton::Left, NO_KEYS);
    live(cx, 15);

    assert!(is_up(&room, cx));
}

#[gpui::test]
fn should_not_notice_a_pointer_that_is_on_something_else(cx: &mut TestAppContext) {
    for lid in [Div::occlude, Div::block_mouse_except_scroll] {
        let (room, cx) = room(cx, Options::new("ada").animate(Animate::Hover));

        cover(&room, cx, lid);
        cx.simulate_mouse_move(at(16.0, 32.0), None, NO_KEYS);
        cx.simulate_keystrokes("a");
        assert!(!is_awake(&room, cx));

        cx.simulate_mouse_move(at(48.0, 32.0), None, NO_KEYS);
        cx.simulate_keystrokes("a");
        assert!(is_awake(&room, cx));
    }
}

#[gpui::test]
fn should_rest_when_a_key_opens_something_over_it(cx: &mut TestAppContext) {
    let (room, cx) = room(cx, Options::new("ada").animate(Animate::Hover));

    cx.simulate_mouse_move(at(16.0, 32.0), None, NO_KEYS);
    cx.simulate_keystrokes("a");
    cover(&room, cx, Div::occlude);
    live(cx, 600);

    assert!(!is_awake(&room, cx));
}

#[gpui::test]
fn should_forget_a_finger_that_has_gone(cx: &mut TestAppContext) {
    let ada = Options::new("ada").interactive(true).animate(Animate::Hover);
    let (room, cx) = room(cx, ada);

    tap(cx, at(32.0, 32.0));
    live(cx, 15);
    assert!(is_up(&room, cx));

    live(cx, 600);
    assert!(!is_awake(&room, cx));
}
