/**
 * Builds the bots of the website that run on Rust. It needs Rust with the target
 * `wasm32-unknown-unknown`, so what it makes is kept in the repository.
 */
import { spawnSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { fileURLToPath } from 'node:url'

const ROOT = new URL('../../', import.meta.url)
const SOURCE = new URL('rust/page/', ROOT)
const TARGET = 'wasm32-unknown-unknown'

const flags = [
  '-Ctarget-feature=+simd128',
  // Its errors say where they come from, but nobody has to know which computer
  // that was. The last one that fits is the one that counts.
  `--remap-path-prefix=${homedir()}=~`,
  `--remap-path-prefix=${fileURLToPath(ROOT)}=`,
]

const { status } = spawnSync(
  'cargo',
  ['build', '--release', '--locked', '--target', TARGET],
  {
    cwd: SOURCE,
    stdio: 'inherit',
    env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join('\u001F') },
  },
)

if (status) process.exit(status)

const built = new URL(`target/${TARGET}/release/botijo_page.wasm`, SOURCE)

writeFileSync(new URL('site/src/rust/botijo.wasm', ROOT), readFileSync(built))
