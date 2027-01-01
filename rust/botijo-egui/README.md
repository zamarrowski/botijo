# botijo-egui

Animated avatars for [egui](https://egui.rs). One shape, two eyes, and the rest is how they move:
[botijo](https://github.com/zamarrowski/botijo) as a widget.

```rust
use botijo_egui::{Botijo, State};

ui.add(Botijo::new("ada").state(State::Thinking).size(96.0));
```

Every name has a bot of its own. Ask for something else on the next frame, another state or another
shape, and its springs take it there.

## Add it

```sh
cargo add --git https://github.com/zamarrowski/botijo botijo-egui
```

It works with egui 0.38, in eframe or in any other app that draws it, and with any renderer.

## Use it

```rust
use botijo_egui::{Botijo, Gesture, ResponseExt as _};

let ada = ui.add(Botijo::new("ada").size(96.0).follow(true).interactive(true));

if ada.clicked() {
    ada.play(Gesture::Spin);
}
```

- **It takes a square of its size**, and you get a `Response` as from any other widget. Jumps are
  painted a bit out of the square, over what is around.
- **`follow`** makes it look at the pointer wherever it goes, and **`look_at`** at a point of the
  ui, such as `button.rect.center()`.
- **`interactive`** makes it perk up under the pointer and give way when pressed.
- **`level`** is how loud it is while it is `speaking` or `listening`, from 0 to 1. Give it the
  latest on each frame.
- **`play`** on its response does a one-off gesture, and **`enter`** one for the first time that it
  is seen: `.enter(Gesture::Pop)`.
- **`id_salt`** keeps each bot with its own life in a list that changes.

A bot asks for another frame only while it has something left to do. Living ones always have, so
for an app that rests, let them move only under the pointer with `.animate(Animate::Hover)`, or not
at all with `Animate::Never`, which is also what to do for people who prefer less motion.

It is painted with one pixel for each of the screen, whatever the scale. Each bot has one texture,
which only changes when its picture does and goes away with it.

## See it

```sh
cargo run --release -p botijo-egui --example egui-hello
cargo run --release -p botijo-egui --example egui-gallery
```
