import { isSound } from '../core/geometry.ts'
import type { Channel, Pose } from './pose.ts'
import { CHANNELS } from './pose.ts'

export type Spring = readonly [stiffness: number, damping: number]

const STEP = 1 / 120
const GRAVITY = 640
const BOUNCE = 0.3
const DIVE = 45
const IMPACT = 0.018
const SPLASH = 0.05
const CALM = 0.004
/**
 * The longest step that takes any spring closer to its target. With a longer
 * one some would go past it, farther each time.
 */
export const SAFE_STEP = 0.08

const EYES: Spring = [420, 32]
const LOOK: Spring = [130, 17]
const BODY: Spring = [150, 13]
const JELLY: Spring = [120, 9]

const SPRINGS: Readonly<Record<Exclude<Channel, 'y'>, Spring>> = {
  x: [260, 17],
  float: BODY,
  tilt: BODY,
  roll: [230, 17],
  squash: [270, 13],
  puff: [260, 15],
  sag: JELLY,
  melt: JELLY,
  ripple: [80, 7],
  sway: [210, 8],
  yaw: LOOK,
  pitch: LOOK,
  open: EYES,
  wink: [700, 45],
  wide: EYES,
  slant: EYES,
  arc: EYES,
  grow: [300, 17],
  glint: EYES,
  glow: [120, 20],
}

const SPRUNG = /* @__PURE__ */ Object.keys(
  SPRINGS,
) as readonly (keyof typeof SPRINGS)[]

export const motionless = (): Pose => {
  const speeds = CHANNELS.map((channel) => [channel, 0])

  return Object.fromEntries(speeds) as Pose
}

const fall = (pose: Pose, speed: Pose, seconds: number): void => {
  if (pose.y >= 0 && speed.y >= 0) return

  speed.y += GRAVITY * seconds
  pose.y += speed.y * seconds

  if (pose.y < 0) return

  speed.squash += speed.y * IMPACT
  speed.ripple += speed.y * SPLASH
  speed.y = speed.y > DIVE ? speed.y * -BOUNCE : 0
  pose.y = 0
}

export const pull = (
  value: number,
  speed: number,
  target: number,
  [stiffness, damping]: Spring,
  seconds: number,
): number => {
  return speed + (stiffness * (target - value) - damping * speed) * seconds
}

export const substeps = (seconds: number): number => {
  return Math.max(1, Math.ceil(seconds / STEP))
}

/** `hurry` is how many times faster than the rest the eyes turn. */
export const integrate = (
  pose: Pose,
  speed: Pose,
  target: Readonly<Pose>,
  seconds: number,
  hurry = 1,
): void => {
  const count = substeps(seconds)
  const slice = seconds / count

  for (let index = 0; index < count; index++) {
    for (const channel of SPRUNG) {
      if (!isSound(target[channel])) continue

      const spring = SPRINGS[channel]
      const step = spring === LOOK ? Math.min(SAFE_STEP, slice * hurry) : slice

      speed[channel] = pull(
        pose[channel],
        speed[channel],
        target[channel],
        spring,
        step,
      )
      pose[channel] += speed[channel] * step
    }

    pose.puff = Math.max(0, pose.puff)
    fall(pose, speed, slice)
  }
}

export const isCalm = (
  pose: Readonly<Pose>,
  speed: Readonly<Pose>,
  target: Readonly<Pose>,
): boolean => {
  return (
    pose.y === 0 &&
    SPRUNG.every((channel) => {
      return (
        Math.abs(pose[channel] - target[channel]) < CALM &&
        Math.abs(speed[channel]) < CALM * 10
      )
    })
  )
}
