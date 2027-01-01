import type { BotijoOptions, Gesture } from 'botijo'
import { botijoUrl } from 'botijo/server'
import type { Point } from '../../../src/core/types.ts'
import wasm from './botijo.wasm?url'

/** What `rust/page` has to offer. `npm run rust:page` builds it. */
export interface Engine extends WebAssembly.Exports {
  readonly memory: WebAssembly.Memory
  readonly room: (length: number) => number
  readonly create: (size: number) => number
  readonly destroy: (bot: number) => void
  readonly update: (bot: number, size: number) => void
  readonly play: (bot: number) => void
  readonly advance: (bot: number, seconds: number) => void
  readonly look_at: (bot: number, x: number, y: number) => void
  readonly look_away: (bot: number) => void
  readonly cells: (
    bot: number,
    columns: number,
    rows: number,
    blocks: number,
    ground: number,
  ) => number
  readonly pixels: (bot: number, width: number) => number
  readonly side: () => number
}

/** The dots of a character, across and down, in the order of `Blocks::ALL`. */
export const DOTS = {
  half: [1, 2],
  quadrant: [2, 2],
  sextant: [2, 3],
  octant: [2, 4],
} as const

/** What a terminal draws with, and the colour behind it, such as `#17171b`. */
export interface Terminal {
  readonly blocks: keyof typeof DOTS
  readonly ground: string
}

export interface RustBot {
  readonly update: (options: BotijoOptions) => void
  readonly play: (gesture: Gesture) => void
  readonly advance: (seconds: number) => void
  /** From its corner, in widths of it. */
  readonly lookAt: (spot: Point | undefined) => void
  /** Draws it in a terminal. Each pixel is a dot of its characters. */
  readonly print: (canvas: HTMLCanvasElement, terminal: Terminal) => void
  /** Draws it in an app, that many pixels wide and with `ROOM` around it. */
  readonly paint: (canvas: HTMLCanvasElement, width: number) => void
  readonly destroy: () => void
}

/** What there is around a bot made of pixels, in widths of it. */
export const ROOM = 0.3

const KINDS = Object.keys(DOTS)
const CHANNELS = 4
/** As large as it can look, so that it keeps all its details. */
const SIZE = 400

let engine: Promise<Engine> | undefined

const load = async (): Promise<Engine> => {
  try {
    const { instance } = await WebAssembly.instantiateStreaming(fetch(wasm))

    return instance.exports as Engine
  } catch (error) {
    // The next one to need it may have a better connection.
    engine = undefined
    throw error
  }
}

/** It only comes when somebody needs it, and then there is one for everybody. */
export const loadEngine = (): Promise<Engine> => (engine ??= load())

const show = (
  { memory }: Engine,
  start: number,
  canvas: HTMLCanvasElement,
): void => {
  const { width, height } = canvas
  const length = width * height * CHANNELS
  const pixels = new Uint8ClampedArray(memory.buffer, start, length)

  canvas
    .getContext('2d')!
    .putImageData(new ImageData(pixels, width, height), 0, 0)
}

/** A bot that lives in Rust. */
export const createRustBot = (
  rust: Engine,
  options: BotijoOptions,
): RustBot => {
  const say = (text: string): void => {
    const bytes = new TextEncoder().encode(text)
    // To make room, the memory may have to go somewhere else.
    const start = rust.room(bytes.length)

    new Uint8Array(rust.memory.buffer, start, bytes.length).set(bytes)
  }

  say(botijoUrl('', options))

  const bot = rust.create(SIZE)

  return {
    update: (next) => {
      say(botijoUrl('', next))
      rust.update(bot, SIZE)
    },
    play: (gesture) => {
      say(gesture)
      rust.play(bot)
    },
    advance: (seconds) => rust.advance(bot, seconds),
    lookAt: (spot) => {
      if (spot) rust.look_at(bot, spot[0] * SIZE, spot[1] * SIZE)
      else rust.look_away(bot)
    },
    print: (canvas, { blocks, ground }) => {
      const [across, down] = DOTS[blocks]
      const start = rust.cells(
        bot,
        canvas.width / across,
        canvas.height / down,
        KINDS.indexOf(blocks),
        parseInt(ground.slice(1), 16),
      )

      show(rust, start, canvas)
    },
    paint: (canvas, width) => {
      const start = rust.pixels(bot, width)
      const side = rust.side()

      // A canvas loses what it has when it changes, even if it is to the same.
      if (canvas.width !== side) {
        canvas.width = side
        canvas.height = side
      }

      show(rust, start, canvas)
    },
    destroy: () => rust.destroy(bot),
  }
}
