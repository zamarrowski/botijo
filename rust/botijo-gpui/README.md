# botijo-gpui

Living [botijo](https://github.com/zamarrowski/botijo) avatars for
[gpui](https://gpui.rs): one shape and two eyes that tell what an agent is up to, next to a
message, in a sidebar or as the large face of an assistant. The same name gives the same
bot here and on the web.

```bash
cargo add botijo-gpui
```

## One more element

Give `botijo` an id and some options. gpui keeps the bot alive for as long as there is one
with that id, so you only say what it should be now and it finds its own way there.

```rust
use botijo_gpui::{Options, State, botijo};
use gpui::{IntoElement, div, prelude::*};

fn message(id: usize, text: String, is_writing: bool) -> impl IntoElement {
    let state = if is_writing { State::Writing } else { State::Idle };
    let ada = Options::new("ada").state(state).size(32.0);

    div().flex().gap_2().child(botijo(("ada", id), ada)).child(text)
}
```

It is an element as any other: it has styles, `on_click`, `hover` and the rest. It takes
the size of its options in the layout, and its jumps go beyond that without moving
anything. It is painted for the pixels of the screen, so it is sharp at any scale.

## A bot that your app keeps

When things happen to a bot, and not only change in it, keep it in an `Entity`. It plays
gestures, it hears how loud it is and it looks where you tell it.

```rust
use botijo_gpui::{BotijoView, Gesture, Options, State};
use gpui::{Context, Entity, IntoElement, Render, Window, div, prelude::*};

struct Assistant {
    face: Entity<BotijoView>,
}

impl Assistant {
    fn new(cx: &mut Context<Self>) -> Self {
        let ada = Options::new("ada").size(160.0).follow(true).interactive(true);

        Self { face: cx.new(|cx| BotijoView::new(ada, cx)) }
    }

    fn finish(&mut self, cx: &mut Context<Self>) {
        self.face.update(cx, |face, cx| {
            face.set_state(State::Success, cx);
            face.play(Gesture::Nod, cx);
        });
    }
}

impl Render for Assistant {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(self.face.clone())
    }
}
```

- `set_options`, `set_state` and `play` say what it does.
- `set_level` is how loud it is, from 0 to 1, while it speaks or listens.
- `look_at` takes a point of the window, as the events of gpui have it.

## The pointer

With `follow`, a bot looks at the pointer wherever it is in the window. With `interactive`,
it perks up under it and gives way when it is pressed. Clicks reach your app as if the bot
was not there, and a bot that is under something else does not notice the pointer.

## What it costs

A bot only asks for a frame while it is awake, and the window is only drawn again if it has
changed enough to be seen. All the bots of an app share 4 ms of each frame: in a crowd, the
ones that do not fit go first in the next one. `Plush`, `Crochet` and `Fuzz` take from two to
five times more than the other finishes, so keep them for a few.

Where many of them are together, as in a long chat, let them rest. With `Animate::Hover`
they move under the pointer and when something changes, and with `Animate::Never` they hold
still. Neither of them costs anything while they do.

gpui draws the whole window for each change, and not only the bot. If yours takes long to
draw, put the parts without bots in views and use `AnyView::cached`.

## Colours

`rgb_of` takes the colours of your theme. The eyes of a bot with the `Glass` finish have the
colour of the text around it.

```rust
use botijo_gpui::{Options, rgb_of};

let ada = Options::new("ada").color(rgb_of(gpui::rgb(0x3b6cff)));
```

## Which gpui

| Your app has | In your `Cargo.toml`                                                                   |
| ------------ | -------------------------------------------------------------------------------------- |
| gpui 0.2     | `botijo-gpui = "0.1"`                                                                  |
| gpui 0.3     | `botijo-gpui = { version = "0.1", default-features = false, features = ["gpui-0-3"] }` |

gpui 0.3.0 needs Rust 1.100, although it does not say so.

gpui 0.2.2 brings an `xattr` that does not compile with the newest `libc`. An app that already
builds has an older one in its `Cargo.lock`. A new app can go back to it with
`cargo update -p libc --precise 0.2.189`. If Cargo says that some other crate needs a newer one,
take that crate to its version before with the same command, and try again.

## Demos

From the `rust` folder of the repository:

```bash
cargo run --release -p botijo-gpui --example gpui-hello    # The shortest app with a bot.
cargo run --release -p botijo-gpui --example gpui-gallery  # Everything they can be and do.
cargo run --release -p botijo-gpui --example gpui-agents   # A crew at work. Talk to them.
```

On Linux they need the libraries that gpui does: `libfontconfig-dev`, `libwayland-dev`,
`libxcb1-dev`, `libxkbcommon-dev` and `libxkbcommon-x11-dev` in Debian and Ubuntu.

Rust 1.88 or newer. MIT.
