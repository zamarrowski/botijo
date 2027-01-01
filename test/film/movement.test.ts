import { expect, test } from 'vitest'
import { TAU } from '../../src/core/geometry.ts'
import { carry } from '../../src/core/matrix.ts'
import type { Point } from '../../src/core/types.ts'
import type { Movement } from '../../src/film/movement.ts'
import { movementOf } from '../../src/film/movement.ts'
import type { Outline } from '../../src/render/eyes.ts'

const BEAN: Outline = [
  [-20, -10],
  [0, -14],
  [20, -10],
  [18, 10],
  [0, 6],
  [-20, 12],
]

const place = (
  outline: Outline,
  turn: number,
  [x, y]: Point,
  grow = 1,
): Outline => {
  const cos = Math.cos(turn) * grow
  const sin = Math.sin(turn) * grow

  return carry([cos, sin, -sin, cos], outline, [-x, -y])
}

const turnsIn = ({ placements }: Movement): number[] => {
  return placements.map(({ turn }) => turn - placements[0]!.turn)
}

test('Should tell a stiff outline with a single shape', () => {
  const outlines = [0, 0.2, 0.4].map((turn, frame) => {
    return place(BEAN, turn, [0, 0], 1 + frame * 0.1)
  })
  const movement = movementOf(outlines)

  expect(movement.shapes).toHaveLength(1)
  expect(turnsIn(movement)).toEqual([
    0,
    expect.closeTo(0.2, 6),
    expect.closeTo(0.4, 6),
  ])
})

test('Should follow something that keeps turning the same way', () => {
  const outlines = Array.from({ length: 13 }, (_, frame) => {
    return place(BEAN, (frame / 6) * TAU, [0, 0])
  })

  expect(turnsIn(movementOf(outlines)).at(-1)).toBeCloseTo(TAU * 2)
})

test('Should change the shape of an outline that bends', () => {
  const bent = BEAN.map(([x, y]): Point => [x, y + (x * x) / 60])
  const { shapes, placements } = movementOf([BEAN, bent, BEAN])

  expect(shapes).toHaveLength(3)
  expect(placements).toHaveLength(3)
})

test('Should hide something without turning it', () => {
  const gone = BEAN.map((): Point => [3, 4])
  const { placements, shapes } = movementOf([
    place(BEAN, 0.5, [0, 0]),
    gone,
    place(BEAN, 0.5, [0, 0]),
  ])

  expect(shapes).toHaveLength(1)
  expect(placements[1]!.stretch).toEqual([0, 0])
  expect(placements[1]!.move).toEqual([3, 4])
  expect(placements[1]!.turn).toBeCloseTo(placements[0]!.turn)
})

test('Should never see something that is always hidden', () => {
  const gone = BEAN.map((): Point => [3, 4])
  const { placements, shapes } = movementOf([gone, gone])

  expect(shapes.flat(2).every(Number.isFinite)).toBe(true)
  expect(placements.map(({ stretch }) => stretch)).toEqual([
    [0, 0],
    [0, 0],
  ])
})

test('Should have a shape for something that hides and bends', () => {
  const bent = BEAN.map(([x, y]): Point => [x, y + (x * x) / 60])
  const gone = BEAN.map((): Point => [3, 4])
  const { shapes } = movementOf([BEAN, gone, bent])

  expect(shapes).toHaveLength(3)
  expect(shapes[1]!.flat().every(Number.isFinite)).toBe(true)
})
