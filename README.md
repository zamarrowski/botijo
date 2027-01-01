<p align="center">
  <a href="https://zamarrowski.github.io/botijo/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/botijo-dark.svg">
      <img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/botijo-light.svg" alt="botijo, written with four round glossy botijos in place of the o's and the dots. The o's keep turning into flowers, cats, hexagons and clouds." width="640">
    </picture>
  </a>
</p>

<p align="center">
  Animated SVG avatars for React, Vue, Svelte, Solid, Preact and plain JavaScript.<br>
  In Rust too, for terminals and native apps.<br>
  One shape. Two eyes. The rest is how they move.
</p>

<p align="center">
  <a href="https://www.npmjs.com/package/botijo"><img src="https://img.shields.io/npm/v/botijo?color=3b6cff" alt="Version on npm"></a>
  <a href="https://crates.io/crates/botijo"><img src="https://img.shields.io/crates/v/botijo?color=3b6cff" alt="Version on crates.io"></a>
  <a href="https://github.com/zamarrowski/botijo/actions/workflows/ci.yml"><img src="https://github.com/zamarrowski/botijo/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/zamarrowski/botijo/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-3b6cff" alt="MIT license"></a>
</p>

<p align="center">
  <strong><a href="https://zamarrowski.github.io/botijo/">Meet them, and make your own →</a></strong>
</p>

```tsx
import { Botijo } from 'botijo/react'

<Botijo name="ada" state="thinking" size={96} />
```

- **Every name has one.** The same name gives the same botijo on every machine. No images
  to store or serve.
- **25 states** for whatever your agent is up to, told with two eyes and the way a body
  moves. Any state flows into any other, on springs.
- **Yours to change.** 18 shapes, 6 pairs of eyes, 9 finishes, any colour or two, and
  bodies and states of your own.
- **Small and polite.** About 24 kB for React, minified and Brotli-compressed.
  No dependencies, no stylesheet.
  Rendered on the server, still for people who prefer reduced motion, asleep when off
  screen.

## Install

```bash
npm i botijo
```

