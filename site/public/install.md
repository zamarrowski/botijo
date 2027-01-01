Install botijo in this app. Check package.json or Cargo.toml and the lockfile for the framework, workspace and package manager. Use my botijo .tgz if supplied. Otherwise install it from npm (npm i botijo or the equivalent) or, in a Rust app, from crates.io.

For React, Vue, Svelte, Solid or Preact, import { Botijo } from the matching entry point, such as "botijo/vue". Use mountBotijo from "botijo" for plain JavaScript or renderBotijo for static SVG. In Rust, add botijo-ratatui, botijo-gpui, botijo-egui or botijo-iced, and follow the example in its README.

Add a small avatar to a user or agent view. Give it a stable name from the app, falling back to "ada". Keep the layout and accessible labels intact.

Run the relevant checks, verify that it renders and tell me where to see it.
