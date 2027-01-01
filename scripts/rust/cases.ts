import type { BotijoOptions, ShapeDefinition } from '../../src/index.ts'
import { CATALOG } from '../../src/index.ts'

/** Options that can be written as JSON, as the Rust tests read them. */
export interface Case extends Omit<
  BotijoOptions,
  'state' | 'shape' | 'lookAt' | 'level'
> {
  readonly state?: (typeof CATALOG.state)[number]
  readonly shape?: (typeof CATALOG.shape)[number] | ShapeDefinition
  readonly lookAt?: { readonly x: number; readonly y: number }
  readonly level?: number
}

const PEOPLE = ['ada', 'kiko', 'grace', 'linus', 'marta', 'Ñandú', 'zoë', '']

const personAt = (index: number): string => PEOPLE[index % PEOPLE.length]!

export const NAMES: readonly string[] = [
  ...PEOPLE,
  'e\u0301cole',
  '\u00e9cole',
  'A\u030angstro\u0308m',
  '\u1112\u1161\u11ab\u1100\u1173\u11af',
  '한글',
  '小明',
  '🤖',
  '👩🏽‍💻',
  'hello@example.com',
  '   ',
  'x'.repeat(300),
  ...Array.from({ length: 200 }, (_, index) => `user-${index}`),
]

export const DEFINITIONS: readonly ShapeDefinition[] = [
  {
    parts: [
      [0, 8, 28],
      [-26, -20, 17],
      [26, -20, 17],
    ],
    softness: 4,
  },
  { parts: [[0, 0, 5]] },
  { parts: [] },
  {
    parts: [
      [0, 0, 10],
      [80, 0, 2],
    ],
  },
  { parts: [[-30, 0, 12, 30, 10, 20]], softness: 0 },
  {
    parts: [
      [0, 0, 20, 0, -60, 4],
      [0, 0, 20, 52, 30, 4],
      [0, 0, 20, -52, 30, 4],
    ],
    softness: 100,
  },
  {
    contour: [
      [0, -4],
      [3, 0],
      [0, 6],
      [-3, 0],
    ],
  },
  {
    contour: [
      [0, 0],
      [10, 0],
      [10, 10],
      [0, 10],
    ],
    center: [3, 4],
  },
  // A thin L, whose centre of area falls outside of it.
  {
    contour: [
      [0, 0],
      [2, 0],
      [2, 18],
      [20, 18],
      [20, 20],
      [0, 20],
    ],
  },
  // A star, drawn the other way around.
  {
    contour: Array.from({ length: 10 }, (_, index) => {
      const angle = (index / 10) * -Math.PI * 2
      const radius = index % 2 ? 40 : 100

      return [
        300 + Math.cos(angle) * radius,
        -50 + Math.sin(angle) * radius,
      ] as const
    }),
  },
  // Its arms overhang, so no point sees all of it.
  {
    contour: [
      [0, 0],
      [30, 0],
      [30, 30],
      [10, 30],
      [10, 20],
      [20, 20],
      [20, 10],
      [10, 10],
      [10, 30],
      [0, 30],
    ],
  },
  {
    contour: [
      [1, 1],
      [2, 2],
    ],
  },
  {
    contour: [
      [1, 1],
      [2, 2],
      [3, 3],
    ],
  },
  { radii: [4, 3, 4, 3, 4, 3, 4, 3] },
  { radii: Array.from({ length: 100 }, (_, index) => 10 + (index % 7)) },
  { radii: [1, 0, 1] },
  { radii: [] },
]

const looks: readonly Case[] = [
  ...CATALOG.shape.map((shape, index) => ({ name: personAt(index), shape })),
  ...CATALOG.color.map((color) => ({ name: 'ada', color, size: 32 })),
  ...CATALOG.eyes.flatMap((eyes) => [
    { name: 'grace', eyes },
    { name: 'grace', eyes, size: 40, state: 'happy' as const },
  ]),
  ...CATALOG.finish.flatMap((finish) => [
    { name: 'ada', finish },
    { name: 'kiko', finish, size: 24, state: 'thinking' as const },
    { name: 'linus', finish, shadow: true, badge: 'success' as const },
    {
      name: 'marta',
      finish,
      badge: 'dot' as const,
      badgeCorner: 'bottom-left' as const,
      size: 30,
    },
    {
      name: 'zoë',
      finish,
      color: ['#ffb35c', '#a73cff'] as const,
      state: 'success' as const,
      size: 200,
    },
  ]),
]

const moods: readonly Case[] = CATALOG.state.flatMap((state, index) => [
  { name: personAt(index), state },
  { name: personAt(index + 3), state, shape: 'hexagon' },
])

const signs: readonly Case[] = CATALOG.badge.flatMap((badge, index) => [
  {
    name: personAt(index),
    badge,
    badgeCorner: CATALOG.badgeCorner[index % 4]!,
  },
  { name: 'ada', badge, finish: 'line', badgeColor: '#123456' },
  { name: 'ada', badge, finish: 'plush', shape: 'cat' },
])

const rest: readonly Case[] = [
  {},
  { name: 'ada', lookAt: { x: 200, y: -40 } },
  { name: 'ada', lookAt: { x: 10, y: 60 }, size: 120, state: 'searching' },
  { name: 'kiko', state: 'speaking', level: 0.8 },
  { name: 'kiko', state: 'listening', level: 3 },
  { name: 'kiko', state: 'listening', level: 0 },
  { name: 'ada', label: 'Ada & "co" <3' },
  { name: 'ada', color: '#0f0' as const, shadow: true, state: 'offline' },
  ...DEFINITIONS.slice(0, 1).map((shape) => ({ name: 'ada', shape })),
  ...DEFINITIONS.slice(8, 10).map((shape) => ({ name: 'grace', shape })),
]

export const CASES: readonly Case[] = [...looks, ...moods, ...signs, ...rest]
