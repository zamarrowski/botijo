import { Resvg } from '@resvg/resvg-js'
import { expect, test } from 'vitest'
import { CATALOG } from '../../src/catalog.ts'
import { defineShape } from '../../src/core/define-shape.ts'
import { lookOf } from '../../src/look.ts'
import type { Pose } from '../../src/motion/pose.ts'
import { REST } from '../../src/motion/pose.ts'
import type { BotijoOptions } from '../../src/options.ts'
import { renderBotijo } from '../../src/render-string.ts'
import { yarnFrame } from '../../src/render/crochet.ts'
import { sceneMarkup } from '../../src/render/scene.ts'
import { stillPose } from '../../src/still.ts'
import type { Spot } from '../helpers.ts'
import { frameOf, spotsOf } from '../helpers.ts'

const SIZE = 150
const BALL = { shape: 'circle', finish: 'crochet' } as const

const paint = (drawing: string, background?: string) => {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" width="${SIZE}" height="${SIZE}">${drawing}</svg>`

  return new Resvg(svg, { background }).render().pixels
}

/** How different two drawings look, from 0 to 255. */
const apart = (before: string, after: string): number => {
  const [from, to] = [before, after].map((drawing) => paint(drawing, '#fff'))

  return from!.reduce((sum, value, at) => {
    return sum + Math.abs(value - to![at]!) / from!.length
  }, 0)
}

const drawingOf = (options: BotijoOptions, pose?: Partial<Pose>): string => {
  return sceneMarkup(lookOf(options, 'id').rig, frameOf(options, pose))
}

/** How much of a body has no yarn, and how wide the largest hole in it is. */
const holesIn = (options: BotijoOptions, pose: Partial<Pose>) => {
  const { skin, pelt, strand, bot } = frameOf(options, pose)
  const place = `transform="${bot!.transform}"`
  const body = paint(`<path ${place} d="${skin!.d}"/>`)
  const yarn = paint(
    `<g ${place}><g transform="${pelt!.transform}"><path transform="scale(.1)" d="${strand!.d}"/></g></g>`,
  )
  let inside = 0
  let bare = 0
  let widest = 0

  for (let y = 0; y < SIZE; y++) {
    let hole = 0

    for (let x = 0; x < SIZE; x++) {
      const alpha = (y * SIZE + x) * 4 + 3
      const isBare = body[alpha]! > 250 && yarn[alpha]! < 128

      if (body[alpha]! > 250) inside++
      if (isBare) bare++
      hole = isBare ? hole + 1 : 0
      widest = Math.max(widest, hole)
    }
  }

  return { share: bare / inside, widest: (widest * 100) / SIZE }
}

const LONG_ARM = defineShape({
  parts: [
    [0, 0, 25],
    [280, 280, 3],
  ],
  softness: 1,
})

test.each([
  ...CATALOG.shape.map((shape) => ({ name: shape, shape, most: 7 })),
  // A stitch is almost 11 wide.
  { name: 'one with a long arm', shape: LONG_ARM, most: 10 },
])('Should cover $name with stitches however it moves', ({ shape, most }) => {
  for (const pose of [
    { yaw: 0.6, pitch: 0.4 },
    { yaw: -0.6, pitch: -0.5 },
    { pitch: -0.8 },
    { sag: 1, melt: 0.5 },
  ]) {
    const { share, widest } = holesIn({ finish: 'crochet', shape }, pose)

    // Some of the ground shows between two stitches, as in a real one.
    expect(share).toBeGreaterThan(0.01)
    expect(share).toBeLessThan(0.25)
    expect(widest).toBeLessThan(most)
  }
})

test.each(['hexagon', 'squircle', 'star', 'heart'] as const)(
  'Should not come unstitched if a %s turns around after it has rolled',
  (shape) => {
    for (const roll of [1, 2, 4]) {
      for (const yaw of [2.4, Math.PI, 4, 5.5]) {
        const { share } = holesIn({ finish: 'crochet', shape }, { roll, yaw })

        expect(share, `${roll}, ${yaw}`).toBeLessThan(0.2)
      }
    }
  },
)

test('Should end with its stitches however much it melts', () => {
  for (const melt of [-1e8, 1e4, 1e8]) {
    const { strand } = frameOf({ finish: 'crochet', size: 40 }, { melt })

    expect(String(strand!.d).length).toBeLessThan(2e6)
  }
})

