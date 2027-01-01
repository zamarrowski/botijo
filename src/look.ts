import { isHex, mix } from './core/color.ts'
import type { Color } from './core/colors.ts'
import { COLORS } from './core/colors.ts'
import { clamp } from './core/geometry.ts'
import type { Mold } from './core/mold.ts'
import { moldOf } from './core/shapes.ts'
import type { Traits } from './core/traits.ts'
import { WEIGHTS, traitsOf } from './core/traits.ts'
import type { Paint } from './core/types.ts'
import type { StateSpec } from './motion/states.ts'
import { STATES } from './motion/states.ts'
import type { BotijoOptions } from './options.ts'
import type { Pin } from './render/badge.ts'
import { BADGES, CORNERS, pinOf } from './render/badge.ts'
import { FINISHES } from './render/finishes.ts'
import type { Glyph } from './render/glyphs.ts'
import { GLYPHS } from './render/glyphs.ts'
import type { Rig } from './render/rig.ts'
import { tonesOf } from './render/tones.ts'

export interface Look {
  readonly rig: Rig
  readonly state: StateSpec
  /** What the state turns the eyes into, if it does. */
  readonly glyph: Glyph | undefined
  /** Changes when the drawing needs other elements. */
  readonly structure: string
  /** Changes when the bot becomes someone else, not while it is sculpted. */
  readonly identity: string
  /** Changes when the state does. */
  readonly mood: string
}

const SMALL = 48

export const isObject = <T>(value: T): value is T & object => {
  return typeof value === 'object' && value !== null
}

export const known = <T extends string, Fallback>(
  value: unknown,
  table: Readonly<Record<T, unknown>>,
  fallback: Fallback,
): T | Fallback => {
  return typeof value === 'string' && Object.hasOwn(table, value)
    ? (value as T)
    : fallback
}

const traitsFor = (
  { name, shape, eyes }: BotijoOptions,
  state: StateSpec,
): Traits => {
  const traits = traitsOf(name ?? '')
  const own = known(eyes, WEIGHTS.eyes, traits.eyes)

  return {
    ...traits,
    shape: known(shape, WEIGHTS.shape, traits.shape),
    eyes: known(state.eyes, WEIGHTS.eyes, own),
  }
}

const bodyOf = ({ shape }: BotijoOptions, traits: Traits): Mold => {
  return isObject(shape) && 'radii' in shape && 'room' in shape
    ? shape
    : moldOf(traits.shape)
}

const stateOf = ({ state }: BotijoOptions): StateSpec => {
  return isObject(state) ? state : STATES[known(state, STATES, 'idle')]
}

const hexOf = (value: unknown, fallback: Color): string => {
  return isHex(value) ? value : COLORS[known(value, COLORS, fallback)]
}

const badgeOf = (
  options: BotijoOptions,
  state: StateSpec,
  finish: Rig['finish'],
): Pin | undefined => {
  const badge =
    options.badge === 'none'
      ? 'none'
      : known(options.badge, BADGES, state.badge)
  const kind = known(badge, BADGES, undefined)

  if (!kind) return undefined

  const color = hexOf(options.badgeColor, BADGES[kind].color)

  return pinOf(
    kind,
    known(options.badgeCorner, CORNERS, 'top-right'),
    color,
    finish,
  )
}

const paintOf = (
  { color }: BotijoOptions,
  traits: Traits,
  { tint }: StateSpec,
): Paint => {
  const [light, shade] = isObject(color) ? color : [color, color]
  const own: Paint = [hexOf(light, traits.color), hexOf(shade, traits.color)]

  if (!tint) return own

  const [wash, strength] = tint
  const amount = clamp(strength || 0, 0, 1)

  return [mix(own[0], wash, amount), mix(own[1], wash, amount)]
}

export const lookOf = (options: BotijoOptions, id: string): Look => {
  const state = stateOf(options)
  const traits = traitsFor(options, state)
  const finish = known(options.finish, FINISHES, 'gloss')
  const badge = badgeOf(options, state, finish)
  const shadow = Boolean(options.shadow)
  const small = typeof options.size === 'number' && options.size < SMALL

  return {
    rig: {
      id,
      figure: { ...bodyOf(options, traits), gap: traits.gap },
      traits,
      tones: tonesOf(paintOf(options, traits, state), finish),
      finish,
      badge,
      shadow,
      small,
    },
    state,
    glyph: known(state.eyes, GLYPHS, undefined),
    structure: [
      finish,
      shadow,
      small,
      badge?.kind,
      badge?.color,
      badge?.corner,
    ].join(),
    identity: [options.name, isObject(options.shape) || traits.shape].join(),
    mood: JSON.stringify(options.state ?? 'idle'),
  }
}
