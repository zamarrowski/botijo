/**
 * Writes what the web version draws, so that the tests of the Rust one can
 * tell whether both are the same. Run it after changing anything in `src`.
 */
import { mkdirSync, writeFileSync } from 'node:fs'
import { moldOf } from '../../src/core/shapes.ts'
import type { BotijoOptions } from '../../src/index.ts'
import {
  CATALOG,
  defineShape,
  defineState,
  poseOf,
  recordBotijo,
  renderBotijo,
  traitsOf,
} from '../../src/index.ts'
import { optionsIn } from '../../src/server/params.ts'
import { botijoUrl } from '../../src/server/url.ts'
import type { Case } from './cases.ts'
import { CASES, DEFINITIONS, NAMES } from './cases.ts'
import { livesOf } from './lives.ts'
import { picturesOf } from './pictures.ts'

const FOLDER = new URL('../../rust/botijo/tests/fixtures/', import.meta.url)

const short = (_: string, value: unknown): unknown => {
  return typeof value === 'number' ? +value.toFixed(5) : value
}

/** One entry per line, so that a change shows what it changes. */
const write = (name: string, entries: readonly unknown[]): void => {
  const lines = entries.map((entry) => JSON.stringify(entry, short))

  writeFileSync(new URL(`${name}.json`, FOLDER), `[\n${lines.join(',\n')}\n]\n`)
}

const optionsOf = ({ shape, ...options }: Case): BotijoOptions => {
  const isOwn = typeof shape === 'object'

  return { ...options, shape: isOwn ? defineShape(shape) : shape }
}

const focused = defineState({
  from: 'working',
  tint: ['#7c5cff', 0.4],
  pose: { open: 0.4, tilt: -4, grow: 1.3 },
  eyes: 'big',
  badge: 'info',
  motion: (pose, { time, phase }) => {
    pose.yaw = Math.sin(time * 2 + phase) * 0.4
  },
})

const FILMS: readonly Case[] = [
  { name: 'ada' },
  { name: 'kiko', state: 'thinking', speed: 2 },
  { name: 'grace', state: 'working', shape: 'hexagon', finish: 'matte' },
  { name: 'ada', state: 'success', badge: 'success', shadow: true },
  { name: 'linus', state: 'dizzy', finish: 'flat', size: 32 },
  { name: 'marta', state: 'love', finish: 'line' },
  { name: 'zoë', state: 'sleeping', finish: 'plush' },
  { name: 'zoë', state: 'speaking', finish: 'crochet', level: 0.4 },
  { name: 'kiko', state: 'excited', finish: 'fuzz' },
  { name: 'kiko', state: 'offline', finish: 'glass' },
  { name: 'ada', speed: 0 },
]

const QUERIES: readonly string[] = [
  '/ada',
  '/',
  '/botijo/ada.svg?state=thinking&finish=plush&size=128',
  '/Ada%20Lovelace?color=mint,%23ff7f32&shadow',
  '/%F0%9F%A4%96?color=3b6cff&eyes=big&badge=warning&badgeCorner=top-left',
  '/x.svg.svg?state=nope&size=-3&speed=abc&animate=false',
  '/a%E0%A4%A?color=fa0,,teal&badgeColor=123&level=7&lookAt=12,-3.5&label=Hi',
  '/ada?animate=yes&speed=1e9&size=99999&shadow=off&lookAt=4&label=%3Cb%3E',
]

mkdirSync(new URL('pictures/', FOLDER), { recursive: true })

write(
  'traits',
  NAMES.map((name) => ({ name, traits: traitsOf(name) })),
)
write('molds', [
  ...CATALOG.shape.map((shape) => ({ shape, mold: moldOf(shape) })),
  ...DEFINITIONS.map((shape) => ({ shape, mold: defineShape(shape) })),
])
write('shapes', [
  ...CASES.map((options) => ({ options, shapes: poseOf(optionsOf(options)) })),
  ...CATALOG.state.flatMap((state, index) => {
    return [0, 0.37, 2.9, 11.3].map((time) => {
      const options = { name: NAMES[index], state }

      return { options, time, shapes: poseOf({ ...options, time }) }
    })
  }),
])
write('focused', [
  {
    shapes: poseOf({ name: 'ada', state: focused, time: 1.2 }),
    svg: renderBotijo({ name: 'ada', state: focused }),
  },
])
write(
  'svgs',
  CASES.map((options) => ({ options, svg: renderBotijo(optionsOf(options)) })),
)
write('lives', livesOf())
write(
  'films',
  FILMS.map((options) => ({ options, svg: recordBotijo(optionsOf(options)) })),
)
write(
  'urls',
  QUERIES.map((query) => {
    const options = optionsIn(new URL(query, 'https://bots.example'))

    return {
      query,
      options,
      url: botijoUrl('https://bots.example/bot/', options),
    }
  }),
)

for (const [name, picture] of picturesOf()) {
  writeFileSync(new URL(`pictures/${name}.png`, FOLDER), picture)
}
