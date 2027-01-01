import type { Gesture, GestureSpec } from '../motion/gestures.ts'
import type { BotijoOptions, Target } from '../options.ts'
import { isInvited, isStill } from './intent.ts'
import type { Puppet } from './posture.ts'
import {
  act,
  advance,
  changeIn,
  createPuppet,
  direct,
  repaint,
  snap,
} from './puppet.ts'
import { watch } from './sight.ts'
import type { Performer } from './stage.ts'
import { enter, isMoving, leave, rest, wake } from './stage.ts'

/**
 * The bot's `<svg>`, with a `play` method on it, the way a `<video>` has one.
 */
export interface BotijoElement extends SVGSVGElement {
  /** Perform a one-off gesture on top of the current state. */
  play: (gesture: Gesture | GestureSpec) => void
  /**
   * Look at a point of the window or at an element from now on. `null` lets
   * go, and the bot goes back to what its options say. If it does not move,
   * call it again when its target does.
   */
  lookAt: (target: Target | null) => void
}

export interface Animation {
  readonly update: (options: BotijoOptions) => void
  readonly stop: () => void
}

const HEAD_START = 0.1
/** Nobody can tell that a bot is this many pixels from where it should be. */
const UNSEEN = 0.2
/** How wide a bot may be, for as long as nobody has measured it. */
const LARGE = 800
const CANVAS = 100

let instances = 0
let realm = ''

const uniqueId = (): string => {
  realm ||= Math.random().toString(36).slice(2, 7)

  return `b${realm}${(instances++).toString(36)}`
}

const isSame = (before: BotijoOptions, after: BotijoOptions): boolean => {
  const keys = Object.keys({ ...before, ...after })

  return keys.every((key) => {
    return Object.is(
      before[key as keyof BotijoOptions],
      after[key as keyof BotijoOptions],
    )
  })
}

const angleTo = (svg: Element, event: PointerEvent): number => {
  const { left, top, width, height } = svg.getBoundingClientRect()

  return Math.atan2(
    event.clientY - top - height / 2,
    event.clientX - left - width / 2,
  )
}

/**
 * Brings an `<svg>` to life. If it `isDrawn`, it has the still drawing of its
 * options, with ids of its own. Then nothing is worked out until it has to
 * change.
 */
export const animateBotijo = (
  svg: SVGSVGElement,
  options: BotijoOptions,
  isDrawn = false,
): Animation => {
  let puppet: Puppet | undefined
  let visible: boolean | undefined
  let busy = true
  /** The least that has to move for a new drawing to be worth it. */
  let least = 0

  const rouse = (): Puppet => {
    puppet ??= createPuppet(svg, options, uniqueId(), isDrawn)

    return puppet
  }

  /** Draws the bot at once when no frame is going to do it. */
  const hold = (): void => {
    if (visible === false || isInvited(rouse()) || isMoving(performer)) return

    snap(rouse())
  }

  const performer: Performer = {
    element: svg,
    measure: () => {
      if (puppet) watch(puppet)
    },
    step: (seconds) => {
      if (!puppet) return Infinity

      busy = advance(puppet, seconds)

      return busy ? changeIn(puppet) / least : Infinity
    },
    draw: () => {
      if (puppet) repaint(puppet, least)
      else rouse()

      if (!busy) rest(performer)
    },
    reveal: (shown, width) => {
      visible = shown
      least = (UNSEEN * CANVAS) / (width || LARGE)
      performer.refresh()
    },
    refresh: () => {
      if (visible && isInvited(puppet ?? { options, hovered: false })) {
        wake(performer)

        return
      }

      rest(performer)
      if (puppet) hold()
    },
  }

  const play: BotijoElement['play'] = (gesture) => {
    if (visible === false || isStill({ options })) return

    act(rouse(), gesture)

    if (visible) wake(performer)
    else {
      advance(rouse(), HEAD_START)
      repaint(rouse())
    }
  }

  const lookAt: BotijoElement['lookAt'] = (target) => {
    rouse().target = target
    hold()
  }

  const handlePointer = (event: PointerEvent): void => {
    const { type } = event
    const bot = rouse()
    const released = type === 'pointerup' && bot.pressed !== undefined

    bot.hovered = type !== 'pointerleave' && type !== 'pointercancel'
    bot.pressed =
      type === 'pointerdown' && options.interactive
        ? angleTo(svg, event)
        : undefined

    if (!visible || isStill(bot)) return
    if (released) act(bot, 'hop')

    wake(performer)
  }

  const events = [
    'pointerenter',
    'pointerleave',
    'pointerdown',
    'pointerup',
    'pointercancel',
  ] as const

  for (const type of events) svg.addEventListener(type, handlePointer)

  Object.assign(svg, { play, lookAt })
  if (!isDrawn) rouse()
  enter(performer)

  if (options.lookAt) hold()

  return {
    update: (next) => {
      if (isSame(options, next)) return

      const bot = rouse()
      const isGlance = isSame({ ...options, lookAt: next.lookAt }, next)

      options = next

      if (isGlance) {
        bot.options = next
        hold()

        return
      }

      direct(bot, next)

      if (visible && !isStill(bot)) wake(performer)
      else {
        rest(performer)
        snap(bot)
      }
    },
    stop: () => {
      leave(performer)

      for (const type of events) svg.removeEventListener(type, handlePointer)
    },
  }
}
