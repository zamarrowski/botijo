# botijo in Rust

Animated avatars with one shape and two eyes, for terminals, native apps and servers. The
same name gives the same bot here and on the web, and it moves the same.

| Crate                              | What it gives you                                                       |
| ---------------------------------- | ----------------------------------------------------------------------- |
| [`botijo`](botijo)                 | A living bot as pixels, characters, SVG or shapes. The rest stand on it |
| [`botijo-cli`](botijo-cli)         | The `botijo` command: a bot in your shell, or at work under any other   |
| [`botijo-ratatui`](botijo-ratatui) | A widget for terminal apps made with ratatui                            |
| [`botijo-gpui`](botijo-gpui)       | An element for gpui                                                     |
| [`botijo-egui`](botijo-egui)       | A widget for egui                                                       |
| [`botijo-iced`](botijo-iced)       | A widget for iced                                                       |

Anything else that can show a picture only needs `botijo`. There are examples with
[a bare window](examples/window), [Bevy](examples/bevy) and [Slint](examples/slint).

## Add them

They are on [crates.io](https://crates.io/search?q=botijo):

```sh
cargo add botijo-ratatui
cargo install botijo-cli
```

They need Rust 1.88, but egui needs 1.95 and gpui needs 1.100.

## See them

From this folder. In a terminal, also over SSH:

| Command                                                  | What you get                              |
| -------------------------------------------------------- | ----------------------------------------- |
| `cargo run --release -p botijo-cli -- ada`               | A bot. Any name has its own               |
| `cargo run --release -p botijo-cli -- gallery`           | All they can be, to try with the keyboard |
| `cargo run --release -p botijo-cli -- run -- cargo test` | A bot at work while a command runs        |
| `cargo run --release -p botijo-ratatui --example agents` | Five agents that do their own thing       |
| `cargo run --release -p botijo-ratatui --example chat`   | A bot to talk to                          |
| `cargo run --release -p botijo-ratatui --example voice`  | A bot that speaks as loud as a voice does |

In a window:

| Command                                                                           | What you get                            |
| --------------------------------------------------------------------------------- | --------------------------------------- |
| `cargo run --release --manifest-path examples/gpui/Cargo.toml --bin gpui-agents`  | A crew at work in an app made with gpui |
| `cargo run --release --manifest-path examples/gpui/Cargo.toml --bin gpui-gallery` | All they can be, in gpui                |
| `cargo run --release -p botijo-egui --example egui-gallery`                       | The same in egui                        |
| `cargo run --release -p botijo-iced --example iced-gallery`                       | And in iced                             |
| `cargo run --release -p botijo-window -- ada`                                     | A bot in a window without any library   |

The shortest app with a bot of each library is in `gpui-hello`, `egui-hello` and
`iced-hello`. On Linux, windows need some packages to build. In Debian and Ubuntu:
`libfontconfig-dev`, `libwayland-dev`, `libxcb1-dev`, `libxkbcommon-dev` and
`libxkbcommon-x11-dev`.

As files, or from a server:

| Command                                                   | What you get                                      |
| --------------------------------------------------------- | ------------------------------------------------- |
| `cargo run --release --example svg`                       | `sheet.svg`, with every finish in every state     |
| `cargo run --release --example film`                      | `happy.svg`, which moves by itself in any `<img>` |
| `cargo run --release --features png --example png -- ada` | `ada.png`                                         |
| `cargo run --release --example server`                    | A bot in each URL, and a page with a few of them  |
