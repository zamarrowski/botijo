# botijo

Animated avatars with one shape and two eyes, for terminals, native apps and servers.
This is [botijo](https://github.com/zamarrowski/botijo) in Rust: the same name gives the
same bot here and on the web, and it moves the same.

```bash
cargo add --git https://github.com/zamarrowski/botijo botijo
```

This crate gives you a living bot as pixels, as characters, as SVG or as plain shapes, and
you put it wherever you want. For some places that is done already:

| You write                       | You want                                    |
| ------------------------------- | ------------------------------------------- |
| A terminal app with ratatui     | [`botijo-ratatui`](../botijo-ratatui)       |
| An app with gpui                | [`botijo-gpui`](../botijo-gpui)             |
| An app with egui                | [`botijo-egui`](../botijo-egui)             |
| An app with iced                | [`botijo-iced`](../botijo-iced)             |
| With any other GUI or an engine | This one, and its [pixels](#pixels)         |
| For a terminal in your own way  | This one, and its [characters](#characters) |
| A server, a file or an e-mail   | This one, and its [SVG](#svg)               |
| Nothing, you are in a shell     | [`botijo-cli`](../botijo-cli)               |

## Alive

Tell it what goes on, let time pass, and draw it as often as you like. Everything it does
goes through springs, so it finds its own way from one thing to the next.

```rust
use botijo::{Bot, Gesture, Options, State};

let ada = Options::new("ada").state(State::Thinking).size(96.0);
let mut bot = Bot::new(ada.clone());

// On each frame:
bot.advance(1.0 / 60.0);
let drawing = bot.drawing();

// When something happens:
bot.update(ada.state(State::Success));
bot.play(Gesture::Nod);
bot.look_at([400.0, 20.0]);
```

`advance` says whether there is anything left to do. While it does not, or while
`is_awake` is false, you can stop calling it. A bot that lives all the time always has:
with `Animate::Hover` it only moves when something happens to it, and with
`Animate::Never` it holds still, for whoever prefers reduced motion.

Give it the pointer with `set_pointer`, `press` and `release`. It matters to a bot that has
`follow` (it looks at it) or `interactive` (it perks up under it, and gives way when
pressed). `set_level` tells it how loud it is, for `speaking` and `listening`; a `Meter`
turns sound into that.

## Pixels

`Portrait` is a bot with its picture. It is only painted again when there is something new
to see.

```rust
use botijo::{Options, Portrait, State};

let mut portrait = Portrait::new(Options::new("ada").state(State::Working)).margin(0.3);

// On each frame:
let goes_on = portrait.advance(1.0 / 60.0);

if let Some(picture) = portrait.paint(192) {
    // It has changed. Send `picture.premultiplied()` to the screen: a square of
    // `picture.side()` pixels, that goes `picture.margin()` up and to the left.
}
```

- `size` is how large it looks, in the pixels of your layout. Below 48 it has fewer details
  and bigger eyes. `paint` takes how many pixels that is on the screen, so that it is sharp
  on any of them.
- The margin is for jumps, which leave the canvas. It is a share of its side.
- Pixels are RGBA, multiplied by their alpha. `straight()` gives them as they are.
- For a single drawing, use a `Painter`. With the `png` feature, a picture turns into a
  file.

## Characters

With the `terminal` feature, a drawing turns into text with colours. `Profile` finds out
which characters and how many colours a terminal has.

```rust
use botijo::{Bot, Options, terminal::{CellPainter, Profile}};

let mut painter = CellPainter::new().profile(&Profile::from_env());
let mut bot = Bot::new(Options::new("ada").size(painter.size_in(24, 12)));

// On each frame:
bot.advance(1.0 / 30.0);

let cells = painter.paint(&bot.drawing(), 24, 12); // Columns and rows.

print!("{cells}"); // Or give each one to the library that draws your screen.
```

## SVG

```rust
use botijo::{Finish, Options, State};

let ada = Options::new("ada").state(State::Love).finish(Finish::Plush);

let svg = botijo::render(&ada); // Holds still.
let film = botijo::record(&ada); // Moves by itself, even in an `<img>`.
let uri = botijo::data_uri(&ada); // For `src` or CSS `url()`.
```

It is the markup that the web version writes, so you can render a bot on your server and
bring it to life in the browser with `botijo`.

## Shapes

With a renderer of your own, `drawing.shapes()` gives outlines and colours with all the
movement in them. `quads` turns an outline into the curves that every path has.

```rust
use botijo::{Drawing, Options, quads};

let shapes = Drawing::still(&Options::new("ada")).shapes();

if let Some((start, curves)) = quads(&shapes.body) {
    // path.move_to(start);
    for [control, end] in curves {
        // path.quad_to(control, end);
    }

    // path.close();
}
```

## Yours to change

Every option of the web is here, with the same names: 25 states, 18 shapes, 9 finishes, 9
gestures, badges, any colour or two. You can also make your own.

```rust
use botijo::{
    Channel, Gesture, GestureSpec, Options, ShapeDefinition, State, StateSpec, define_shape,
};

let mouse = define_shape(
    &ShapeDefinition::parts([[0.0, 8.0, 28.0], [-26.0, -20.0, 17.0], [26.0, -20.0, 17.0]])
        .softness(4.0),
);
let focused = StateSpec::from(State::Working)
    .named("focused")
    .pose([(Channel::Open, 0.5)])
    .every(Gesture::Nod, 4.0);
let shrug = GestureSpec::new(0.8).track(Channel::Y, [0.0, -6.0, 0.0]);

let options = Options::new("ada").shape(mouse).state(focused);
```

## Coming from the web

| `botijo` on npm             | Here                                                     |
| --------------------------- | -------------------------------------------------------- |
| `renderBotijo(options)`     | `render(&options)`                                       |
| `recordBotijo(options)`     | `record(&options)`                                       |
| `botijoDataUri(options)`    | `data_uri(&options)`                                     |
| `poseOf(options, time)`     | `Drawing::at(&options, time).shapes()`                   |
| `mountBotijo(element, …)`   | `Bot` or `Portrait`                                      |
| `defineState`               | `StateSpec::new("…")` or `StateSpec::from(State::Happy)` |
| `defineGesture`             | `GestureSpec::new(seconds)`                              |
| `defineShape`               | `define_shape`                                           |
| `createMeter`               | `Meter`                                                  |

## Features

- `paint` (on by default): pixels.
- `terminal`: characters.
- `png`: pictures as files.
- `serde`: options from JSON and the like, with the names of the web.

Rust 1.88 or newer. MIT.
