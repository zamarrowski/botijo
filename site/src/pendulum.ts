const PULL = 34
const LOSS = 1.9
const FASTEST = 2.6
const WIDEST = 0.42

/** Something that hangs. At 0 it is straight down, and it grows leftwards. */
export interface Pendulum {
  /** In radians. */
  angle: number
  /** In radians per second. */
  spin: number
}

const limit = (value: number, extent: number): number => {
  return Math.max(-extent, Math.min(value, extent))
}

/** It never makes it go faster than `fastest`. */
export const push = (
  pendulum: Pendulum,
  spin: number,
  fastest = FASTEST,
): void => {
  const extent = Math.max(fastest, Math.abs(pendulum.spin))

  pendulum.spin = limit(pendulum.spin + spin, extent)
}

/** Takes it somewhere by hand. Let go, it carries on at the same speed. */
export const carry = (
  pendulum: Pendulum,
  angle: number,
  seconds: number,
): void => {
  const target = limit(angle, WIDEST)

  if (seconds > 0)
    pendulum.spin = limit((target - pendulum.angle) / seconds, FASTEST)
  pendulum.angle = target
}

/** Moves it forward in time. Returns whether it is still. */
export const swing = (pendulum: Pendulum, seconds: number): boolean => {
  const { angle, spin } = pendulum

  pendulum.spin -= (PULL * Math.sin(angle) + LOSS * spin) * seconds
  pendulum.angle += pendulum.spin * seconds

  return Math.abs(pendulum.angle) < 0.0008 && Math.abs(pendulum.spin) < 0.004
}
