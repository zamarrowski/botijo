import { isSound, sound } from './core/geometry.ts'
import type { Point } from './core/types.ts'
import { attentionWithin } from './drawing.ts'
import { lookOf } from './look.ts'
import type { Pose } from './motion/pose.ts'
import { CHANNELS } from './motion/pose.ts'
import type { BotijoOptions } from './options.ts'
import type { BadgeFace } from './render/badge.ts'
import { badgeOpacity, pinAt, reachOf } from './render/badge.ts'
import { bodyOf } from './render/body.ts'
import type { Ellipse, Gaze, Outline } from './render/eyes.ts'
import { faceOf, gazeOf } from './render/eyes.ts'
import type { Finish } from './render/finishes.ts'
import { FINISHES } from './render/finishes.ts'
import { OUTLINE } from './render/scene.ts'
import type { Shadow } from './render/shadow.ts'
import { INSET, SCALE, shadowOf } from './render/shadow.ts'
import type { Tones } from './render/tones.ts'
import { boxFor } from './render/view-box.ts'
import { INTACT, levelOf, stillPose } from './still.ts'

export interface PoseOptions extends BotijoOptions {
  /** Seconds into the state. Defaults to the still pose used by renderBotijo. */
  readonly time?: number
  /** Set individual channels after the state, level and gaze have been applied. */
  readonly pose?: Partial<Pose>
}

/**
 * A free-standing sign in the same finish as the body. Draw its outline
 * with midpoint curves and any separate dot with the same material.
 */
export interface BadgePose extends BadgeFace {
  readonly center: Point
  readonly opacity: number
  /** A single-point stroke for the dot of a ?, ! or i. */
  readonly strokes: readonly (readonly Point[])[]
  /** Diameter of the dot, or zero for a continuous sign. */
  readonly strokeWidth: number
  /** The dot has the same dye as the rest of the sign. */
  readonly ink: string
}

/** A drawing as plain data. All positions include the body's movement. */
export interface BotijoPose {
  readonly time: number
  readonly pose: Readonly<Pose>
  /** The usual 100 × 100 square, extended to fit the drawing. */
  readonly viewBox: readonly [
    x: number,
    y: number,
    width: number,
    height: number,
  ]
  readonly finish: Finish
  /** Closed outline. Each point controls a curve between adjacent midpoints. */
  readonly body: Outline
  /** Stroke width for the line finish. Zero for a filled body. */
  readonly lineWidth: number
  /** Left and right outlines. An eye turned away from you is an empty list. */
  readonly eyes: Gaze
  /** White highlights in the eyes. */
  readonly glints: readonly Ellipse[]
  /** Body and eye colours, with the state's tint already applied. */
  readonly colors: Tones
  readonly shadow: Shadow | null
  readonly badge: BadgePose | null
}

/**
 * Samples a state for a renderer of your own, without a browser, SVG or a
 * running animation. The result can be sent as JSON. Time samples the
 * state's motion directly, without springs or one-off gestures.
 *
 * @example
 * const { body, eyes, colors } = poseOf({
 *   name: 'ada', state: 'thinking', time: 1.2, finish: 'flat',
 * })
 */
export const poseOf = (options: PoseOptions = {}): BotijoPose => {
  const look = lookOf(options, '')
  const { rig, glyph, state } = look
  const { finish, badge: pin } = rig
  const time = isSound(options.time) ? options.time : sound(state.still)
  const pose = stillPose(look, levelOf(options), attentionWithin(options), time)

  if (options.pose) {
    for (const channel of CHANNELS) {
      const value = options.pose[channel]

      if (isSound(value)) pose[channel] = value
    }
  }

  const body = bodyOf(rig.figure, pose, time, INTACT)
  const gaze = gazeOf(rig.traits.eyes, pose, time, glyph)
  const { eyes, glints, ink } = faceOf(rig, body, pose, gaze, glyph)
  const scale = rig.shadow ? SCALE : 1
  const [left, top] = rig.shadow ? INSET : [0, 0]
  const place = ([x, y]: Point): Point => [
    left + (x + pose.x) * scale,
    top + (y + pose.y + pose.float) * scale,
  ]
  const outline = body.outline.map(place)
  const bounds = outline.flat()
  const lineWidth = finish === 'line' ? OUTLINE * scale : 0
  const { fabric, polish } = FINISHES[finish]
  let badge: BadgePose | null = null
  let shadow: Shadow | null = null

  if (pin) {
    const { dot } = pin
    const [x, y] = place(pinAt(pin, body.outline, eyes))
    const reach = reachOf(pin) * scale
    const placeSign = ([a, b]: Point): Point => [x + a * scale, y + b * scale]

    bounds.push(x - reach, y - reach, x + reach, y + reach)
    badge = {
      kind: pin.kind,
      corner: pin.corner,
      colors: pin.colors,
      color: pin.color,
      ink: pin.colors.ink,
      center: [x, y],
      radius: pin.radius * scale,
      opacity: badgeOpacity(pose.puff),
      gap: pin.gap * scale,
      borderWidth: pin.borderWidth * scale,
      strokeWidth: dot ? 2 * dot[2] * scale : 0,
      outline: pin.outline.map(placeSign),
      strokes: dot ? [[placeSign([dot[0], dot[1]])]] : [],
    }
  }

  if (rig.shadow) {
    const { cx, cy, rx, ry, opacity } = shadowOf(rig, pose)

    shadow = {
      cx: left + cx * scale,
      cy: top + cy * scale,
      rx: rx * scale,
      ry: ry * scale,
      opacity,
    }
    bounds.push(
      shadow.cx - shadow.rx,
      shadow.cy - shadow.ry,
      shadow.cx + shadow.rx,
      shadow.cy + shadow.ry,
    )
  }

  return {
    time,
    pose,
    viewBox: boxFor(bounds, lineWidth / 2),
    finish,
    body: outline,
    lineWidth,
    eyes: [eyes[0].map(place), eyes[1].map(place)],
    glints:
      fabric || polish
        ? glints.map(({ cx, cy, rx, ry }) => {
            const [x, y] = place([cx, cy])

            return { cx: x, cy: y, rx: rx * scale, ry: ry * scale }
          })
        : [],
    colors: { ...rig.tones, ink: ink === 'currentColor' ? '#000000' : ink },
    shadow,
    badge,
  }
}
