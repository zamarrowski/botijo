# botijo-window

A window with a [botijo](https://github.com/zamarrowski/botijo) in it, made with
[winit](https://docs.rs/winit) and [softbuffer](https://docs.rs/softbuffer) and without any GUI
library. If you can put pixels on a screen, you can do the same.

```sh
cargo run --release -p botijo-window -- ada
```

Any name will do instead of `ada`. The bot looks at the pointer, and a click takes it to its next
state.

All of it is in [`src/main.rs`](src/main.rs). It comes down to this:

```rust
let options = Options::new("ada").size(240.0).follow(true).interactive(true);
let mut portrait = Portrait::new(options).margin(0.3);

// On each frame, let time pass. Ask for another one while it returns `true`.
let goes_on = portrait.advance(seconds);

// Paint it with as many pixels as it takes on the screen.
if let Some(picture) = portrait.paint((240.0 * scale_factor).round() as u32) {
    // It has changed: put `picture.premultiplied()` on the screen.
}

// And tell it what goes on.
portrait.bot_mut().set_pointer([x, y]);
portrait.bot_mut().play(Gesture::Nod);
```
