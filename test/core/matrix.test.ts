import { expect, test } from 'vitest'
import type { Matrix } from '../../src/core/matrix.ts'
import {
  carry,
  castOf,
  fitOf,
  gapOf,
  inverse,
  middleOf,
  moveOf,
  multiply,
  sizeOf,
  spreadOf,
} from '../../src/core/matrix.ts'
import type { Point } from '../../src/core/types.ts'
import type { Outline } from '../../src/render/eyes.ts'

const SHAPE: Outline = [
  [-6, -4],
  [6, -5],
  [5, 5],
  [-5, 4],
]
const LEAN: Matrix = [1.2, 0.3, -0.4, 0.9]
const ORIGIN: Point = [0, 0]

const near = (numbers: readonly number[]) => {
  return numbers.map((number) => expect.closeTo(number, 6) as number)
}

test('Should know how much bigger a matrix makes things', () => {
  expect(sizeOf([2, 0, 0, 3])).toBe(6)
  expect(sizeOf([1, 2, 1, 2])).toBe(0)
})

test('Should find the middle of an outline', () => {
  expect(middleOf([...SHAPE, [10, 20]])).toEqual([2, 4])
})

test('Should undo a matrix with its inverse', () => {
  expect(multiply(LEAN, inverse(LEAN))).toEqual(near([1, 0, 0, 1]))
})

test('Should not try to bring back what has lost its size', () => {
  const gone = SHAPE.map((): Point => [3, 4])

  expect(inverse([0, 0, 0, 0]).map(Math.abs)).toEqual([0, 0, 0, 0])
  expect(moveOf(castOf(gone), SHAPE).transform).not.toMatch(/NaN|Infinity/)
})

test('Should do the second matrix first', () => {
  const [twice] = carry([2, 0, 0, 2], carry(LEAN, SHAPE, ORIGIN), ORIGIN)
  const [once] = carry(multiply([2, 0, 0, 2], LEAN), SHAPE, ORIGIN)

  expect(once).toEqual(near(twice!))
})

test('Should find the matrix that took a shape somewhere', () => {
  const moved = carry(LEAN, SHAPE, ORIGIN).map(([x, y]): Point => {
    return [x + 30, y + 40]
  })

  expect(fitOf(SHAPE, spreadOf(SHAPE, ORIGIN), moved, [30, 40])).toEqual(
    near(LEAN),
  )
})

test('Should find out where an outline has gone, wherever it was', () => {
  const outline = SHAPE.map(([x, y]): Point => [x + 50, y + 60])
  const moved = carry(LEAN, outline, ORIGIN).map(([x, y]): Point => {
    return [x + 30, y + 40]
  })
  const { fit, transform, spots } = moveOf(castOf(outline), moved)

  expect(fit).toEqual(near(LEAN))
  expect(transform).toBe('matrix(1.2 0.3 -0.4 0.9 30 40)')
  expect(spots).toEqual(moved.map(near))
})

test('Should know how far it is to a point', () => {
  expect(gapOf([1, 2], [4, -2])).toBe(5)
})
