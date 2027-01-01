import type { Point } from '../../src/core/types.ts'
import { gleamOf, turnsOf } from '../../src/engine/acts.ts'
import { blinking } from '../../src/engine/gaze.ts'
import type { Puppet } from '../../src/engine/posture.ts'
import { act, advance, createPuppet, direct } from '../../src/engine/puppet.ts'
import type { Gesture } from '../../src/index.ts'
import { attentionOf } from '../../src/motion/attention.ts'
import { CHANNELS } from '../../src/motion/pose.ts'
import type { Case } from './cases.ts'

/** Something that happens to a bot before one of its frames. */
interface Event {
  readonly at: number
  readonly update?: Case
  readonly play?: Gesture
  /** From the corner of the drawing, in pixels. */
  readonly lookAt?: Point | null
  readonly pointer?: Point | null
  readonly press?: boolean
}

interface Life {
  readonly options: Case
  readonly fps: number
  readonly frames: number
  readonly events: readonly Event[]
}

const lives: readonly Life[] = [
  { options: { name: 'ada' }, fps: 60, frames: 600, events: [] },
  {
    options: { name: 'kiko', state: 'thinking' },
    fps: 60,
    frames: 420,
    events: [
      { at: 60, update: { name: 'kiko', state: 'success' } },
      { at: 200, update: { name: 'kiko', state: 'love', color: 'grape' } },
      { at: 300, update: { name: 'kiko', state: 'angry', color: 'grape' } },
    ],
  },
  {
    options: { name: 'grace', state: 'working', shape: 'hexagon' },
    fps: 30,
    frames: 260,
    events: [
      { at: 70, update: { name: 'grace', state: 'idle', shape: 'star' } },
      { at: 130, update: { name: 'linus', state: 'dizzy', finish: 'plush' } },
      { at: 200, update: { name: 'linus', state: 'idle', finish: 'pearl' } },
    ],
  },
  {
    options: { name: 'ada', state: 'waiting', speed: 1.7 },
    fps: 25,
    frames: 200,
    events: (
      [
        'hop',
        'nod',
        'shake',
        'wink',
        'spin',
        'flip',
        'pop',
        'gasp',
        'sigh',
        'spin',
        'spin',
        'hop',
        'hop',
      ] as const
    ).map((play, index) => ({
      at: 4 + index * 13 - (index > 10 ? 12 : 0),
      play,
    })),
  },
  {
    options: { name: 'marta', interactive: true, follow: true, size: 120 },
    fps: 60,
    frames: 400,
    events: [
      { at: 10, pointer: [300, 80] },
      { at: 80, pointer: [90, 30] },
      { at: 110, press: true },
      { at: 160, press: false },
      { at: 220, lookAt: [-400, 200] },
      { at: 300, lookAt: null, pointer: null },
    ],
  },
  {
    options: { name: 'zoë', animate: 'hover', size: 80 },
    fps: 60,
    frames: 300,
    events: [
      { at: 20, pointer: [40, 40] },
      { at: 120, pointer: [400, 40] },
      { at: 200, play: 'hop' },
    ],
  },
  {
    options: { name: 'kiko', state: 'speaking', level: 0.5, badge: 'info' },
    fps: 50,
    frames: 150,
    events: [
      { at: 60, update: { name: 'kiko', state: 'listening', level: 1 } },
    ],
  },
]

const TURN = Math.PI * 2
const EVERY = 5

const sampleOf = (puppet: Puppet) => {
  const { pose, acts, time, tones, form, skin, trail, lid, gaze } = puppet
  const shown = {
    ...pose,
    yaw: pose.yaw + turnsOf(acts, time, 'spins') * TURN,
    tilt: pose.tilt + turnsOf(acts, time, 'flips') * 360,
  }
  const { radii, room, gap } = form.figure

  return {
    time,
    pose: CHANNELS.map((channel) => shown[channel]),
    eyes: blinking(gaze, lid).map((eye) => [eye[1], eye[9], eye[17], eye[25]]),
    body: [radii[0], radii[20], radii[40], radii[60], room, gap],
    dent: [skin.dent.angle, skin.dent.depth],
    lag: trail.lag,
    gleam: gleamOf(acts, time),
    base: tones.base,
    ink: tones.ink,
  }
}

const isInside = ([x, y]: Point, size: number): boolean => {
  return Math.min(x, y) >= 0 && Math.max(x, y) <= size
}

/** Nobody draws it. It only has to be there when the bot changes a lot. */
const canvas = () => {
  return { innerHTML: '', querySelectorAll: () => [] } as unknown as Element
}

const live = ({ options, fps, frames, events }: Life) => {
  const puppet = createPuppet(canvas(), options as never, 'b', true)
  const samples: (ReturnType<typeof sampleOf> & { busy: boolean })[] = []
  let target: Point | null = null
  let pointer: Point | null = null

  const attend = (): void => {
    const { size = 64, follow } = puppet.options
    const side = Number(size)
    const follows = follow && puppet.look.state.follows !== false
    const spot = target ?? (follows ? pointer : null)

    puppet.attention = spot
      ? attentionOf(side, spot[0] - side / 2, spot[1] - side / 2)
      : undefined
  }

  for (let frame = 0; frame < frames; frame++) {
    for (const event of events) {
      if (event.at !== frame) continue

      const side = Number(puppet.options.size ?? 64)

      if (event.update) direct(puppet, event.update as never)
      if (event.play) act(puppet, event.play)
      if (event.lookAt !== undefined) target = event.lookAt
      if (event.pointer !== undefined) {
        pointer = event.pointer
        puppet.hovered = pointer !== null && isInside(pointer, side)
      }
      if (event.press !== undefined) {
        puppet.pressed =
          event.press && pointer
            ? Math.atan2(pointer[1] - side / 2, pointer[0] - side / 2)
            : undefined

        if (!event.press) act(puppet, 'hop')
      }
    }

    attend()

    const busy = advance(puppet, 1 / fps)

    if (frame % EVERY === 0) samples.push({ ...sampleOf(puppet), busy })
  }

  return { options, fps, frames, events, every: EVERY, samples }
}

export const livesOf = () => lives.map(live)
