//! The shortest app with a bot in it.

use botijo_gpui::{Options, State, botijo};
use gpui::{App, Context, Render, Window, WindowOptions, div, prelude::*, white};
use gpui_platform::application;

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let ada =
            Options::new("ada").state(State::Happy).size(240.0).follow(true).interactive(true);

        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(white())
            .child(botijo("ada", ada))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Hello)).detach_and_log_err(cx);
        cx.activate(true);
    });
}
