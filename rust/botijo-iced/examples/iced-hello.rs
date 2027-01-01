//! The shortest app with a bot. It looks at the pointer and spins when you
//! click on it.
//!
//! ```sh
//! cargo run --release -p botijo-iced --example iced-hello
//! ```

use botijo_iced::{Gesture, botijo, play};
use iced::{Element, Task, widget::center};

#[derive(Clone, Debug)]
struct Clicked;

fn main() -> iced::Result {
    iced::application(|| (), update, view).title("Hello, ada").run()
}

fn update((): &mut (), Clicked: Clicked) -> Task<Clicked> {
    play("ada", Gesture::Spin)
}

fn view((): &()) -> Element<'_, Clicked> {
    center(botijo("ada").id("ada").size(240).follow(true).interactive(true).on_press(Clicked))
        .into()
}
