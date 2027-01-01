import { TAU, blob, clamp, isSound } from '../core/geometry.ts'
import type { Point } from '../core/types.ts'
import { lookOf } from '../look.ts'
import { leapOf } from '../motion/attention.ts'
import { morph } from '../motion/form.ts'
import type { Gesture, GestureSpec } from '../motion/gestures.ts'
import { GESTURES, kicksOf } from '../motion/gestures.ts'
import { blinkAt, ease, lidAt, noise } from '../motion/life.ts'
import type { Pose } from '../motion/pose.ts'
import { SAFE_STEP, integrate, isCalm } from '../motion/springs.ts'
import type { BotijoOptions } from '../options.ts'
import type { Body } from '../render/body.ts'
import type { Pen } from '../render/eyes.ts'
import { FINISHES } from '../render/finishes.ts'
import { bodyFor, paintFrame } from '../render/frame.ts'
import { TRIM } from '../render/fuzz.ts'
import type { Attrs, Frame } from '../render/nodes.ts'
import type { Rig } from '../render/rig.ts'
import { sceneMarkup } from '../render/scene.ts'
import { mixTones } from '../render/tones.ts'
import { gleamOf, ongoing, turnsOf } from './acts.ts'
import { decalOf, grainOf, placeOf } from './decal.ts'
import { collect, patch } from './dom.ts'
import type { Shot } from './drift.ts'
import { driftOf } from './drift.ts'
import { fringeOf, tuftsOf } from './fringe.ts'
import { blinking, chaseGaze, goalOf } from './gaze.ts'
import { isInvited, targetOf } from './intent.ts'
import type { Puppet } from './posture.ts'
import { postureOf } from './posture.ts'
import { isSafari, layOut } from './safari.ts'
import { watch } from './sight.ts'
import { giveWay } from './skin.ts'
import { LONGEST_FRAME } from './stage.ts'
import { follow } from './trail.ts'

const FADE = 0.5
const GAZE_RATE = 26
const LID_RATE = 70
/** Closing the eyes less than this does not show. */
const OPEN = 0.001
const PAUSE = 2
const DEGREES = 360
const RECOIL = 0.1
const HIGH = -10
/** Nobody can tell a bot that lives this fast from one that lives faster. */
const FASTEST = 100

/** What a bot feels when it becomes someone else. */
const JOLT: GestureSpec = {
  seconds: RECOIL,
  kick: { ripple: 7, squash: -1.75 },
}

export const rigOf = ({ look, form, tones, id }: Puppet): Rig => {
  return { ...look.rig, id, tones, figure: form.figure }
}

/** The pose of a bot, with the whole turns that no spring knows of. */
const shownBy = ({ pose, acts, time }: Puppet): Pose => {
  return {
    ...pose,
    yaw: pose.yaw + turnsOf(acts, time, 'spins') * TAU,
    tilt: pose.tilt + turnsOf(acts, time, 'flips') * DEGREES,
  }
}

const shotOf = (puppet: Puppet): Shot => {
  const { look, gaze, lid, skin, trail, acts, time } = puppet

  return {
    rig: rigOf(puppet),
    pose: shownBy(puppet),
    moment: {
      gaze: blinking(gaze, lid),
      glyph: look.glyph,
      time,
      dent: skin.dent,
      gleam: gleamOf(acts, time),
      lag: trail.lag,
    },
  }
}

/** Draws a bot the way it is right now. */
export const frameOf = <Ink>(puppet: Puppet, pen: Pen<Ink>): Frame<Ink> => {
  const { rig, pose, moment } = shotOf(puppet)

  return paintFrame({ ...rig, still: true, film: true }, pose, moment, pen)
}

/** Small bots have nothing that takes long to draw. */
const hasDecals = ({ look }: Puppet): boolean => {
  return isSafari() && !look.rig.small
}

/** Safari would take its time to paint a light that is off. */
const shown = (attrs: Attrs = {}): Attrs => {
  return { ...attrs, visibility: attrs['fill-opacity'] ? 'visible' : 'hidden' }
}

/** The lights go along with the body, until it bends too much for them. */
const light = (puppet: Puppet, frame: Frame, { outline }: Body): Frame => {
  const place = puppet.decal && placeOf(puppet.decal, outline)

  if (!place) {
    const isFuzz = puppet.look.rig.finish === 'fuzz'

    puppet.decal = decalOf(outline, isFuzz ? TRIM : 0)
  }

  return {
    ...frame,
    decal: { d: puppet.decal!.path },
    lights: { transform: place ?? 'translate(0)' },
    light: shown(frame.light),
    gleam: shown(frame.gleam),
  }
}