/** Where each strand of a ball begins, in the coordinates of its body. */
const strandsIn = (pose: Partial<Pose>): Spot[] => {
  const path = String(frameOf(BALL, pose).strand!.d)

  return [...path.matchAll(/M[^q]+/g)].map(([start]) => {
    const [x, y] = spotsOf(start)[0]!

    return [x / 10, y / 10]
  })
}

/** How far the front and the sides of a ball go when it turns a bit. */
const waysOf = (pose: Partial<Pose>) => {
  const after = strandsIn(pose)
  const ways = strandsIn({ yaw: 0, pitch: 0 }).map(([x, y]) => {
    // The same strand, as it has not had time to get to the next one.
    let [right, down] = [Infinity, Infinity]

    for (const [toX, toY] of after) {
      if (Math.hypot(toX - x, toY - y) > Math.hypot(right, down)) continue

      right = toX - x
      down = toY - y
    }

    return { x, y, right, down }
  })
  const meanOf = (key: 'right' | 'down', some: typeof ways): number => {
    return some.reduce((sum, way) => sum + way[key], 0) / some.length
  }
  const front = ways.filter(({ x, y }) => Math.hypot(x, y) < 14)
  const side = ways.filter(({ x, y }) => Math.abs(x) > 38 && Math.abs(y) < 14)

  return {
    right: [meanOf('right', front), meanOf('right', side)] as const,
    down: [meanOf('down', front), meanOf('down', side)] as const,
  }
}

test('Should take the stitches around a ball instead of sliding them', () => {
  const [front, side] = waysOf({ yaw: 0.05, pitch: 0 }).right

  expect(front).toBeGreaterThan(1)
  expect(side).toBeGreaterThan(0)
  expect(side).toBeLessThan(front * 0.6)
})

test('Should bring the stitches from above to the front as a ball tips over', () => {
  const [front, side] = waysOf({ yaw: 0, pitch: -0.05 }).down

  expect(front).toBeGreaterThan(1)
  expect(Math.abs(side)).toBeLessThan(front * 0.6)
})

test('Should look the same after a whole turn, but not on its way', () => {
  const start = drawingOf(BALL, { yaw: 0 })

  expect(apart(start, drawingOf(BALL, { yaw: Math.PI * 2 }))).toBeLessThan(0.2)
  expect(apart(start, drawingOf(BALL, { yaw: 0.1 }))).toBeGreaterThan(2)
})

test('Should only work the stitches out again when the body turns', () => {
  const look = lookOf({ name: 'ada', finish: 'crochet' }, 'id')
  const pose = stillPose(look)
  const knit = yarnFrame(look.rig, pose)

  expect(yarnFrame(look.rig, { ...pose, x: 9, squash: 0.2 })).toBe(knit)
  expect(yarnFrame(look.rig, { ...pose, yaw: pose.yaw + 0.1 })).not.toBe(knit)
})

test('Should leave the stitches where they are if nobody can tell', () => {
  const { rig } = lookOf({ name: 'ada', finish: 'crochet' }, 'id')
  const turned = { ...REST, yaw: 0.008 }
  const knit = yarnFrame({ ...rig, slack: 1 }, REST)

  expect(yarnFrame({ ...rig, slack: 1 }, turned)).toBe(knit)
  expect(yarnFrame(rig, turned)).not.toBe(knit)
})

const pathsIn = (path: unknown): number => String(path).split('M').length - 1

test('Should give small bots larger stitches with no fibres in them', () => {
  const [small, large] = [24, 96].map((size) => frameOf({ ...BALL, size }))

  expect(pathsIn(small!.strand!.d)).toBeLessThan(pathsIn(large!.strand!.d))
  expect(small!.fibre).toBeUndefined()
  expect(large!.fibre).toBeDefined()
})

test.each([
  ['circle', 200, 'idle'],
  ['bunny', 200, 'idle'],
  ['triangle', 200, 'searching'],
  ['star', 24, 'idle'],
] as const)(
  'Should knit a still %s of %i px that is %s with the stitches of a moving one',
  (shape, size, state) => {
    const options = { finish: 'crochet', shape, size, state } as const
    const still = renderBotijo(options).replaceAll(/^<svg[^>]*>|<\/svg>$/g, '')
    const { yaw } = stillPose(lookOf(options, 'id'))
    const gap = apart(still, drawingOf(options))

    expect(gap).toBeLessThan(5)
    // Half a stitch away.
    expect(gap).toBeLessThan(
      apart(still, drawingOf(options, { yaw: yaw + 0.18 })) * 0.7,
    )
  },
)
