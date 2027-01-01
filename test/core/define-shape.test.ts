import { expect, test } from 'vitest'
import type {
  CustomShape,
  ShapeDefinition,
} from '../../src/core/define-shape.ts'
import { defineShape } from '../../src/core/define-shape.ts'
import { TAU } from '../../src/core/geometry.ts'
import type { Mold } from '../../src/core/mold.ts'
import { RAYS } from '../../src/core/sculpt.ts'
import { randomShape } from '../helpers.ts'

const MOUSE = [
  [0, 8, 28],
  [-26, -20, 17],
  [26, -20, 17],
] as const

const reachAt = ({ radii }: Mold, x: number, y: number): number => {
  const ray = Math.round((Math.atan2(y, x) / TAU) * RAYS + RAYS) % RAYS

  return radii[ray]!
}

const differenceBetween = (one: Mold, other: Mold): number => {
  return Math.max(
    ...one.radii.map((radius, ray) => Math.abs(radius - other.radii[ray]!)),
  )
}

test('Should grow where the balls are', () => {
  const mouse = defineShape({ parts: MOUSE })

  expect(reachAt(mouse, 1, -1)).toBeGreaterThan(reachAt(mouse, 0, -1) + 5)
  expect(reachAt(mouse, -1, -1)).toBeCloseTo(reachAt(mouse, 1, -1), 1)
})

test('Should not mind where the balls are or how big', () => {
  const near = defineShape({ parts: MOUSE })
  const far = defineShape({
    parts: MOUSE.map(([x, y, radius]) => {
      return [x * 7 + 900, y * 7 - 300, radius * 7]
    }),
  })

  expect(differenceBetween(near, far)).toBeLessThan(0.05)
})

test('Should make a circle out of a single ball, wherever it is', () => {
  const { radii, size, face } = defineShape({ parts: [[70, -40, 3]] })

  for (const radius of radii) expect(radius).toBeCloseTo(size, 1)

  expect(size).toBeCloseTo(40, 1)
  expect(face).toEqual([0, 0])
})

test('Should reach for the balls that touch nothing', () => {
  const lonely = defineShape({
    parts: [
      [0, 0, 20],
      [300, 0, 10],
    ],
  })

  expect(reachAt(lonely, 1, 0)).toBeGreaterThan(reachAt(lonely, 0, 1) * 4)
  expect(Math.min(...lonely.radii)).toBeGreaterThan(3)
})

test('Should bring in both ends of a neck', () => {
  const dumbbell = defineShape({
    parts: [
      [0, 0, 30],
      [-60, -30, 12, 60, -30, 12],
    ],
  })

  expect(reachAt(dumbbell, 2, -1)).toBeGreaterThan(reachAt(dumbbell, 0, 1) + 9)
  expect(reachAt(dumbbell, -2, -1)).toBeCloseTo(reachAt(dumbbell, 2, -1), 1)
})

test('Should melt more the softer it is', () => {
  const [hard, soft] = [1, 12].map((softness) => {
    return defineShape({ parts: MOUSE, softness })
  })

  expect(reachAt(soft!, 0, -1) / soft!.size).toBeGreaterThan(
    reachAt(hard!, 0, -1) / hard!.size,
  )
})

test('Should ignore the parts that are nothing', () => {
  const nothing = [
    [90, 0, 0],
    [0, 90, -8],
    [Number.NaN, 0, 9],
    [0, 0, 9, Infinity, 0, 9],
    [0, 0, 1e300],
    [1e12, 0, 9],
  ] as const

  expect(defineShape({ parts: [...MOUSE, ...nothing] })).toEqual(
    defineShape({ parts: MOUSE }),
  )
})

test('Should be a ball when there is nothing to work with', () => {
  expect(defineShape({ parts: [] })).toEqual(
    defineShape({ parts: [[0, 0, 1]] }),
  )
})

test.each([0, -4, Number.NaN, Infinity])(
  'Should put up with a softness of %d',
  (softness) => {
    const { radii } = defineShape({ parts: MOUSE, softness })

    expect(Math.min(...radii)).toBeGreaterThan(10)
    expect(Math.max(...radii)).toBeLessThan(70)
  },
)

test('Should find room for the eyes in any handful of balls', () => {
  const shapes: CustomShape[] = Array.from({ length: 400 }, (_, index) => {
    return randomShape(index)
  })

  for (const shape of shapes) {
    const mold = defineShape(shape)
    const [x, y] = mold.face

    expect(mold.radii.every(Number.isFinite)).toBe(true)
    expect(Math.min(...mold.radii)).toBeGreaterThan(3)
    expect(Math.hypot(x, y)).toBeLessThan(reachAt(mold, x, y))
    expect(mold.room).toBeGreaterThan(5)
  }
})

const BOX = [
  [0, 0],
  [2, 0],
  [2, 2],
  [0, 2],
] as const

