import type { State } from 'botijo'
import type { Point } from '../../../src/core/types.ts'
import { pointer } from '../../../src/engine/stage.ts'
import type { Engine, RustBot, Terminal } from './bot.ts'
import { createRustBot } from './bot.ts'
import { follow, isInside, live, middleOf } from './live.ts'

/** A window where a bot can be, and what it does there. */
export interface Room {
  readonly state: State
  /** An app that is not in a terminal shows it with real pixels. */
  readonly terminal?: Terminal
}

interface Plan {
  readonly rust: Engine
  /** Where the windows are. Each of them has a canvas in a box of its own. */
  readonly stage: HTMLElement
  readonly rooms: readonly Room[]
  readonly name: string
  readonly onMove: (room: number) => void
}

export interface Visit {
  readonly rename: (name: string) => void
  /** Makes it go to a window, where it stays for longer. There, it spins. */
  readonly call: (room: number) => void
  readonly stop: () => void
}

interface Place {
  readonly room: Room
  readonly canvas: HTMLCanvasElement
  /** The middle of the bot when it is there. */
  readonly spot: Point
  /** What there is to see of its window. */
  readonly view: DOMRect
}

/** How long it takes from one window to another, and how long it stays. */
const LEAP = 0.52
const STAY = 3.1
const CALLED = 7.5
/** How high it jumps, in widths of it or as a share of how far it goes. */
const HIGH = 0.42
const HIGHER = 0.18
/** How far from its middle it can be seen, in widths of it. */
const REACH = 0.75

/** What a picture can take to paint, in milliseconds, and how many times. */
const SPARE = 4
const PATIENCE = 3
/** Nobody can tell more pixels than these, and with fewer it looks blurred. */
const SHARPEST = 2
const COARSEST = 0.5
const COARSER = 0.7

const densityOf = (): number => Math.min(devicePixelRatio, SHARPEST)

/** Paints as sharp as the screen is, unless the page would have to wait. */
const createBrush = (bot: RustBot): RustBot['paint'] => {
  let sharpness = 1
  let late = 0

  return (canvas, width) => {
    const start = performance.now()

    bot.paint(canvas, Math.round(width * densityOf() * sharpness))
    late = performance.now() - start > SPARE ? late + 1 : 0

    if (late < PATIENCE || sharpness < COARSEST) return

    late = 0
    sharpness *= COARSER
  }
}

const arc = (from: Point, to: Point, share: number, size: number): Point => {
  const [x, y] = [to[0] - from[0], to[1] - from[1]]
  const height = Math.max(size * HIGH, Math.hypot(x, y) * HIGHER)

  return [
    from[0] + x * share,
    from[1] + y * share - 4 * height * share * (1 - share),
  ]
}

const isSeen = ({ top, bottom }: DOMRect): boolean => {
  return bottom > 0 && top < innerHeight
}

/** The next window where somebody would see it, if there is any. */
const nextOf = (places: readonly Place[], at: number): number => {
  const order = places.map((_, index) => (at + index + 1) % places.length)
  const isGood = (index: number): boolean => {
    const [, y] = places[index]!.spot

    return y > 0 && y < innerHeight
  }

  return order.find(isGood) ?? at
}

/**
 * Makes a bot go from window to window. Each one draws it in its own way, and only
 * what is inside of it, so the bot changes as it crosses from one to the next. It
 * goes along with who scrolls, and it looks at who comes near.
 */
export const visit = ({ rust, stage, rooms, name, onMove }: Plan): Visit => {
  const canvases = [...stage.querySelectorAll('canvas')]
  const [{ state }] = rooms as readonly [Room]
  const bot = createRustBot(rust, { name, state, animate: true })
  const paint = createBrush(bot)
  let places: readonly Place[] = []
  let around = new DOMRect()
  let size = 0
  let spot: Point = [0, 0]
  let called = name
  let from = 0
  let at = 0
  let goal = 0
  let since = LEAP
  let stay = STAY
  let frame = 0
  let waiting = 0

  const tell = (): void => {
    bot.update({ name: called, state: rooms[at]!.state, animate: true })
  }

  const leap = (): void => {
    from = at
    at = goal
    since = 0
    tell()
    bot.play('hop')
    onMove(at)
  }

  const draw = ({ room, canvas, spot: home, view }: Place): void => {
    const { style } = canvas
    const wasOut = style.visibility === 'hidden'
    const isIn = isInside(view, spot, size * REACH)

    style.visibility = isIn ? '' : 'hidden'

    if (!isIn || !isSeen(view)) return

    style.transform = `translate(${spot[0] - home[0]}px, ${spot[1] - home[1]}px)`

    if (!room.terminal) paint(canvas, size)
    // A terminal goes at half the pace, which leaves some time for the rest.
    else if (wasOut || frame % 2) bot.print(canvas, room.terminal)
  }

  const leave = live(stage, {
    measure: () => {
      around = stage.getBoundingClientRect()
      places = canvases.map((canvas, index) => {
        const home = canvas.parentElement!
        const box = home.getBoundingClientRect()

        size = box.width

        return {
          room: rooms[index]!,
          canvas,
          spot: middleOf(box),
          view: home.parentElement!.getBoundingClientRect(),
        }
      })
    },
    step: (seconds) => {
      since += seconds

      // Nobody is calling it, so it goes wherever it likes.
      if (goal === at && (since > stay || !isSeen(places[at]!.view))) {
        goal = nextOf(places, at)
        stay = STAY
      }

      if (since >= LEAP && goal !== at) leap()

      const share = Math.min(1, since / LEAP)

      spot = arc(places[from]!.spot, places[at]!.spot, share, size)

      if (isInside(around, [pointer.x, pointer.y])) follow(bot, spot, size)
      else bot.lookAt(undefined)

      bot.advance(seconds)

      // The longer it waits to be drawn, the sooner its turn comes.
      return ++waiting
    },
    draw: () => {
      waiting = 0
      frame++

      for (const place of places) draw(place)
    },
  })

  onMove(at)

  return {
    rename: (next) => {
      called = next
      tell()
    },
    call: (room) => {
      if (room === at) bot.play('spin')

      goal = room
      stay = CALLED
      since = Math.min(since, LEAP)
    },
    stop: () => {
      leave()
      bot.destroy()

      for (const { style } of canvases) {
        style.visibility = ''
        style.transform = ''
      }
    },
  }
}

/** Leaves a picture of it in each window, for who prefers that nothing moves. */
export const portray = ({ rust, stage, rooms, name }: Plan): Visit => {
  const canvases = [...stage.querySelectorAll('canvas')]
  const bot = createRustBot(rust, { name })

  const rename = (next: string): void => {
    for (const [index, canvas] of canvases.entries()) {
      const { state, terminal } = rooms[index]!
      const { width } = canvas.parentElement!.getBoundingClientRect()

      bot.update({ name: next, state })

      if (terminal) bot.print(canvas, terminal)
      else bot.paint(canvas, Math.round(width * densityOf()))
    }
  }

  rename(name)

  return { rename, call: () => undefined, stop: bot.destroy }
}
