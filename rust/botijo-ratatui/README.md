# botijo-ratatui

Living [botijo](https://zamarrowski.github.io/botijo/) avatars for
[ratatui](https://ratatui.rs). Each name has its own bot, and it shows what your agent is
up to with two eyes and the way its body moves. It is a widget like any other, and its
state is a bot that is alive.

## Add it

```sh
cargo add --git https://github.com/zamarrowski/botijo botijo botijo-ratatui
```

It works with ratatui 0.30.

## Use it

```rust
use std::time::{Duration, Instant};

use botijo::{Options, State};
use botijo_ratatui::{Botijo, BotijoState, ask_terminal};
use ratatui::crossterm::event;

fn main() -> std::io::Result<()> {
    // What this terminal can show. Ask before anything else reads the keyboard.
    let widget = Botijo::new().profile(ask_terminal(Duration::from_millis(500)));
    let mut ada = BotijoState::new(Options::new("ada").state(State::Thinking));

    ratatui::run(|terminal| {
        let mut last = Instant::now();

        loop {
            terminal.draw(|frame| frame.render_stateful_widget(&widget, frame.area(), &mut ada))?;

            // Thirty frames a second, or sooner if something happens.
            if event::poll(Duration::from_millis(33))? && event::read()?.is_key_press() {
                break Ok(());
            }

            ada.advance(last.elapsed());
            last = Instant::now();
        }
    })
}
```

One `Botijo` is enough for all your bots, since it is only about the terminal. Each bot has
a `BotijoState` of its own, which you keep between frames:

| | |
| --- | --- |
| `update(options)` | Another state, finish, badge, colour... It finds its own way there |
| `play(gesture)` | Something to do once, such as `Gesture::Nod` |
| `set_level(0.0..=1.0)` | How loud it is, for `speaking` and `listening` |
| `set_pointer(position)`, `press()`, `release()` | The mouse, in cells of the screen |
| `look_at(position)` | Something to look at, such as the cursor |
| `advance(elapsed)` | Lets time pass. Returns whether there is anything new to draw |

## Time

Nothing moves by itself. Your loop says how much time went by with `advance`, thirty times a
second or so. When `is_awake()` is false for all of your bots, the loop can wait for the next
event without a time limit.

## Space

A bot goes in the middle of its area, as large as it can be and never stretched. Cells are
twice as high as wide, so 16 × 8 is a square. These are good sizes:

| | |
| --- | --- |
| 6 × 3 | The smallest that still has a face, with quadrants or finer |
| 8 × 4 | A row in a list. It reads well in any terminal |
| 24 × 12 | A portrait, with its badge |

It never draws outside of its area. To see it jump, leave it a couple of rows more than it
needs. What your app had drawn behind it stays there.

## The terminal

Without a profile it draws with half blocks in 24 bits of colour, which works nearly
everywhere. `ask_terminal` asks the terminal what it is and which colour it has behind the
text, also over SSH and inside of tmux. Then bots have up to four times the detail, and their
edges melt into the background. You can also choose by hand:

```rust
Botijo::new().blocks(Blocks::Quadrant).colors(Colors::Ansi256).background(Rgb(26, 27, 38))
```

## Real pixels

Ghostty and kitty can show pictures among the text. With the feature `pixels`, bots are as
sharp there as in a web page, even in very few cells:

```sh
cargo add --git https://github.com/zamarrowski/botijo botijo-ratatui --features pixels
```

```rust
Botijo::new().profile(ask_terminal(Duration::from_millis(500))).pixels(true)
```

Any other terminal still gets characters. Before you turn it on:

- It sends much more, as you can see [below](#what-it-costs).
- The first cell of the area brings the picture. If your app draws something over it, such as a
  window, the bot should not move until it is gone.
- When it is over 256 pixels high, the text beside the bot in its area goes away. Only its
  background stays.
- In tmux it needs `set -g allow-passthrough on`. The cursor may flash in a corner of the screen,
  since tmux takes it there each time it lets something through.

## Examples

From the folder `rust` of the repository. They quit with `q`, Esc or Ctrl+C.

```sh
# Five agents at work, which change by themselves. Sometimes one needs you
cargo run --release -p botijo-ratatui --example agents
# It listens, thinks and answers
cargo run --release -p botijo-ratatui --example chat
# It talks as loud as a voice does
cargo run --release -p botijo-ratatui --example voice
```

With `--features pixels`, they draw with real pixels in Ghostty and kitty.

In `chat`, `q` is a letter: send it as a message. `voice` makes its own voice up, or takes
yours:

```sh
arecord -q -t raw -f FLOAT_LE -r 16000 | cargo run --release -p botijo-ratatui --example voice
```

## What it costs

Ratatui only sends the cells that change. Measured with one bot in a terminal with octants:

| Cells | State | 30 frames a second | 60 frames a second |
| --- | --- | --- | --- |
| 8 × 4 | `thinking` | 8 kB/s, 1 % of a core | 10 kB/s, 2 % |
| 8 × 4 | `working` | 16 kB/s, 1 % | 22 kB/s, 3 % |
| 24 × 12 | `thinking` | 54 kB/s, 3 % | 64 kB/s, 4 % |
| 24 × 12 | `working` | 74 kB/s, 3 % | 112 kB/s, 5 % |
| 40 × 20 | `working` | 220 kB/s, 5 % | 359 kB/s, 9 % |

And with real pixels:

| Cells | State | 30 frames a second | 60 frames a second |
| --- | --- | --- | --- |
| 8 × 4 | `working` | 93 kB/s, 7 % | 177 kB/s, 12 % |
| 24 × 12 | `working` | 300 kB/s, 20 % | 562 kB/s, 36 % |

Those made of `plush`, `crochet` or `fuzz` take about twice as much when they are large.
