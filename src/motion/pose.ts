import { isSound } from '../core/geometry.ts'

/**
 * Everything that can move in a bot. Distances are in units of its 100 × 100
 * canvas and angles in radians, unless said otherwise. Each channel follows
 * its target through its own spring.
 */
export interface Pose {
  /** Sideways shift. */
  x: number
  /** Jump height, negative upwards. Driven by gravity: use a gesture. */
  y: number
  /** Vertical shift that gravity ignores, negative upwards. */
  float: number
  /** Lean, in degrees. */
  tilt: number
  /** Turns the body like a wheel. The face stays upright. */
  roll: number
  /** Positive is short and wide, negative is tall and thin. */
  squash: number
  /** Size of the body. */
  puff: number
  /** How much the body sinks into its lower half, from 0 to 1. */
  sag: number
  /** How much the shape softens into a circle, from 0 to 1. */
  melt: number
  /** Height of the waves that run along the edge. */
  ripple: number
  /** How far the top trails behind the bottom. Follows movement by itself. */
  sway: number
  /** Turn to the sides. Positive looks right. */
  yaw: number
  /** Nod. Positive looks up. */
  pitch: number
  /** How open the eyes are, from 0 to 1. */
  open: number
  /** -1 closes the left eye, 1 closes the right one. */
  wink: number
  /** Width of the eyes. */
  wide: number
  /** Slant of the eyelids: positive is angry, negative is sad. */
  slant: number
  /** Bends the eyes: 1 is `^ ^`, -1 is asleep. */
  arc: number
  /** Size of the eyes. */
  grow: number
  /** Visibility of the glint in the eyes, from 0 to 1. */
  glint: number
  /** Light inside the body, from 0 to 1. */
  glow: number
}

export type Channel = keyof Pose

export const REST: Readonly<Pose> = {
  x: 0,
  y: 0,
  float: 0,
  tilt: 0,
  roll: 0,
  squash: 0,
  puff: 1,
  sag: 0,
  melt: 0,
  ripple: 0,
  sway: 0,
  yaw: 0,
  pitch: 0,
  open: 1,
  wink: 0,
  wide: 1,
  slant: 0,
  arc: 0,
  grow: 1,
  glint: 1,
  glow: 0,
}

export const CHANNELS = /* @__PURE__ */ Object.keys(REST) as readonly Channel[]

/** Leaves at rest whatever cannot be drawn. */
export const heal = (pose: Pose): void => {
  for (const channel of CHANNELS) {
    if (!isSound(pose[channel])) pose[channel] = REST[channel]
  }
}