Rust has [crates for terminals and native apps](#in-rust), which begin with `cargo add botijo`.

Prefer to inspect the code and build it yourself? Clone the repository, run
`npm ci` and `npm pack`, then install the resulting `.tgz` in your app. You can also
[give your coding agent the installation prompt](https://zamarrowski.github.io/botijo/install.md).

Use React 18+, Vue 3.3+, Svelte 5, Solid 1.8+ or 2, Preact 10.7+, or plain JavaScript.

## Use it

### React

```tsx
import { useRef } from 'react'
import type { BotijoElement } from 'botijo/react'
import { Botijo } from 'botijo/react'

export const Avatar = ({ user }: { user: string }) => {
  const botijo = useRef<BotijoElement>(null)

  return (
    <Botijo
      ref={botijo}
      name={user}
      size={96}
      interactive
      onClick={() => botijo.current?.play('spin')}
    />
  )
}
```

The ref is the `<svg>` itself, with a `play` method on it. Everything that is not an
option (`className`, `style`, `onClick`…) goes to the `<svg>`.

### Vue

```vue
<script setup>
import { ref } from 'vue'
import { Botijo } from 'botijo/vue'

defineProps(['user'])

const botijo = ref()
</script>

<template>
  <Botijo
    ref="botijo"
    :name="user"
    :size="96"
    interactive
    @click="botijo.play('spin')"
  />
</template>
```

### Svelte

```svelte
<script>
  import { Botijo } from 'botijo/svelte'

  let { user, status } = $props()
  let botijo
</script>

<Botijo
  bind:this={botijo}
  name={user}
  state={status}
  size={96}
  interactive
  onclick={() => botijo.play('spin')}
/>
```

Svelte 5 or newer. `bind:this` gives you `play`, `lookAt` and `element`, the `<svg>`
itself. In TypeScript, write `let botijo: Botijo`. Everything that is not an option (`class`,
`style`, `onclick`, attachments…) goes to the `<svg>`. SvelteKit renders it on the server
with nothing to set up.

### Solid

```tsx
import type { BotijoElement } from 'botijo/solid'
import { Botijo } from 'botijo/solid'

export const Avatar = (props: { user: string; busy: boolean }) => {
  let botijo: BotijoElement | undefined

  return (
    <Botijo
      ref={botijo}
      name={props.user}
      state={props.busy ? 'thinking' : 'idle'}
      size={96}
      interactive
      onClick={() => botijo?.play('spin')}
    />
  )
}
```

It works with Solid 1.8 or newer and with Solid 2. The ref is the `<svg>` itself, and
everything that is not an option goes to it. The server draws the botijo and the browser picks
it up without a flash.

Vite, SolidStart and Astro need no setup. In Solid 1, other bundlers have to resolve the
`solid` condition: in esbuild, `conditions: ['solid', 'browser']`.

### Preact

```tsx
import { useRef } from 'preact/hooks'
import type { BotijoElement, State } from 'botijo/preact'
import { Botijo } from 'botijo/preact'

export const Avatar = ({ user, status }: { user: string; status: State }) => {
  const botijo = useRef<BotijoElement>(null)

  return (
    <Botijo
      ref={botijo}
      name={user}
      state={status}
      size={96}
      onClick={() => botijo.current?.play('spin')}
    />
  )
}
```

Preact 10.7 or newer, without `preact/compat`. The ref is the `<svg>` itself, and
everything that is not an option (`class`, `style`, `onClick`…) goes to it.
`preact-render-to-string` draws the botijo on the server, and `hydrate` keeps that `<svg>`.

Options take signals too: with `state={signal}`, a change renders the botijo and not its
parent. If your app already aliases React to `preact/compat`, `botijo/react` works as well.

### Anywhere else

```ts
import { mountBotijo } from 'botijo'

const botijo = mountBotijo('#avatar', { name: 'ada', size: 96 })

botijo.update({ state: 'thinking', shape: 'cloud' })
botijo.play('spin')
botijo.destroy()
```

Change `shape` to morph from one body to another. Play `spin` for a sideways turn
or `flip` for a somersault. Both give a sense of depth using SVG.

### On the server

All of them render the botijo on the server and pick it up in the browser without a flash.
For a file, a template or a plain `<img>` there is a string:

```ts
import { botijoDataUri, renderBotijo } from 'botijo'

renderBotijo({ name: 'ada', state: 'happy', size: 256 }) // '<svg …'
botijoDataUri({ name: 'ada' }) // 'data:image/svg+xml,…', ready for src or url()
```

Emails and link previews want a PNG. Pass the string to an SVG renderer, such as
[resvg](https://github.com/thx/resvg-js):

```ts
import { Resvg } from '@resvg/resvg-js'

const png = new Resvg(renderBotijo({ name: 'ada', size: 512 })).render().asPng()
```

### Draw a pose outside the browser

`poseOf` runs in Node and returns plain numbers, colours and arrays. Send the result
as JSON to a native app, a game or a bot that draws its own images.

```js
import { poseOf } from 'botijo'

const frame = poseOf({
  name: 'ada',
  state: 'thinking',
  finish: 'flat',
  time: 0.8,
  pose: { yaw: 0.4 },
})

const json = JSON.stringify(frame)
```

Leave out `time` for the still pose. A time in seconds samples the state's motion
directly, without springs or one-off gestures. Optional `pose` values override the
result. `yaw` and `pitch` are in radians, `tilt` in degrees.

Fit `viewBox` (`[x, y, width, height]`) to your surface. Positions include movement
and space for the shadow. Each point of `body` or either of the `eyes` controls a
quadratic curve between the midpoints on its two sides. A hidden eye is empty.
For example, on a canvas with a 2D context called `ctx`, draw a flat, single-colour
botijo like this.

```js
function fill(points, color) {
  if (!points.length) return
  const mid = ([x, y], [u, v]) => [(x + u) / 2, (y + v) / 2]
  ctx.beginPath()
  ctx.moveTo(...mid(points.at(-1), points[0]))
  points.forEach((p, i) => {
    const next = points[(i + 1) % points.length]
    ctx.quadraticCurveTo(...p, ...mid(p, next))
  })
  ctx.closePath()
  ctx.fillStyle = color
  ctx.fill()
}

fill(frame.body, frame.colors.base)
for (const eye of frame.eyes) fill(eye, frame.colors.ink)
```

`colors.paint` holds the two body colours after tinting. The palette includes light
and shade for your own renderer. Eye `glints` and the optional `shadow` are ellipses.

When a badge is present, `badge.outline` traces the sign itself. Draw it like
the body, with `badge.colors` and the same `finish`. For a `?`, `!` or `i`,
`badge.strokes` also contains a single point for the detached dot. Draw a
circle there with diameter `badge.strokeWidth`. Both parts share one material
and fit inside `badge.radius` around `badge.center`.

On `flat` and `line`, leave `badge.gap` around both parts. On `line`, stroke
both outlines with `badge.borderWidth`. All coordinates include the body's movement.
Surface effects such as fur and reflections are up to your renderer. The demo's
**Save JSON** button exports the still pose.

### In Rust

The same botijos live outside the browser too. In
[`rust/`](https://github.com/zamarrowski/botijo/tree/main/rust) there are crates for
terminals, for apps made with gpui, egui or iced, and for anything else that can show
pixels or SVG.

```rust
use botijo::{Options, Portrait, State};

let mut ada = Portrait::new(Options::new("ada").state(State::Thinking));

// On each frame:
ada.advance(1.0 / 60.0);
ada.paint(192); // Its picture, 192 pixels wide and high, if it has changed
```

You can also meet them in your shell:

```bash
cargo install botijo-cli
botijo ada
```

## States

<table>
  <tr>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/idle.svg" width="110" alt="A mint circle looking around"><br><code>idle</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/listening.svg" width="110" alt="A peach clover pulsing, eyes wide open"><br><code>listening</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/thinking.svg" width="110" alt="A tangerine hexagon gone soft, looking up"><br><code>thinking</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/reading.svg" width="110" alt="A green pill whose eyes go along the lines"><br><code>reading</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/searching.svg" width="110" alt="A yellow diamond peering here and there"><br><code>searching</code></td>
  </tr>
  <tr>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/working.svg" width="110" alt="A cobalt square rolling over, eyes down"><br><code>working</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/writing.svg" width="110" alt="A pink cat typing away, eyes down"><br><code>writing</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/speaking.svg" width="110" alt="A lilac pebble bouncing with every syllable"><br><code>speaking</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/waiting.svg" width="110" alt="A sky blue drop hopping"><br><code>waiting</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/confused.svg" width="110" alt="A lime bunny tilting its head, one eye half closed"><br><code>confused</code></td>
  </tr>
  <tr>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/success.svg" width="110" alt="A pink flower beaming as light sweeps across it"><br><code>success</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/error.svg" width="110" alt="A purple cat slumped, with crossed eyes"><br><code>error</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/warning.svg" width="110" alt="A purple hexagon with a worried frown"><br><code>warning</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/sleeping.svg" width="110" alt="A teal cloud asleep"><br><code>sleeping</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/offline.svg" width="110" alt="A grey egg with its eyes closed"><br><code>offline</code></td>
  </tr>
  <tr>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/happy.svg" width="110" alt="A yellow star swaying"><br><code>happy</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/excited.svg" width="110" alt="A red ball jumping, with stars for eyes"><br><code>excited</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/laughing.svg" width="110" alt="A yellow pebble shaking with laughter, eyes squeezed shut"><br><code>laughing</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/love.svg" width="110" alt="A pink heart with heart eyes that beat"><br><code>love</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/shy.svg" width="110" alt="A blushing egg that looks away and peeks"><br><code>shy</code></td>
  </tr>
  <tr>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/sad.svg" width="110" alt="A lilac ghost drooping"><br><code>sad</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/scared.svg" width="110" alt="A pale blue ghost trembling"><br><code>scared</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/surprised.svg" width="110" alt="A white bunny jumping"><br><code>surprised</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/angry.svg" width="110" alt="A red triangle fuming"><br><code>angry</code></td>
    <td align="center"><img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/states/dizzy.svg" width="110" alt="A lime bear with spirals for eyes"><br><code>dizzy</code></td>
  </tr>
</table>

Change the `state` and the botijo finds its own way there, even halfway through a jump.

### Badges

Pin a sign or a dot to any corner. It follows the outline as the botijo moves and
changes shape. The sign itself shares the body's `finish` and keeps its own colour.
Try `crochet` for a stitched mark or `glass` for a translucent one. Use `badgeColor`
to change the dye. Give the botijo a `label` if the message needs one.

```tsx
<Botijo name="ada" badge="dot" badgeCorner="bottom-left" label="New message" />
<Botijo state="success" badge="success" label="Upload complete" />
<Botijo state="error" badge="error" label="Upload failed" />
<Botijo state="waiting" badge="question" finish="crochet" badgeColor="#493cb8" label="Waiting for your answer" />
```

Choose `dot`, `question`, `exclamation`, `warning`, `error`, `success` or `info`.
A state only changes the botijo itself, so `state="warning"` is just the worried look
and `badge="warning"` adds the sign. Pick `top-right`, `top-left`, `bottom-right` or
`bottom-left` with `badgeCorner`.

### Give your agent a face

Map the status you already have to a state. With the AI SDK, for instance:

```tsx
const MOODS = {
  submitted: 'thinking',
  streaming: 'speaking',
  ready: 'idle',
  error: 'error',
} as const

const { status } = useChat()

<Botijo name="nova" state={MOODS[status]} />
```

When it picks up a tool, show which one: `reading` a file, `searching` the web, `writing`
code.

### States of your own

`defineState` starts from a built-in state and changes what you say. Do it once, outside
of your components:

```tsx
import { defineState } from 'botijo'

const focused = defineState({
  from: 'working',
  tint: ['#7c5cff', 0.4],
  pose: { open: 0.4, tilt: -4 },
  motion: (pose, { time }) => {
    pose.float = Math.sin(time * 2) * 2
  },
})

<Botijo name="ada" state={focused} />
```

`pose` is where the botijo is heading and `motion` moves that target on every frame. The
springs do the rest. Both are typed, and every channel is explained in your editor.

A state can also have `eyes` of its own (a `heart`, a `star`, a `cross`, a `swirl`, a
`chevron` or another pair), a gesture to `enter` with and another to repeat `every` few
seconds.

## Gestures

One-off moves on top of whatever the botijo is doing:

```ts
botijo.play('hop')
```

| Gesture | What it says            |
| ------- | ----------------------- |
| `hop`   | Hi                      |
| `nod`   | Yes                     |
| `shake` | No                      |
| `wink`  | Just between you and me |
| `gasp`  | I can't believe my eyes |
| `sigh`  | Oh well                 |
| `spin`  | Ta-da!                  |
| `flip`  | We did it!              |

There is one more: `pop` brings a botijo out of nothing. Play it right after you mount one
and it waits until the botijo is on screen.

### Gestures of your own

`defineGesture` takes the values that each channel goes through. The springs draw the curve
between them:

```ts
import { defineGesture } from 'botijo'

const moonwalk = defineGesture({
  seconds: 1.2,
  track: { x: [0, -12, 12, 0], tilt: [0, 8, -8, 0] },
})

botijo.play(moonwalk)
```

The values are spread evenly, so repeat one to hold it. `kick` gives a push at the start
(`{ y: -112 }` is a hop), and `spins` and `flips` are whole turns. To change a built-in
gesture, start `from` it: `defineGesture({ from: 'nod', seconds: 2 })` is a slow yes.

A state takes them too, to `enter` with or to repeat `every` few seconds.

## Where to look

`follow` keeps the eyes of a botijo on the pointer. `lookAt` puts them wherever you say:

```tsx
<Botijo follow />
<Botijo lookAt={{ x: 812, y: 340 }} />
<Botijo lookAt={() => input.current} />
```

A point of the window is measured like the `clientX` and `clientY` of an event. An element
is watched wherever it goes. A function is read on every frame without rendering again:
that is how you hand it a ref.

From code, call it on the botijo. This one looks at the field you are typing in:

```tsx
<form onFocus={(event) => botijo.current?.lookAt(event.target)}>
  <Botijo ref={botijo} />
  <input type="email" />
  <input type="password" />
</form>
```

`botijo.lookAt(null)` lets go. What you call wins over the option, and both win over `follow`.
Any state obeys, even `sleeping`, and a target that is nowhere counts as none.

A botijo that does not move looks where its target was when it was drawn. If that moves, call
`lookAt` again. `renderBotijo` takes a point too, in pixels from the top left corner of the
drawing:

```ts
renderBotijo({ name: 'ada', size: 100, lookAt: { x: 100, y: 0 } }) // up, to the right
```

## Looks

A `name` is enough. Say more only when you want to: whatever you leave out still comes
from the name.

```tsx
<Botijo name="ada" />
<Botijo name="ada" shape="cat" />
<Botijo shape="cloud" color={['sky', 'lilac']} eyes="dot" finish="pearl" />
```

`traitsOf(name)` tells you what a name turns into, and `CATALOG` lists every value that
each option takes.

### Shapes

<img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/shapes.svg" alt="The 18 shapes: circle, squircle, pebble, pill, egg, drop, triangle, diamond, hexagon, star, flower, clover, heart, cloud, ghost, cat, bear and bunny" width="696">

To use your own logo, give `defineShape` the points along its edge, or distances
from the centre. Define it once and use the result as any other `shape`.

```ts
import { defineShape } from 'botijo'

const kite = defineShape({ contour: [[0, -4], [3, 0], [0, 6], [-3, 0]] })
const flower = defineShape({ radii: [4, 3, 4, 3, 4, 3, 4, 3] })
```

- `contour` takes at least three `[x, y]` points in either order around the outline.
  Down is positive y. The last point joins the first. To measure from a particular
  point inside the shape, pass `center: [x, y]` too.
- `radii` takes positive numbers at equal angles, clockwise from the right.
  Botijo interpolates between them, including from the last back to the first.

Both give a single, smooth body, fitted to the canvas. It keeps the outermost edge in
72 directions. A solid silhouette works best, as holes and overhangs get filled in.
Unusable measurements give a circle. [Try your own shape](https://zamarrowski.github.io/botijo/#sculpt).

You can also build a body from a handful of balls, `[x, y, radius]`, that
melt into each other. Put them anywhere, at any scale: the result is fitted to the canvas,
a ball that touches nothing stretches until it does, and the eyes look for the roomiest
spot.

```tsx
import { defineShape } from 'botijo'

const mouse = defineShape({
  softness: 4,
  parts: [
    [0, 8, 28],
    [-26, -20, 17],
    [26, -20, 17],
  ],
})

<Botijo shape={mouse} />
```

### Eyes

<img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/eyes.svg" alt="The 6 pairs of eyes: pill, oval, dot, tall, block and big" width="696">

### Colours

<img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/colors.svg" alt="The 16 colours: tangerine, honey, lime, leaf, mint, teal, sky, cobalt, grape, lilac, bubblegum, rose, cherry, peach, milk and ink" width="830">

A name, any hex, or two of them for a body that goes from one to the other. Lights,
shadows, reflections and eyes are worked out from it.

```tsx
<Botijo color="mint" />
<Botijo color="#ff5a1f" />
<Botijo color={['honey', '#ff5c86']} />
```

### Finishes

<img src="https://raw.githubusercontent.com/zamarrowski/botijo/main/art/finishes.svg" alt="Nine finishes including gloss, matte, pearl, glass, flat, line, plush, crochet and fuzz" width="1044">

`gloss` keeps your colour under a bright reflection. `pearl` has a milky centre
and an iridescent rim. The eyes of a `glass` botijo take the surrounding text
colour. `flat` is the lightest finish to draw for long lists.

Three fabrics turn with the face and stretch with the body. `crochet` works it in
rounds of plump stitches that follow its curves and come around as it turns.
`fuzz` covers it in a tangle of fine, curly fluff. The thick fur of `plush` swings
behind it when it jumps.

```tsx
<Botijo shape="bunny" color="lilac" eyes="dot" finish="crochet" size={128} />
<Botijo shape="squircle" color="peach" eyes="pill" finish="fuzz" size={128} />
<Botijo shape="pebble" color="rose" eyes="oval" finish="plush" size={128} />
```

Compared with `gloss`, `crochet` adds about 4 kB to a still SVG, `plush` about 6 kB
and `fuzz` about 7 kB. All three can take two to four times as long to draw. Set a
numeric `size` below 48 for fewer stitches or fibres on a small botijo.

## Voice

`speaking` babbles by itself. Give it a `level`, from 0 to 1, and it follows a real
voice. `createMeter` gets it from a microphone, an `<audio>` or any audio node:

```tsx
import { useState } from 'react'
import type { Meter } from 'botijo/audio'
import { createMeter } from 'botijo/audio'
import { Botijo } from 'botijo/react'

export const Listener = () => {
  const [meter, setMeter] = useState<Meter>()

  const listen = async () => {
    const audio = await navigator.mediaDevices.getUserMedia({ audio: true })

    setMeter(createMeter(audio))
  }

  return (
    <button type="button" onClick={listen}>
      <Botijo state="listening" level={meter?.level} />
      Talk to me
    </button>
  )
}
```

`level` can be a function, as here. It is read on every frame without rendering again.
Call `meter.stop()` when you are done.

## A botijo in a URL

For an `<img>`, a README or a page in any language. Add one route to your server, and every
address is a botijo:

```ts
// Next.js: app/botijo/[name]/route.ts
export { serveBotijo as GET } from 'botijo/server'
```

```html
<img src="/botijo/ada?state=happy&color=sky" alt="ada" width="96" height="96" />
```

The end of the path is the name: any text, with or without `.svg`. Everybody can read it,
so an id is better than an email. The rest are the [options](#options), written like this:

| In the address                                     |                                                                   |
| -------------------------------------------------- | ----------------------------------------------------------------- |
| `color=honey,f80`                                  | Two colours go with a comma. A hex needs no `#`                   |
| `badge=dot&badgeCorner=bottom-left&badgeColor=f80` | A notification with its own position and colour                   |
| `shadow`                                           | What is on needs no value                                         |
| `lookAt=200,0`                                     | A point of the drawing, in pixels from its top left corner        |
| `animate`                                          | It moves by itself, without scripts. Leave it out and it is still |

What it does not know, it ignores, so an image never breaks. States and shapes of your own
do not fit in an address.

A still botijo in `gloss` weighs about 4.5 kB. A moving one can weigh tens of
kilobytes, so keep `animate` for the places where somebody will look. It holds
still for people who prefer reduced motion. Gmail and Outlook do not show SVG.
For an email, [make a PNG](#on-the-server).

### On your server

`serveBotijo` takes a standard `Request` and gives back a `Response`, with its cache,
`ETag` and CORS. Most servers need one line:

```ts
import { serveBotijo } from 'botijo/server'

app.get('/botijo/:name', (c) => serveBotijo(c.req.raw)) // Hono
export const GET = ({ request }) => serveBotijo(request) // SvelteKit
Bun.serve({ routes: { '/botijo/:name': serveBotijo } }) // Bun
Deno.serve(serveBotijo) // Deno
```

[The demo](https://zamarrowski.github.io/botijo/#url) has the lines for Node too, and
writes the address for you. From code, `botijoUrl` does:

```ts
import { botijoUrl } from 'botijo/server'

botijoUrl('/botijo', { name: 'José', color: ['honey', '#f80'], animate: true })
// '/botijo/Jos%C3%A9?color=honey,f80&animate'
```

Without a server, `recordBotijo` gives you the same moving SVG as a string:

```ts
import { recordBotijo } from 'botijo'

recordBotijo({ name: 'ada', state: 'love' }) // '<svg …'
```

### Share a preview

Use **Copy link** in [the demo](https://zamarrowski.github.io/botijo/#url) for
[a shareable preview](https://zamarrowski.github.io/botijo/view.html#/ada?state=love&animate).
GitHub Pages serves the HTML and the browser draws the botijo. Choose **Download SVG**
to save a file you can host anywhere and use in an `<img>`.

### On Cloudflare

For an image URL that generates an SVG on demand, you can deploy
[`worker/`](https://github.com/zamarrowski/botijo/tree/main/worker) on your own
Cloudflare account.

```bash
git clone https://github.com/zamarrowski/botijo
cd botijo
npm ci
npx wrangler deploy --config worker/wrangler.jsonc
```

Animated images take more CPU time to generate than still ones. Check your
Worker's limits and cache frequently used images.

## Options

The same ones for every component, `mountBotijo`, `renderBotijo` and the URL. All of them
are optional.

| Option        | Type                      | Default        |                                                                      |
| ------------- | ------------------------- | -------------- | -------------------------------------------------------------------- |
| `name`        | `string`                  | `''`           | Any text. The same name always gives the same botijo                 |
| `state`       | `State \| StateSpec`      | `'idle'`       | What it is doing, or one made with `defineState`                     |
| `shape`       | `Shape \| Mold`           | from the name  | Its body, or one made with `defineShape`                             |
| `color`       | `Color \| #hex \| [a, b]` | from the name  | One colour, or two                                                   |
| `badge`       | `Badge`                   | from the state | A dot or sign, or `'none'` to hide it                                |
| `badgeCorner` | `BadgeCorner`             | `'top-right'`  | Where the badge sits                                                 |
| `badgeColor`  | `Color \| #hex`           | from the badge | Colour of the badge                                                  |
| `eyes`        | `Eyes`                    | from the name  | Its eyes                                                             |
| `finish`      | `Finish`                  | `'gloss'`      | What it is made of                                                   |
| `size`        | `number \| string`        | `64`           | Pixels, or any CSS length                                            |
| `animate`     | `boolean \| 'hover'`      | `true`         | Always, never, or only under the pointer                             |
| `follow`      | `boolean`                 | `false`        | Look at the pointer wherever it goes                                 |
| `lookAt`      | `{ x, y } \| Element`     |                | Look at a point of the window or an element, or ask a function       |
| `interactive` | `boolean`                 | `false`        | Perk up on hover and give way when pressed                           |
| `shadow`      | `boolean`                 | `false`        | Leave room for a shadow under it                                     |
| `level`       | `number \| () => number`  |                | Loudness, from 0 to 1, for `speaking` and `listening`                |
| `speed`       | `number`                  | `1`            | Playback speed                                                       |
| `label`       | `string`                  |                | Accessible name. Without it the botijo is hidden from screen readers |

## Good to know

- **Accessibility.** A botijo is decoration unless you give it a `label`. When its state
  matters, say it in text too. With `prefers-reduced-motion` it holds a still pose that
  sums up the state.
- **Performance.** All botijos share one clock, rest while they are off screen, and take
  turns when there are more than 48 in sight. For long lists use `animate="hover"`.
- **Stable names.** The botijo of a name does not change within a major version.
- **CSP.** No `eval`, no injected styles, no requests. It is SVG and nothing else.
- **Browsers.** Chrome and Edge 93, Firefox 92, Safari 15.4, or newer.
- **TypeScript.** Types included, for ESM and CommonJS.

## Contributing

Start with the [contribution guide](https://github.com/zamarrowski/botijo/blob/main/CONTRIBUTING.md)
to run the demo and tests. You can [report a bug or suggest a feature](https://github.com/zamarrowski/botijo/issues/new/choose)
without writing code. Please follow our [code of conduct](https://github.com/zamarrowski/botijo/blob/main/CODE_OF_CONDUCT.md)
and [report security issues privately](https://github.com/zamarrowski/botijo/security/advisories/new).

## License

[MIT](https://github.com/zamarrowski/botijo/blob/main/LICENSE) © Sergio Zamarro.
You can use, modify and distribute botijo in commercial products and client projects.
Keep the copyright and permission notices in all copies or substantial portions of
the software.

The demo includes [third-party software and font notices](https://zamarrowski.github.io/botijo/licenses.md).
