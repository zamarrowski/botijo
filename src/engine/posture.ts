import { sound } from '../core/geometry.ts'
import type { Point } from '../core/types.ts'
import type { Look } from '../look.ts'
import type { Form } from '../motion/form.ts'
import { formOf } from '../motion/form.ts'
import type { Pose } from '../motion/pose.ts'
import { motionless } from '../motion/springs.ts'
import type { BotijoOptions, Target } from '../options.ts'
import type { Gaze } from '../render/eyes.ts'
import { gazeOf } from '../render/eyes.ts'
import type { Frame } from '../render/nodes.ts'
import type { Tones } from '../render/tones.ts'
import { levelOf, stillPose } from '../still.ts'
import type { Act } from './acts.ts'
import type { Decal } from './decal.ts'
import type { Nodes } from './dom.ts'
import type { Shot } from './drift.ts'
import type { Fringe } from './fringe.ts'
import type { Goal } from './gaze.ts'
import type { Skin } from './skin.ts'
import { SMOOTH } from './skin.ts'
import type { Trail } from './trail.ts'
import { settle } from './trail.ts'

interface Fade {
  readonly from: Tones
  readonly progress: number
}

/** Everything that moves in a bot, and how fast it does. */
export interface Posture {
  look: Look
  pose: Pose
  speed: Pose
  form: Form
  gaze: Gaze
  goal: Goal | undefined
  lid: number
  /** Second of its life when its eyes last leapt to look elsewhere. */
  leapt: number
  skin: Skin
  trail: Trail
  tones: Tones
  fade: Fade | undefined
  acts: readonly Act[]
  /** Seconds the bot has been alive. */
  time: number
  /** Seconds since the state began. */
  since: number
}

export interface Puppet extends Posture {
  readonly svg: Element
  readonly id: string
  options: BotijoOptions
  hovered: boolean
  /** Direction the bot is being pressed from. */
  pressed: number | undefined
  /** What `lookAt` was last called with. It goes before the option. */
  target: Target | null
  /** Where the bot looks, from -1 to 1. */
  attention: Point | undefined
  /** What it was last drawn from. */
  shot: Shot | undefined
  /** The drawing. There is none while it shows the one that it was given. */
  frame: Frame | undefined
  nodes: Nodes | undefined
  /** Where lights are drawn apart, the last ones that were. */
  decal: Decal | undefined
  /** The last hair that grew on its edge, if it has any. */
  fringe: Fringe | undefined
}

/** The posture of the still drawing, where all movement starts. */
export const postureOf = ({
  look,
  options,
  attention,
}: Pick<Puppet, 'look' | 'options' | 'attention'>): Posture => {
  const pose = stillPose(look, levelOf(options), attention)
  const time = sound(look.state.still)

  return {
    look,
    pose,
    speed: motionless(),
    form: formOf(look.rig.figure),
    gaze: gazeOf(look.rig.traits.eyes, pose, time, look.glyph),
    goal: undefined,
    lid: 0,
    leapt: -Infinity,
    skin: SMOOTH,
    trail: settle(pose, look.rig.figure.room),
    tones: look.rig.tones,
    fade: undefined,
    acts: [],
    time,
    since: 0,
  }
}
