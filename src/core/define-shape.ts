import { resample, traceContour } from './contour.ts'
import { clamp, isSound } from './geometry.ts'
import type { Mold } from './mold.ts'
import { fitRadii, pour } from './mold.ts'
import type { Ball, Field, Part } from './sculpt.ts'
import { fieldOf, melt, nearest } from './sculpt.ts'
import type { Point } from './types.ts'

/** Balls and necks that melt into a single body. */
export interface CustomShape {
  /**
   * `[x, y, radius]` for a ball, or `[x, y, radius, x, y, radius]` for a neck
   * between two. Neither the place nor the scale matter: the result is always
   * fitted. A part that touches nothing stretches until it does.
   */
  readonly parts: readonly Part[]
  /** How much the parts melt together, from `1` to `12`. Default: `3`. */
  readonly softness?: number
  readonly contour?: never
  readonly radii?: never
}

/** A closed outline, such as a logo. */
export interface ContourShape {
  /** Ordered [x, y] vertices in either direction. The last joins the first. */
  readonly contour: readonly Point[]
  /** Where to measure from. The centroid is used when it can see the outline. */
  readonly center?: Point
  readonly parts?: never
  readonly radii?: never
}

/** A body measured from the inside out. */
export interface RadialShape {
  /** Positive distances at equal angles, clockwise from the right. */
  readonly radii: readonly number[]
  readonly parts?: never
  readonly contour?: never
}

/** The three ways to describe a body of your own. */
export type ShapeDefinition = CustomShape | ContourShape | RadialShape

const BALL: Part = [0, 0, 1]
const SPREAD = 52
const SOFTNESS = 3
const HARDEST = 0.5
const SOFTEST = 40
const NECK = 0.6
const THINNEST = 0.2

const ballsOf = (part: Part): readonly Ball[] => {
  if (part.length === 3) return [part]

  const [x, y, radius, ...end] = part

  return [[x, y, radius], end]
}

const isSolid = (part: Part): boolean => {
  return ballsOf(part).every(([x, y, radius]) => {
    return radius > 0 && [x, y, radius].every(isSound)
  })
}

const heartOf = (balls: readonly Ball[]): Point => {
  let [x, y, total] = [0, 0, 0]

  for (const [ballX, ballY, radius] of balls) {
    const weight = radius ** 4

    x += ballX * weight
    y += ballY * weight
    total += weight
  }

  return [x / total, y / total]
}

/** Ties a part to the heart, so the body is always in one piece. */
const limbOf = (part: Part, [heartX, heartY]: Point, scale: number): Field => {
  const balls = ballsOf(part).map(([ballX, ballY, radius]): Ball => {
    const x = (ballX - heartX) * scale
    const y = (ballY - heartY) * scale

    return [x, y, Math.max(radius * scale, Math.hypot(x, y) * THINNEST)]
  })
  const [start, end] = balls
  const necks = balls.map(([x, y, radius]): Part => {
    return [0, 0, radius * NECK, x, y, radius]
  })
  const limb = end ? [...necks, [...start!, ...end] as const] : necks

  return nearest(limb.map(fieldOf))
}

const sculpt = ({ parts, softness = SOFTNESS }: CustomShape): Mold => {
  const solid = parts.some(isSolid) ? parts.filter(isSolid) : [BALL]
  const balls = solid.flatMap(ballsOf)
  const heart = heartOf(balls)
  const reaches = balls.map(([x, y, radius]) => {
    return Math.hypot(x - heart[0], y - heart[1]) + radius
  })
  const scale = SPREAD / Math.max(...reaches)
  const limbs = solid.map((part) => limbOf(part, heart, scale))

  return pour(melt(limbs, clamp(softness || 0, HARDEST, SOFTEST)), 1)
}

/** Distances shared by the sculptor's input check and the finished body. */
export const measurementsOf = (
  shape: ContourShape | RadialShape,
): readonly number[] | undefined => {
  const radii = shape.contour
    ? traceContour(shape.contour, shape.center)
    : resample(shape.radii)

  return radii.length &&
    radii.every((r) => Number.isFinite(r) && r > Number.EPSILON)
    ? radii
    : undefined
}

/**
 * Builds a body from parts, a polygon or evenly spaced radii. Define it
 * once, outside of your components. A contour keeps its outermost edge
 * in each direction. Unusable measurements give a circle.
 *
 * @example
 * const mouse = defineShape({
 *   softness: 4,
 *   parts: [
 *     [0, 8, 28],
 *     [-26, -20, 17],
 *     [26, -20, 17],
 *   ],
 * })
 * const kite = defineShape({ contour: [[0, -4], [3, 0], [0, 6], [-3, 0]] })
 * const flower = defineShape({ radii: [4, 3, 4, 3, 4, 3, 4, 3] })
 */
export const defineShape = (shape: ShapeDefinition): Mold => {
  if (shape.parts) return sculpt(shape)

  const radii = measurementsOf(shape)

  return radii ? fitRadii(radii) : sculpt({ parts: [BALL] })
}
