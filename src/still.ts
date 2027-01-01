import { blob, clamp, sound } from './core/geometry.ts'
import { hash } from './core/hash.ts'
import type { Point } from './core/types.ts'
import type { Look } from './look.ts'
import { lookOf } from './look.ts'
import { aim } from './motion/aim.ts'
import { attend } from './motion/attention.ts'
import type { Pose } from './motion/pose.ts'
import { heal } from './motion/pose.ts'
import type { BotijoOptions, Target } from './options.ts'
import type { Dent } from './render/body.ts'
import { gazeOf } from './render/eyes.ts'
import { paintFrame } from './render/frame.ts'
import type { Frame } from './render/nodes.ts'
import { sceneMarkup } from './render/scene.ts'

export const INTACT: Dent = { angle: 0, depth: 0 }

export const levelOf = ({ level }: BotijoOptions): number | undefined => {
  const loudness = typeof level === 'function' ? level() : level

  return loudness === undefined ? loudness : clamp(loudness || 0, 0, 1)
}

export const sightOf = ({
  lookAt,
}: BotijoOptions): Target | null | undefined => {
  return typeof lookAt === 'function' ? lookAt() : lookAt
}

/** Those of an iframe are not an `Element` of this window, but have a box. */
export const isElement = (target: Target): target is Element => {
  return 'function' === typeof (target as Element).getBoundingClientRect
}

export const stillPose = (
  { rig, state }: Look,
  level?: number,
  attention?: Point,
  time = sound(state.still),
): Pose => {
  const pose = aim(state, rig.traits, {
    time,
    since: time,
    phase: rig.traits.phase,
    level,
    sides: rig.figure.sides,
  })

  // Springs never leave a place that is not a number, so none starts there.
  heal(pose)
  if (attention) attend(pose, attention)

  return pose
}

const stillFrame = ({ rig, state, glyph }: Look, pose: Pose): Frame => {
  const time = sound(state.still)
  const frame = paintFrame(
    { ...rig, still: true },
    pose,
    {
      gaze: gazeOf(rig.traits.eyes, pose, time, glyph),
      glyph,
      time,
      dent: INTACT,
      gleam: 0,
      lag: [0, 0],
    },
    blob,
  )

  if (!frame.light?.['fill-opacity']) delete frame.light

  delete frame.gleam

  return frame
}

const PLACEHOLDER = 'botijo'

/**
 * Ids are a hash of the drawing itself. Two bots can only share an id when
 * they are identical, so gradients never leak between islands or roots. With
 * a `mark` of its own, not even then.
 */
export const stillDrawing = (
  options: BotijoOptions,
  attention?: Point,
  mark = '',
) => {
  const look = lookOf(options, PLACEHOLDER)
  const pose = stillPose(look, levelOf(options), attention)
  const rig = { ...look.rig, still: true }
  const frame = stillFrame(look, pose)
  const markup = sceneMarkup(rig, frame)

  return {
    markup: markup.replaceAll(
      PLACEHOLDER,
      `b${hash(markup).toString(36)}${mark}`,
    ),
    frame,
    rig,
  }
}

export const stillMarkup = (
  options: BotijoOptions,
  attention?: Point,
  mark?: string,
): string => {
  return stillDrawing(options, attention, mark).markup
}
