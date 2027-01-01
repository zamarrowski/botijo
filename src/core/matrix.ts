import type { Point } from './types.ts'

type Outline = readonly Point[]

/** `[a, b, c, d]` takes `[x, y]` to `[a x + c y, b x + d y]`. */
export type Matrix = readonly [a: number, b: number, c: number, d: number]

export const SAME: Matrix = [1, 0, 0, 1]
export const ORIGIN: Point = [0, 0]

/** How many times bigger it makes things. */
export const sizeOf = ([a, b, c, d]: Matrix): number => a * d - b * c

/** What undoes a matrix. Nothing brings back what has lost its size. */
export const inverse = (matrix: Matrix): Matrix => {
  const [a, b, c, d] = matrix
  const size = sizeOf(matrix) || Infinity

  return [d / size, -b / size, -c / size, a / size]
}

/** Does the second one first, as matrices do. */
export const multiply = (
  [a, b, c, d]: Matrix,
  [e, f, g, h]: Matrix,
): Matrix => {
  return [a * e + c * f, b * e + d * f, a * g + c * h, b * g + d * h]
}

export const middleOf = (outline: Outline): Point => {
  let x = 0
  let y = 0

  for (const point of outline) {
    x += point[0]
    y += point[1]
  }

  return [x / outline.length, y / outline.length]
}

/** Takes an outline from its middle through a matrix. */
export const carry = (
  [a, b, c, d]: Matrix,
  outline: Outline,
  [middleX, middleY]: Point,
): Outline => {
  return outline.map((point): Point => {
    const x = point[0] - middleX
    const y = point[1] - middleY

    return [a * x + c * y, b * x + d * y]
  })
}

/** Sums each point of a shape times the same one of an outline. */
const productOf = (
  shape: Outline,
  outline: Outline,
  [middleX, middleY]: Point,
): Matrix => {
  let [a, b, c, d] = [0, 0, 0, 0]

  for (let index = 0; index < shape.length; index++) {
    const [x, y] = shape[index]!
    const [toX, toY] = outline[index]!

    a += (toX - middleX) * x
    b += (toY - middleY) * x
    c += (toX - middleX) * y
    d += (toY - middleY) * y
  }

  return [a, b, c, d]
}

export const spreadOf = (outline: Outline, middle: Point): Matrix => {
  return productOf(outline, outline, middle)
}

/**
 * The matrix that leaves a shape as close as it gets to an outline, by least
 * squares. Needs the spread of the shape.
 */
export const fitOf = (
  shape: Outline,
  spread: Matrix,
  outline: Outline,
  middle: Point,
): Matrix => {
  return multiply(productOf(shape, outline, middle), inverse(spread))
}

/** An outline, kept to find out later where it has gone. */
export interface Cast {
  readonly middle: Point
  /** The same outline, around its middle. */
  readonly shape: Outline
  readonly spread: Matrix
}

export const castOf = (outline: Outline): Cast => {
  const middle = middleOf(outline)

  return {
    middle,
    shape: carry(SAME, outline, middle),
    spread: spreadOf(outline, middle),
  }
}

interface Move {
  readonly fit: Matrix
  readonly transform: string
  /** Where it leaves each point. */
  readonly spots: Outline
}

/** What takes an outline as close as it gets to another one. */
export const moveOf = (
  { middle, shape, spread }: Cast,
  outline: Outline,
): Move => {
  const [goalX, goalY] = middleOf(outline)
  const fit = fitOf(shape, spread, outline, [goalX, goalY])
  const [[x, y]] = carry(fit, [middle], ORIGIN) as [Point]
  const place = [...fit, goalX - x, goalY - y]

  return {
    fit,
    transform: `matrix(${place.map((value) => +value.toFixed(4)).join(' ')})`,
    spots: carry(fit, shape, ORIGIN).map(([right, down]): Point => {
      return [right + goalX, down + goalY]
    }),
  }
}

/** How far it is from one point to another. */
export const gapOf = ([x, y]: Point, [toX, toY]: Point): number => {
  return Math.hypot(toX - x, toY - y)
}
