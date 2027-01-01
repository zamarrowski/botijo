import { beforeEach, expect, test, vi } from 'vitest'
import type { Engine, RustBot } from '../../../site/src/rust/bot.ts'
import {
  createRustBot,
  DOTS,
  loadEngine,
  ROOM,
} from '../../../site/src/rust/bot.ts'
import {
  fakeCanvases,
  findAll,
  isDark,
  isSolid,
  pictureOf,
  pixelAt,
} from './engine.ts'

const GROUND = '#17171b'
const [COLUMNS, ROWS] = [24, 12]

let engine: Engine

const canvasOf = (width = 1, height = 1): HTMLCanvasElement => {
  return Object.assign(document.createElement('canvas'), { width, height })
}

const painted = (bot: RustBot) => {
  const canvas = canvasOf()

  bot.paint(canvas, 120)

  return pictureOf(canvas)
}

const sum = ([red, green, blue]: ReturnType<typeof pixelAt>): number => {
  return red + green + blue
}

const live = (bot: RustBot, seconds: number): void => {
  for (let time = 0; time < seconds; time += 1 / 60) bot.advance(1 / 60)
}

beforeEach(async () => {
  fakeCanvases()
  engine = await loadEngine()
})

test('Should bring the engine once, and try again if it does not arrive', async () => {
  vi.resetModules()
  const fresh = await import('../../../site/src/rust/bot.ts')

  vi.mocked(fetch).mockClear().mockRejectedValueOnce(new TypeError('Offline'))

  await expect(fresh.loadEngine()).rejects.toThrow('Offline')
  const both = await Promise.all([fresh.loadEngine(), fresh.loadEngine()])

  expect(both[0]).toBe(both[1])
  expect(fetch).toHaveBeenCalledTimes(2)
})

test.each(Object.keys(DOTS) as (keyof typeof DOTS)[])(
  'Should fill a terminal with %s and leave alone what is around',
  (blocks) => {
    const [across, down] = DOTS[blocks]
    const canvas = canvasOf(COLUMNS * across, ROWS * down)

    createRustBot(engine, { name: 'ada' }).print(canvas, {
      blocks,
      ground: GROUND,
    })

    const picture = pictureOf(canvas)
    const { share, x, y } = findAll(picture, isSolid)
    const corners = [0, canvas.width - 1].flatMap((column) =>
      [0, canvas.height - 1].map((row) => pixelAt(picture, column, row)[3]),
    )

    expect([picture.width, picture.height]).toEqual([
      canvas.width,
      canvas.height,
    ])
    expect(corners).toEqual([0, 0, 0, 0])
    expect(share).toBeGreaterThan(0.45)
    expect(share).toBeLessThan(0.8)
    expect(x / canvas.width).toBeCloseTo(0.5, 1)
    expect(y / canvas.height).toBeCloseTo(0.5, 1)
  },
)

test('Should blend its edges with the colour of the terminal', () => {
  const bot = createRustBot(engine, { name: 'ada' })
  const [dark, light] = ['#000000', '#ffffff'].map((ground) => {
    const canvas = canvasOf(COLUMNS, ROWS * 2)

    bot.print(canvas, { blocks: 'half', ground })

    return pictureOf(canvas)
  })
  const rows = Array.from({ length: ROWS * 2 }, (_, row) => row)
  const edge = rows.find((row) => pixelAt(dark!, COLUMNS / 2, row)[3])!

  expect(sum(pixelAt(light!, COLUMNS / 2, edge))).toBeGreaterThan(
    sum(pixelAt(dark!, COLUMNS / 2, edge)),
  )
  expect(pixelAt(light!, COLUMNS / 2, ROWS)).toEqual(
    pixelAt(dark!, COLUMNS / 2, ROWS),
  )
})

test('Should paint as sharp as asked, with room around to jump', () => {
  const bot = createRustBot(engine, { name: 'ada' })
  const canvas = canvasOf()

  bot.paint(canvas, 100)
  expect([canvas.width, canvas.height]).toEqual([
    100 * (1 + 2 * ROOM),
    100 * (1 + 2 * ROOM),
  ])
  expect(findAll(pictureOf(canvas), isSolid).share).toBeGreaterThan(0.15)

  const resize = vi.spyOn(canvas, 'width', 'set')

  bot.paint(canvas, 100)
  expect(resize).not.toHaveBeenCalled()
  bot.paint(canvas, 50)
  expect(resize).toHaveBeenCalledWith(80)
})

test('Should only move if it is asked to', () => {
  const still = createRustBot(engine, { name: 'ada' })
  const moving = createRustBot(engine, { name: 'ada', animate: true })
  const before = [still, moving].map(painted)

  live(still, 0.5)
  live(moving, 0.5)

  expect(painted(still)).toEqual(before[0])
  expect(painted(moving)).not.toEqual(before[1])
})

test('Should look where it is told, and then wherever it likes', () => {
  const bot = createRustBot(engine, { name: 'ada', state: 'working' })
  const eyes = (): number => findAll(painted(bot), isDark).x
  const resting = eyes()

  bot.lookAt([3, 0.5])
  const right = eyes()

  bot.lookAt([-2, 0.5])
  const left = eyes()

  expect(right).toBeGreaterThan(resting)
  expect(left).toBeLessThan(resting)
  bot.lookAt(undefined)
  expect(eyes()).toBe(resting)
})

test('Should be somebody else or do something else when asked', () => {
  const bot = createRustBot(engine, { name: 'ada', animate: true })
  const twin = createRustBot(engine, { name: 'ada', animate: true })

  bot.play('spin')
  live(bot, 0.3)
  live(twin, 0.3)
  expect(painted(bot)).not.toEqual(painted(twin))

  const still = createRustBot(engine, { name: 'ada' })
  const before = painted(still)

  still.update({ name: 'linus', state: 'love' })
  expect(painted(still)).not.toEqual(before)
  still.update({ name: 'ada' })
  expect(painted(still)).toEqual(before)
})

test('Should take a name that does not fit in the memory it has', () => {
  const bot = createRustBot(engine, { name: 'ada' })
  const { byteLength } = engine.memory.buffer

  bot.update({ name: 'ñ'.repeat(byteLength) })
  expect(engine.memory.buffer.byteLength).toBeGreaterThan(byteLength)
  expect(findAll(painted(bot), isSolid).share).toBeGreaterThan(0.15)
})

test('Should leave its place to the next one', () => {
  const create = vi.fn<Engine['create']>(engine.create)
  const spied = { ...engine, create }

  createRustBot(spied, { name: 'ada' }).destroy()
  createRustBot(spied, { name: 'grace' })

  const [first, second] = create.mock.results

  expect(second!.value).toBe(first!.value)
})

test('Should put up with a window where it does not fit', () => {
  const canvas = canvasOf()
  const bot = createRustBot(engine, { name: 'ada' })

  bot.paint(canvas, 0)
  bot.paint(canvas, 100)
  expect(canvas.width).toBe(160)
})
