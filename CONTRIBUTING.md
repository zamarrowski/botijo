# Contributing to botijo

A botijo has one shape and two eyes. A new expression should come from the way
they move. The library has zero runtime dependencies and a size budget for each
entry point in [package.json](package.json).

- [Report a bug or suggest a feature](https://github.com/zamarrowski/botijo/issues/new/choose).
  Include a small example or a sketch if you can.
- [Report security problems privately](SECURITY.md).
- Read the [code of conduct](CODE_OF_CONDUCT.md) before taking part.

## Run the playground

Use Git and Node.js 24, the version in [.nvmrc](.nvmrc). For a pull request,
fork the project first and clone your fork.

```sh
git clone https://github.com/zamarrowski/botijo.git
cd botijo
npm ci
npm run dev
```

Open the local URL printed by Vite. The playground uses the source files and
updates as you edit. The initial install also builds the package so imports
from `botijo` work outside the playground.

To run lint, formatting checks, type checks and coverage before each commit,
run `npm run hooks`. This sets `core.hooksPath` to [.githooks](.githooks) for this
checkout. Skip this step if you already use a hook manager.

## Find your way around

| Directory                                                            | What lives there                                         |
| -------------------------------------------------------------------- | -------------------------------------------------------- |
| `src/core/`                                                          | Names, colours, eyes and shapes                          |
| `src/motion/`                                                        | States, gestures, springs and gaze                       |
| `src/render/`                                                        | SVG, finishes and the attributes of each frame           |
| `src/engine/`                                                        | Browser timing, visibility and interactions              |
| `src/react/`, `src/vue/`, `src/svelte/`, `src/solid/`, `src/preact/` | Framework components                                     |
| `src/audio/`, `src/film/`                                            | Voice levels and animated SVG recordings                 |
| `src/server/`, `worker/`                                             | HTTP responses and the optional Cloudflare Worker        |
| `site/`                                                              | Playground, examples and guides                          |
| `scripts/`                                                           | Build helpers, artwork generation and installation tests |
| `test/`                                                              | Behaviour tests for the library and the site             |
| `rust/`                                                              | The Rust version, for terminals, native apps and servers |

Start at `src/look.ts` to see how options turn into a character. Each frame,
`motion/aim.ts` picks the target pose, `motion/springs.ts` moves towards it
and `render/frame.ts` computes SVG attributes. The browser writes the changes
in `engine/dom.ts`, but only when `engine/drift.ts` says that they would show and
`engine/stage.ts` still has time for them in that frame. The renderer also works
on the server.

## Add a state, gesture or look

- **State.** Add a pose and its motion to `src/motion/states.ts`. Pick the
  moment that best conveys the state for `still`. Check it with
  `animate={false}`. Set the loop length in `src/film/loops.ts`, pick a
  character in `scripts/art/states.ts` and add the example to the README.
- **Gesture.** Define the sequence of channel values in
  `src/motion/gestures.ts`. Check that the character returns smoothly to
  whatever it was doing before the gesture.
- **Shape, colour or eyes.** Start with weight `0` in `src/core/traits.ts`.
  This keeps existing names stable within a major version while allowing
  people to select the new look explicitly.

Run `npm run art` after visual changes. Review the generated files in `art/`
and `site/public/` and include the updated images in your pull request.

## Keep the Rust version up to date

The library in `src/` comes first, and the one in [`rust/botijo`](rust/botijo) has to
draw the same. Most of its modules have the name of the one that they come from.

After a change in how a botijo looks or moves, run `npm run rust:fixtures`. It writes
what the library draws in `rust/botijo/tests/fixtures/`, so the tests of the Rust
version tell you what is left to change there. CI checks both.

The website shows bots that run on Rust. After a change in `rust/botijo` or in
[`rust/page`](rust/page), run `npm run rust:page` and commit the
`site/src/rust/botijo.wasm` that it builds, so nobody else needs Rust to work on the
website. The first time, run `rustup target add wasm32-unknown-unknown`.

You need [Rust](https://rustup.rs) 1.88 or newer, and the latest one for the crates that open
windows. Work from the `rust/` directory:

| Command                                     | Check                                          |
| ------------------------------------------- | ---------------------------------------------- |
| `cargo fmt --all --check`                   | Formatting. Run `cargo fmt --all` to fix it    |
| `cargo clippy --all-targets --all-features` | Lints                                          |
| `cargo test --all-features`                 | Tests, also those that compare it with the web |
| `cargo test --package botijo-egui`          | The same for a crate that opens windows        |

Test the crates that open windows one by one, because those of gpui and iced do not build
together. [`rust/README.md`](rust/README.md) has the list of crates and a demo of each.

## Send a change

Create a branch for one change. Follow the existing TypeScript style, document
public APIs with TSDoc and test observable behaviour. Test names start with
`Should`. Keep coverage at the configured thresholds.

| Command                | Check                                                                |
| ---------------------- | -------------------------------------------------------------------- |
| `npm run lint`         | Oxlint, including typed rules                                        |
| `npm run format:check` | Formatting. Run `npm run format` to fix it                           |
| `npm run typecheck`    | TypeScript                                                           |
| `npm run coverage`     | Tests and coverage. Use `npm run test:watch` while editing           |
| `npm run build`        | Package entry points, declarations, publint and Are the Types Wrong? |
| `npm run size`         | Compressed size limits on the current build                          |
| `npm run smoke`        | Install the current build into clean apps across framework versions  |
| `npm run site`         | Prerendered website under `site/dist/`                               |

Use a short commit subject such as `states: slow down thinking`. In the pull
request, describe what changed and how to try it. For a visible change,
include a screenshot or recording. Update the README and [changelog](CHANGELOG.md)
when the change affects users.

## Maintainer notes

The [Pages workflow](.github/workflows/pages.yml) builds and deploys the demo
on pushes to `main`. GitHub Pages must use GitHub Actions as its source.

For the first npm release, review the output of `npm pack --dry-run` and
publish from an authenticated maintainer account. After the package exists,
configure [npm trusted publishing](https://docs.npmjs.com/trusted-publishers/)
for `zamarrowski/botijo`, workflow `release.yml`, with permission to publish.
Time that setup for the next release so it can be validated before it expires.

For subsequent releases, update the version in both package files and date
the changelog. Wait for CI on the release commit, then tag that commit with
the matching version, for example `v0.2.0`. Pushing the tag to GitHub triggers
the [release workflow](.github/workflows/release.yml), which publishes to npm
and creates the GitHub release.

### Crates

The crates in `rust/` go to [crates.io](https://crates.io). They share a version, which is
not that of the npm package, and their tags begin with `rust-v`.

A workflow can only publish crates that are already there, so the first version goes out
by hand. Make a token in your account on crates.io that can publish new crates, give it to
`cargo login` and run this from `rust/`:

```sh
cargo publish -p botijo -p botijo-ratatui -p botijo-cli -p botijo-egui -p botijo-iced
# Ten minutes later. Only five new crates can go out at once.
cargo publish -p botijo-gpui
```

Then add a [trusted publisher](https://crates.io/docs/trusted-publishing) in the settings of
each of the six: GitHub, `zamarrowski/botijo`, workflow `release-rust.yml`. Nobody needs the
token any more, so revoke it.

For subsequent releases, change the version in `rust/Cargo.toml`, also that of the crates
in `[workspace.dependencies]`, and run `cargo update --workspace` from each folder that
has a `Cargo.lock`: `rust/`, `rust/page/` and some of `rust/examples/`. Wait for CI on the
release commit, then tag it with the matching version, for example `rust-v0.2.0`. The
[workflow](.github/workflows/release-rust.yml) builds the crates, publishes them and
creates the GitHub release. If it fails half way, run it again and it goes on with those
that are left.

A version that is out stays there. It can be yanked, so that nobody new gets it, but not
replaced.

## License

By contributing you agree that your work is released under the [MIT license](LICENSE).
