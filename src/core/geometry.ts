import type { Point } from './types.ts'

export const TAU = Math.PI * 2

export const clamp = (value: number, min: number, max: number): number => {
  return Math.min(max, Math.max(min, value))
}

export const lerp = (from: number, to: number, amount: number): number => {
  return from + (to - from) * amount
}

export const round = (value: number): number => Math.round(value * 100) / 100

const LARGEST = 1e9

/** Whether a number can be drawn. A single `NaN` would spoil the whole bot. */
export const isSound = (value: unknown): value is number => {
  return typeof value === 'number' && Math.abs(value) < LARGEST
}

/** A number that can be drawn. It is zero if this one cannot. */
export const sound = (value: unknown): number => (isSound(value) ? value : 0)

const at = (x: number, y: number): string => `${round(x)} ${round(y)}`

export const blob = (points: readonly Point[], close = 'Z'): string => {
  const [startX, startY] = points[0]!
  const [endX, endY] = points.at(-1)!
  let path = `M${at((endX + startX) / 2, (endY + startY) / 2)}`

  for (let index = 0; index < points.length; index++) {
    const [x, y] = points[index]!
    const [nextX, nextY] = points[(index + 1) % points.length]!
    const middle = at((x + nextX) / 2, (y + nextY) / 2)

    path += index ? `T${middle}` : `Q${at(x, y)} ${middle}`
  }

  return path + close
}
