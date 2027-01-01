# botijo

Say it **boh·TEE·hoh**. [botijo](https://zamarrowski.github.io/botijo/)
is a library for JavaScript and Rust that turns a name into an animated SVG
character with one shape and two eyes. Try [your name](https://zamarrowski.github.io/botijo/#names)
or [see botijos in action](https://zamarrowski.github.io/botijo/#uses) in a
chat, a team meeting or a file transfer.

## Give an assistant a face

Install it from npm.

```sh
npm i botijo
```

To build it yourself, run `npm ci` and `npm pack` in the botijo
repository, then install the resulting `.tgz` in your app.

In React, `name` gives Ada her look. Let `state` follow the work she’s doing.

```tsx
import { Botijo } from 'botijo/react'

export const AdaStatus = ({ busy }: { busy: boolean }) => (
  <span role="status">
    <Botijo name="ada" size={48} state={busy ? 'thinking' : 'idle'} />
    {busy ? 'Ada is thinking' : 'Ada is ready'}
  </span>
)
```

The text carries the status for screen readers. A botijo is decorative by
default. Give it a `label` when the image itself needs a name. People who
prefer reduced motion see a still pose for each state.

For Vue, Svelte, Solid or Preact, import `Botijo` from `botijo/vue`,
`botijo/svelte`, `botijo/solid` or `botijo/preact`.
[Choose your framework](https://zamarrowski.github.io/botijo/#start) or
[give a coding assistant the installation prompt](https://zamarrowski.github.io/botijo/install.md).

## Use plain JavaScript

Start with `<div id="avatar"></div>` in the page. Once it exists, mount a
botijo and update it when Ada starts reading.

```js
import { mountBotijo } from 'botijo'

const ada = mountBotijo('#avatar', { name: 'ada', size: 48 })
ada.update({ state: 'reading' })
```

Call `ada.destroy()` when you remove the view.

## Use Rust

The same name gives the same character in a terminal or in a native app. Add the
crate for the library that draws your interface: `botijo-ratatui`,
`botijo-gpui`, `botijo-egui` or `botijo-iced`.

```sh
cargo add botijo-ratatui
```

For anything else, add `botijo` and show the pixels that it paints.

```rust
use botijo::{Options, Portrait, State};

let mut ada = Portrait::new(Options::new("ada").state(State::Reading));

// On each frame:
ada.advance(1.0 / 60.0);
ada.paint(192); // Its picture, 192 pixels wide and high, if it has changed
```

To meet Ada in your shell, run `cargo install botijo-cli` and then `botijo ada`.
Each crate has its own guide in the
[Rust folder](https://github.com/zamarrowski/botijo/tree/main/rust) of the
repository.

## Make it yours

In the [playground](https://zamarrowski.github.io/botijo/#make), choose the
shape, eyes, colours and finish in **Design**. Try a state or a one-off
gesture in **Motion** and pin a badge to a corner. The badge shares the finish and has its own colour. In **Code**, copy the
snippet or save a still pose as JSON. To follow a
voice, [try the volume slider](https://zamarrowski.github.io/botijo/#voice)
and pass a `level` from 0 to 1 to a speaking or listening botijo.

[Paste a logo outline or radii](https://zamarrowski.github.io/botijo/#sculpt)
to make a custom shape with `defineShape`. To draw it outside the browser,
[use `poseOf`](https://zamarrowski.github.io/botijo/docs/#pose) for the geometry
and colours.

## Save an SVG

For a static site, generate an SVG string at build time and save it as a file.

```js
import { renderBotijo } from 'botijo'

const svg = renderBotijo({ name: 'ada', state: 'happy', size: 96 })
```

Use `recordBotijo` for a self-contained animated SVG.
[Share a preview or download the file](https://zamarrowski.github.io/botijo/#url).
To set the character’s options in an image URL, use `serveBotijo` from
`botijo/server` on your own server. Anyone with the link can read the name,
so pick a public ID.

## Learn more

- [API guide](https://zamarrowski.github.io/botijo/docs/)
- [Full README](https://zamarrowski.github.io/botijo/llms-full.txt)
- [Guide for agents](https://zamarrowski.github.io/botijo/llms.txt)
- [About the MIT-licensed project](https://zamarrowski.github.io/botijo/about/)
- [Contact](https://zamarrowski.github.io/botijo/contact/)
- [Privacy](https://zamarrowski.github.io/botijo/privacy/)
