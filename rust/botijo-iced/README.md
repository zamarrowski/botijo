# botijo-iced

Animated avatars for [iced](https://iced.rs). One shape, two eyes, and the rest is how they move:
[botijo](https://github.com/zamarrowski/botijo) as a widget.

```rust
use botijo_iced::{State, botijo};

botijo("ada").state(State::Thinking).size(96)
```

Every name has a bot of its own. Ask for something else in your next `view`, another state or another
shape, and its springs take it there.

## Add it

```sh
cargo add --git https://github.com/zamarrowski/botijo botijo-iced
```

It works with iced 0.14.

## Use it

```rust
use botijo_iced::{Gesture, botijo, play};
use iced::{Element, Task};

#[derive(Clone)]
enum Message {
    Greet,
}

fn update(_: &mut (), message: Message) -> Task<Message> {
    match message {
        Message::Greet => play("ada", Gesture::Spin),
    }
}

fn view(_: &()) -> Element<'_, Message> {
    botijo("ada").id("ada").size(96).follow(true).interactive(true).on_press(Message::Greet).into()
}
```

- **It takes a square of its size.** Jumps are painted a bit out of it, over what is around.
- **`on_press`** publishes a message when someone clicks on it. Without one, clicks go to whatever is
  around it, such as a `button`.
- **`follow`** makes it look at the pointer wherever it goes, and **`look_at`** at a point of the
  window.
- **`interactive`** makes it perk up under the pointer and give way when pressed.
- **`level`** is how loud it is while it is `speaking` or `listening`, from 0 to 1. Give it the
  latest in each `view`.
- **`play`** is a task that makes the bot with that `id` do a one-off gesture, and **`enter`** is one
  for the first time that it is seen: `.enter(Gesture::Pop)`.
- **In a `tooltip` it keeps still**, because iced draws what is in there but never tells it the time.
  In a `hover` or a `float` it is alive.

A bot asks for another frame only while it has something left to do. Living ones always have, so for
an app that rests, let them move only under the pointer with `.animate(Animate::Hover)`, or not at
all with `Animate::Never`, which is also what to do for people who prefer less motion.

## Sharp on any screen

Bots are painted with one pixel for each of the screen. iced does not tell its widgets how many there
are, so they ask the graphics card through the `wgpu` feature, which is on by default.

The software renderer has no answer. On a dense screen, ask the window and tell them:
`.scale_factor(factor)`, with what `iced::window::scale_factor` says.

## See it

```sh
cargo run --release -p botijo-iced --example iced-hello
cargo run --release -p botijo-iced --example iced-gallery
```
