import { coated } from '../core/color.ts'
import { TAU, round } from '../core/geometry.ts'
import { middleOf } from '../core/matrix.ts'
import type { Point } from '../core/types.ts'
import type { Pose } from '../motion/pose.ts'
import type { Body } from './body.ts'
import { looped, yarnFrame } from './crochet.ts'
import type { Pen } from './eyes.ts'
import { COAT, GRIP, evenly, fabricOf, slideOf } from './fur.ts'
import { RINGS, fuzzEdge } from './fuzz.ts'
import type { Frame } from './nodes.ts'
import { translate } from './nodes.ts'
import type { Rig } from './rig.ts'

/** How much of the way of the face the felt goes along with it. */
const FELT_GRIP = 0.5
/** How much darker the skin is than the hair that grows on it. */
const SHADE = 0.25

/** The fabric turns and stretches with its body, and slides with the face. */
export const fabricFrame = <Ink>(
  rig: Rig,
  body: Body,
  pose: Pose,
  lag: Point,
  pen: Pen<Ink>,
): Frame<Ink> => {
  const { figure, tones, finish, still, film, grow } = rig
  const { face, room, radii } = figure
  const { lit, base, deep, dark, rim } = tones
  const cos = Math.cos(pose.roll)
  const sin = Math.sin(pose.roll)
  const [right, down] = slideOf(pose, room)

  /** The face stays upright, however much the body rolls under it. */
  const upright = (x: number, y: number): Point => {
    return [x * cos + y * sin, y * cos - x * sin]
  }

  const shift = upright(right * GRIP, down * GRIP)
  const knit = finish === 'crochet'
  const isFuzz = finish === 'fuzz'
  // In a film the edge gives the way, and it would not go along with the body.
  const tufts = knit
    ? looped(evenly(body.outline, radii, film ? [0, 0] : shift, 0))
    : evenly(body.outline, radii, shift)
  // Fluff grows all the same everywhere, so it can cover a lopsided shape.
  const middle = isFuzz ? middleOf(tufts) : body.middle
  const rotate = `rotate(${round((body.turn * 360) / TAU)})`
  const frame: Frame<Ink> = {
    fabric: fabricOf(body.outline),
    hide: {},
    pelt: {
      transform: [
        translate(...middle),
        `scale(${body.stretch.map(round).join(' ')})`,
        rotate,
      ].join(' '),
    },
    shade: { fill: dark, stroke: dark },
  }

  if (knit) {
    const { middle: at, stretch, turn } = body
    const back = [
      'scale(10)',
      `rotate(${round((turn * -360) / TAU)})`,
      // A bot that pops comes out of nothing, which has no way back.
      `scale(${stretch.map((value) => (1 / (value || 1)).toFixed(3)).join(' ')})`,
      translate(-at[0], -at[1]),
    ]

    return {
      ...frame,
      ...(yarnFrame(rig, pose) as Frame<Ink>),
      skin: { d: pen(tufts) },
      ...(!still && { dye: { gradientTransform: back.join(' ') } }),
      ground: { fill: dark },
      shine: { stroke: rim },
    }
  }

  const [across, along] = isFuzz ? [0, 0] : face

  for (const [index, { grip }] of (isFuzz ? RINGS : COAT).entries()) {
    const at = upright((across + right) * grip, (along + down) * grip)

    frame[`coat${index}`] = { transform: translate(...at) }
  }

  const edge = isFuzz ? fuzzEdge(tufts) : tufts

  // Some browsers draw a stray marker where a closed path ends.
  Object.assign(frame, grow ? grow(edge) : { skin: { d: pen(edge, '') } })

  if (isFuzz) {
    return {
      ...frame,
      // It never stretches, so that browsers only have to draw it once.
      felt: {
        transform: [
          translate(
            middle[0] + right * FELT_GRIP,
            middle[1] + down * FELT_GRIP,
          ),
          rotate,
        ].join(' '),
      },
      shine: { stroke: rim },
    }
  }

  const shaded = (tone: string): Frame[string] => {
    return { 'stop-color': coated(tone, dark, SHADE) }
  }

  return {
    ...frame,
    lit: shaded(lit),
    base: shaded(base),
    deep: shaded(deep),
    wisps: { transform: translate(...lag) },
    shine: { stroke: lit },
  }
}