test('Should measure a polygon all the way through its corners', () => {
  const square = defineShape({ contour: BOX })
  const side = reachAt(square, 1, 0)

  expect(reachAt(square, 1, 1)).toBeCloseTo(side * Math.SQRT2)
  expect(reachAt(square, -1, -1)).toBeCloseTo(side * Math.SQRT2)
  expect(reachAt(square, 0, -1)).toBeCloseTo(side)
  expect(square.face).toEqual([0, 0])
  expect(square.room).toBeCloseTo(side)
})

test('Should fit a translated, scaled or reversed logo with or without a closing point', () => {
  const contour = [
    [0, 0],
    [5, 0],
    [0, 4],
  ] as const
  const logo = defineShape({ contour })
  const same = defineShape({
    contour: [
      [0, 0],
      [0, 4],
      [5, 0],
      [2, 0],
      [0, 0],
    ].map(([x, y]) => [x! * 9 + 1100, y! * 9 - 280]),
  })

  expect(differenceBetween(logo, same)).toBeLessThan(1e-8)
  expect(reachAt(logo, -1, -1) / reachAt(logo, 1, 1)).toBeCloseTo(1.8)
})

test('Should take measurements from a chosen point inside a concave contour', () => {
  const shape = defineShape({
    contour: [
      [0, 0],
      [6, 0],
      [6, 2],
      [2, 2],
      [2, 5],
      [0, 5],
    ],
    center: [1, 1],
  })

  expect(reachAt(shape, 1, 0)).toBeCloseTo(5 * reachAt(shape, -1, 0))
  expect(reachAt(shape, 0, 1)).toBeCloseTo(4 * reachAt(shape, 0, -1))
  expect(reachAt(shape, 1, 1)).toBeCloseTo(Math.SQRT2 * reachAt(shape, -1, 0))
})

test('Should interpolate clockwise radii, including the seam at the right', () => {
  const radii = [2, 4, 3, 1]
  const shape = defineShape({ radii })
  const unit = reachAt(shape, 0, -1)

  expect(shape.radii).toHaveLength(RAYS)
  expect(reachAt(shape, 1, 0)).toBeCloseTo(2 * unit)
  expect(reachAt(shape, 0, 1)).toBeCloseTo(4 * unit)
  expect(reachAt(shape, -1, 0)).toBeCloseTo(3 * unit)
  expect(reachAt(shape, 1, -1)).toBeCloseTo(1.5 * unit)
  expect(
    differenceBetween(shape, defineShape({ radii: shape.radii })),
  ).toBeLessThan(1e-8)
  expect(
    differenceBetween(
      shape,
      defineShape({ radii: radii.map((r) => r * 1e300) }),
    ),
  ).toBeLessThan(1e-8)
  expect(radii).toEqual([2, 4, 3, 1])
})

test('Should use a circle when no closed body can be measured', () => {
  const empty: ShapeDefinition[] = [
    { contour: [] },
    {
      contour: [
        [1, 1],
        [1, 1],
        [1, 1],
      ],
    },
    {
      contour: [
        [1, 1],
        [2, 2],
        [3, 3],
      ],
    },
    {
      contour: [
        [1, 1],
        [2, 2],
        [Number.NaN, 3],
      ],
    },
    { contour: BOX, center: [8, 1] },
    { radii: [] },
    { radii: [-1, 2] },
    { radii: [2, 0, 1] },
    { radii: [1, Infinity] },
    { radii: [Number.NaN] },
  ]

  for (const shape of empty)
    expect(defineShape(shape)).toEqual(defineShape({ parts: [] }))
})

test('Should find the inside of a narrow L even when its centroid falls outside', () => {
  const contour = [
    [0, 0],
    [6, 0],
    [6, 1],
    [1, 1],
    [1, 5],
    [0, 5],
  ] as const
  const automatic = defineShape({ contour })
  const reversed = defineShape({ contour: [...contour].reverse() })
  const elbow = defineShape({ contour, center: [0.5, 0.5] })

  expect(differenceBetween(automatic, elbow)).toBeLessThan(1e-8)
  expect(differenceBetween(reversed, elbow)).toBeLessThan(1e-8)
  expect(reachAt(automatic, 1, 0) / reachAt(automatic, -1, 0)).toBeCloseTo(11)
})

test('Should keep the outermost edge for an overhang with an interior centroid', () => {
  const shape = defineShape({
    contour: [
      [0, 0],
      [9, 0],
      [9, 5],
      [7, 5],
      [7, 3],
      [2, 3],
      [2, 5],
      [0, 5],
    ],
  })
  expect(reachAt(shape, 1, 0)).toBeCloseTo(reachAt(shape, -1, 0))
  expect(reachAt(shape, 0, 1)).toBeLessThan(reachAt(shape, 0, -1))
})

test('Should avoid measuring from a vanishing sliver between two steps', () => {
  const inset = 3 - 2 * Number.EPSILON
  const contour = [
    [0, 0],
    [3, 0],
    [3, 1],
    [4, 1],
    [4, 3],
    [inset, 3],
    [inset, 2],
    [0, 2],
  ] as const
  const shape = defineShape({ contour })
  const fromCentroid = defineShape({ contour, center: [2, 1.25] })

  expect(differenceBetween(shape, fromCentroid)).toBeLessThan(1e-8)
})
