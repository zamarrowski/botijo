# Changelog

Everything that changes for the people who use botijo is written here. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the versions follow
[Semantic Versioning](https://semver.org). While they start with `0.`, a breaking change
moves the middle number.

## 0.4.1 (2027-01-01)

### Added

- A version in Rust, in [`rust/`](rust), with the same names, states and looks. It
  brings botijos to terminals, to native apps made with gpui, egui or iced, and to
  anything else that can show pixels or SVG. Its crates have versions of their own.

### Fixed

- A bot made of `crochet` that had rolled, such as a hexagon that is `working`, no
  longer comes unstitched while it spins.
- Numbers that make no sense no longer freeze the page or break a bot for good: an
  enormous `speed` or `melt`, a tint without end, a breath that takes no time, or a
  `still` that is not a number.
- A bot that lives many times as fast as usual no longer swells without end while
  somebody presses it.
- A bot that only moves under the pointer finishes changing its eyes when you give it
  new ones while it rests.
- A sound sample that is not a number no longer leaves `createMeter` deaf.

## 0.4.0 (2026-12-31)

### Changed

- The `warning` state no longer brings a badge, like every other state. Add
  `badge="warning"` to keep the sign.

## 0.3.0 (2026-12-30)

### Added

- Two finishes for the components, playground and SVG exports. `crochet`
  works the body in rounds of plump stitches that come around as it turns, and
  `fuzz` covers it in a tangle of fine, curly fluff. Both work with one colour
  or two.
- Badges. Use `badge`, `badgeCorner` and `badgeColor` to pin a dot or sign to
  any state, including in SVG files and URLs. Each sign has its own silhouette
  and colour, with the same finish as the body.
- A `warning` state that looks both ways with a worried frown and brings its own
  badge.
- `defineShape` accepts a logo's contour or a list of radii as well as balls.
  The sculptor lets you paste either list and copy the code for your shape.
- `poseOf` returns the geometry and colours of a pose for drawing outside
  the browser. Save the same data as JSON from the playground or sculptor.

### Changed

- The components weigh about 6 kB more, minified and Brotli-compressed.
- `plush` takes less of the page's time to move. Its hair goes along with the body
  and is only drawn again when it bends.

### Removed

- Eleven gestures that looked like another one or were hard to understand. Play
  the closest one that is left: `spin` instead of `cheer`, `flip` instead of
  `roll`, `gasp` instead of `doubletake`, `shake` instead of `wiggle`, and `sigh`
  instead of `bow`, `stretch`, `sneeze` or `melt`. Nothing replaces `poke`, `shine`
  and `shrug`, but you can build your own with `defineGesture`. In plain
  JavaScript, playing one of the old names does nothing. The states move as before.

### Fixed

- A `working` botijo in a fabric finish now rolls through a full turn before
  its animated SVG repeats.
- Animated SVGs leave room for the still pose shown with reduced motion.

## 0.2.0 (2026-12-29)

### Added

- A `plush` finish that covers the body in thick, soft fur that swings as it
  moves, available in the playground, components and SVG exports.

### Changed

- A page full of botijos moves smoothly on a phone. Each one is drawn again only
  when the difference shows, and between all of them they never take more than a
  few milliseconds of a frame.
- Safari draws the lights and the fur of a botijo once and then moves them along
  with it.
- What the server renders stays on the page until it has to move, so hydration
  takes less.
- The components weigh about 3.5 kB more, minified and compressed. Half of that is
  the fur.

## 0.1.0 (2026-12-28)

### Added

- `<Botijo>` components for React, Vue, Svelte, Solid and Preact, plus
  `mountBotijo` for plain JavaScript.
- 24 states, 20 gestures, 18 shapes, 16 colours, 6 pairs of eyes and 6 finishes.
  Use `defineState`, `defineGesture` and `defineShape` to create your own.
- Still SVGs with `renderBotijo` and `botijoDataUri`, and animated SVGs with
  `recordBotijo`. The components and recorded animations respect reduced motion.
- `botijo/server` for SVG responses and URLs, and `botijo/audio` for making a
  botijo follow a voice.
- A playground with live component examples, SVG downloads, shareable previews
  and a guide for coding agents.