/** What grows on the edge of a fabric moves along with it, if it can. */
const grow = (puppet: Puppet, edge: readonly Point[], slack: number): Frame => {
  const tufts = tuftsOf(puppet.look.rig, slack)

  puppet.fringe = fringeOf(puppet.fringe, edge, tufts, slack)

  return puppet.fringe.frame
}

const develop = (puppet: Puppet, slack = 0): Frame => {
  const shot = shotOf(puppet)
  const { rig, pose, moment } = shot
  const body = bodyFor(rig, pose, moment)
  const growing: Rig = {
    ...rig,
    slack,
    grow: (edge) => grow(puppet, edge, slack),
  }
  const frame = paintFrame(growing, pose, moment, blob, body)
  const { fabric, rim } = FINISHES[rig.finish]

  puppet.shot = shot

  // The lights of a fabric are many, so nobody would draw all of them again.
  return fabric || (rim && hasDecals(puppet))
    ? light(puppet, frame, body)
    : frame
}

const rebuild = (puppet: Puppet): void => {
  const frame = develop(puppet)
  const rig = {
    ...rigOf(puppet),
    grain: hasDecals(puppet) ? grainOf(puppet.svg) : undefined,
  }

  puppet.frame = frame
  puppet.svg.innerHTML = sceneMarkup(rig, frame)
  puppet.nodes = collect(puppet.svg)
}

/** How far a bot is from the way it was last drawn. */
export const changeIn = (puppet: Puppet): number => {
  return driftOf(puppet.shot!, shotOf(puppet))
}

/**
 * Draws a bot again, the way it is now. What nobody can tell is `slack` units
 * from its place can wait.
 */
export const repaint = (puppet: Puppet, slack?: number): void => {
  const { frame, nodes } = puppet

  if (!frame || !nodes) {
    rebuild(puppet)

    return
  }

  puppet.frame = develop(puppet, slack)
  patch(nodes, frame, puppet.frame)
  layOut(puppet.svg)
}

const chase = (rate: number, seconds: number): number => {
  return 1 - Math.exp(-rate * seconds)
}

const canBlink = (puppet: Puppet): boolean => {
  return isInvited(puppet) && puppet.look.state.blinks !== false
}

/** People often blink when they turn to look at something else. */
const blinkOf = (puppet: Puppet, leap: number): number => {
  const { look, time } = puppet
  const { phase } = look.rig.traits

  if (time - puppet.leapt > PAUSE && leap > noise(Math.floor(time), phase)) {
    puppet.leapt = time
  }

  return Math.max(blinkAt(time, phase), lidAt(time - puppet.leapt))
}

/** Returns whether they still have to move. */
const moveEyes = (puppet: Puppet, seconds: number, leap: number): boolean => {
  const { look, pose, time, gaze, goal, lid } = puppet
  const { eyes } = look.rig.traits
  const blink = canBlink(puppet) ? blinkOf(puppet, leap) : 0
  const next = lid + (blink - lid) * chase(LID_RATE, seconds)
  const aim = goalOf(goal, eyes, pose, time, look.glyph)

  puppet.lid = next < OPEN ? 0 : next
  puppet.goal = aim
  puppet.gaze = chaseGaze(gaze, aim.gaze, chase(GAZE_RATE, seconds))

  return (
    puppet.lid > 0 || puppet.gaze.some((eye, side) => eye !== aim.gaze[side])
  )
}

const recolor = (puppet: Puppet, seconds: number): void => {
  const { fade, look } = puppet

  if (!fade) return

  const { from } = fade
  const { tones, finish } = look.rig
  const progress = fade.progress + seconds / FADE

  if (progress < 1) {
    puppet.tones = mixTones(from, tones, ease(progress), finish)
    puppet.fade = { from, progress }

    return
  }

  puppet.tones = tones
  puppet.fade = undefined
}

const encore = (puppet: Puppet, seconds: number): void => {
  const { every } = puppet.look.state

  if (!every || !isInvited(puppet)) return

  const [gesture, period] = every
  const before = Math.floor(puppet.since / period)
  const after = Math.floor((puppet.since + seconds) / period)

  if (after > before) act(puppet, gesture)
}

const passTime = (puppet: Puppet, seconds: number): void => {
  encore(puppet, seconds)

  if (isInvited(puppet) || puppet.acts.length) puppet.time += seconds

  puppet.since += seconds
  puppet.acts = ongoing(puppet.acts, puppet.time)
}

