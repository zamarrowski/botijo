# botijo-gpui-demos

Three apps made with [gpui](https://gpui.rs) that have
[botijos](https://github.com/zamarrowski/botijo) in them.

```sh
cd examples/gpui
cargo run --release --bin gpui-hello    # The shortest app with a bot.
cargo run --release --bin gpui-gallery  # Everything they can be and do.
cargo run --release --bin gpui-agents   # A crew at work. Talk to them.
```

To start your own, copy [`Cargo.toml`](Cargo.toml) and
[`gpui-hello.rs`](src/bin/gpui-hello.rs). gpui opens its windows with another crate,
`gpui_platform`, and the features say what it can open them in:

```rust
use gpui_platform::application;

fn main() {
    application().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Hello)).detach_and_log_err(cx);
        cx.activate(true);
    });
}
```

They have a workspace of their own, because `gpui_platform` and egui do not agree on the version
of a crate that both need.
