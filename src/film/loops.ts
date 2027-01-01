import { clamp } from '../core/geometry.ts'
import { isObject, known, lookOf } from '../look.ts'
import type { Gesture, GestureSpec } from '../motion/gestures.ts'
import { SHINE } from '../motion/gestures.ts'
import type { State, StateSpec } from '../motion/states.ts'
import { ROLL_STEP, STATES } from '../motion/states.ts'
import type { BotijoOptions } from '../options.ts'
import { FINISHES } from '../render/finishes.ts'

/** Seconds after which each state can start over and nobody will notice. */
const SECONDS: Readonly<Record<State, number>> = {
  idle: 7.2,
  listening: 3.9,
  thinking: 5.2,
  reading: 4.15,
  searching: 4.4,
  working: 4 * ROLL_STEP,
  writing: 2.86,
  speaking: 3.1,
  waiting: 2.7,
  confused: 4.5,
  success: 2.6,
  error: 4,
  warning: 3.2,
  sleeping: 9.2,
  offline: 1,
  happy: 3,
  excited: 3.36,
  laughing: 4.14,
  love: 3.44,
  shy: 6.3,
  sad: 5.4,
  scared: 3.3,
  surprised: 2.4,
  angry: 2.2,
  dizzy: 4.8,
}

/** Gestures that have to come once in every loop. */
const ENCORES: Readonly<Partial<Record<State, Gesture | GestureSpec>>> = {
  success: SHINE,
  excited: 'spin',
  scared: 'gasp',
  surprised: 'hop',
}

const USUAL = 6
const SHORTEST = 2
const LONGEST = 12

export interface Routine {
  readonly state: StateSpec
  readonly seconds: number
}

/** Four steps can bring the outline back, but the fabric needs a full turn. */
const workingTime = (options: BotijoOptions): number => {
  const { finish, figure } = lookOf(options, '').rig

  return FINISHES[finish].fabric && figure.sides > 2
    ? clamp(figure.sides * ROLL_STEP, SHORTEST, LONGEST)
    : SECONDS.working
}

/** What a bot does in a film of its state, and how long it lasts. */
export const routineOf = (options: BotijoOptions): Routine => {
  const { state } = options

  if (isObject(state)) {
    const period =
      state.every?.[1] ??
      (state.motion === STATES.working.motion ? workingTime(options) : USUAL)

    return { state, seconds: clamp(period || 0, SHORTEST, LONGEST) }
  }

  const name = known(state, SECONDS, 'idle')
  const seconds = name === 'working' ? workingTime(options) : SECONDS[name]
  const encore = ENCORES[name]

  const every = encore && ([encore, seconds] as const)

  return { state: { ...STATES[name], ...(every && { every }) }, seconds }
}