const step = (puppet: Puppet, seconds: number): boolean => {
  const { pose, speed, form, look, pressed, attention } = puppet
  const target = targetOf(puppet)
  const leap = attention && canBlink(puppet) ? leapOf(pose, attention) : 0

  integrate(pose, speed, target, seconds, 1 + leap)

  const looking = moveEyes(puppet, seconds, leap)

  recolor(puppet, seconds)

  const morphing = morph(form, look.rig.figure, seconds)

  puppet.skin = giveWay(puppet.skin, pressed, seconds)
  passTime(puppet, seconds)
  puppet.trail = follow(
    puppet.trail,
    shownBy(puppet),
    form.figure.room,
    seconds,
  )

  return (
    isInvited(puppet) ||
    looking ||
    morphing ||
    puppet.skin.speed !== 0 ||
    puppet.acts.length > 0 ||
    puppet.fade !== undefined ||
    !isCalm(pose, speed, target)
  )
}

const paceOf = ({ speed = 1 }: BotijoOptions): number => {
  const pace = clamp(speed, 0, FASTEST)

  return pace >= 0 ? pace : 1
}

/** Moves a bot forward in time. Returns `false` once it has nothing to do. */
export const advance = (puppet: Puppet, elapsed: number): boolean => {
  const seconds = elapsed * paceOf(puppet.options)
  // Springs go through its own time, which may be a lot faster than ours.
  const count = Math.ceil(
    Math.max(1, elapsed / LONGEST_FRAME, seconds / SAFE_STEP),
  )
  let busy = false

  for (let index = 0; index < count; index++) {
    busy = step(puppet, seconds / count)
  }

  return busy
}

/** Takes a bot straight to the still drawing of its state. */
export const snap = (puppet: Puppet): void => {
  watch(puppet)
  Object.assign(puppet, postureOf(puppet))

  if (changeIn(puppet)) repaint(puppet)
}

/** A bot that is drawn already stays as it is until it has to change. */
export const createPuppet = (
  svg: Element,
  options: BotijoOptions,
  id: string,
  isDrawn = false,
): Puppet => {
  const attention = undefined
  const puppet: Puppet = {
    ...postureOf({ look: lookOf(options, id), options, attention }),
    svg,
    id,
    options,
    hovered: false,
    pressed: undefined,
    target: null,
    attention,
    shot: undefined,
    frame: undefined,
    nodes: undefined,
    decal: undefined,
    fringe: undefined,
  }

  if (isDrawn) puppet.shot = shotOf(puppet)
  else rebuild(puppet)

  return puppet
}

/** Kicks never add up, however fast they come: the body would fly apart. */
const push = (puppet: Puppet, spec: GestureSpec): void => {
  const { acts, pose, speed, time } = puppet

  if (!(spec.seconds > 0 && isSound(spec.seconds))) return

  const before = acts.find((current) => current.spec === spec)
  const recent = before && time - before.start < RECOIL

  if (recent || (before && (spec.spins || spec.flips))) return

  for (const [channel, value] of kicksOf(spec)) {
    if (!isSound(value)) continue
    if (channel !== 'y' || pose.y > HIGH) speed[channel] = value
  }

  puppet.acts = [
    ...acts.filter((current) => current !== before),
    { spec, start: time },
  ]
}

export const act = (puppet: Puppet, gesture: Gesture | GestureSpec): void => {
  const spec = typeof gesture === 'string' ? GESTURES[gesture] : gesture

  if (spec) push(puppet, spec)
}

/** Only a whole turn puts the pattern on a fabric back where it was. */
const unroll = ({ look, pose }: Puppet): void => {
  const { figure, finish } = look.rig
  const lap = FINISHES[finish].fabric ? TAU : TAU / figure.sides

  pose.roll -= Math.round(pose.roll / lap) * lap
}

/** Gives a bot new options. It finds its own way to the new look. */
export const direct = (puppet: Puppet, options: BotijoOptions): void => {
  const previous = puppet.look
  const look = lookOf(options, puppet.id)

  puppet.options = options
  puppet.look = look
  puppet.goal = undefined

  if (look.rig.tones.paint.join() !== previous.rig.tones.paint.join()) {
    puppet.fade = { from: puppet.tones, progress: 0 }
  }

  if (look.identity !== previous.identity) push(puppet, JOLT)
  if (look.structure !== previous.structure) {
    if (puppet.fade) recolor(puppet, 0)
    else puppet.tones = look.rig.tones

    rebuild(puppet)
  }

  if (look.mood === previous.mood) return

  puppet.since = 0
  unroll(puppet)

  if (look.state.enter) act(puppet, look.state.enter)
}
