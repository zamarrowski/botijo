import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import type { Engine } from '../../../site/src/rust/bot.ts'
import { loadEngine } from '../../../site/src/rust/bot.ts'
import type { Room, Visit } from '../../../site/src/rust/visit.ts'
import { portray, visit } from '../../../site/src/rust/visit.ts'
import type { FakeScreen, Spot } from '../../helpers.ts'
import { fakeScreen, frames } from '../../helpers.ts'
import { fakeCanvases, pictureOf } from './engine.ts'

const SIZE = 100
const VIEW = 200
const SECOND = 60
const ROOMS: readonly Room[] = [
  { state: 'love', terminal: { blocks: 'half', ground: '#17171b' } },
  { state: 'working', terminal: { blocks: 'octant', ground: '#1c1a2e' } },
  { state: 'speaking' },
]
/** One beside the other, as in a desktop, or one under the other. */
const ROW: readonly Spot[] = [
  [0, 300],
  [240, 300],
  [480, 300],
]
const COLUMN: readonly Spot[] = [
  [0, 0],
  [0, 300],
  [0, 600],
]

const visits: Visit[] = []
let engine: Engine
let screen: FakeScreen
let drawn: ReturnType<typeof fakeCanvases>

/** Three windows with a bot in the middle of each. */
const stageOf = (spots: readonly Spot[]) => {
  const stage = document.createElement('div')
  let top = 0

  stage.innerHTML = spots
    .map(
      () =>
        '<button><span><canvas width="48" height="88"></canvas></span></button>',
    )
    .join('')
  stage.getBoundingClientRect = () => new DOMRect(0, -top, 680, 800)

  for (const [index, [x, y]] of spots.entries()) {
    const view = stage.children[index]!
    const home = view.firstElementChild!
    const edge = (VIEW - SIZE) / 2

    view.getBoundingClientRect = () => new DOMRect(x, y - top, VIEW, VIEW)
    home.getBoundingClientRect = () =>
      new DOMRect(x + edge, y - top + edge, SIZE, SIZE)
  }

  return {
    stage,
    canvases: [...stage.querySelectorAll('canvas')],
    scroll: (next: number): void => {
      top = next
    },
  }
}

const start = (spots = ROW, begin = visit) => {
  const windows = stageOf(spots)
  const onMove = vi.fn<(room: number) => void>()
  const guest = begin({
    rust: engine,
    stage: windows.stage,
    rooms: ROOMS,
    name: 'ada',
    onMove,
  })

  visits.push(guest)
  screen.show(true)

  return { ...windows, guest, onMove }
}

const shownIn = (canvases: readonly HTMLCanvasElement[]): number[] => {
  return canvases.flatMap(({ style }, index) =>
    style.visibility === 'hidden' ? [] : [index],
  )
}

beforeEach(async () => {
  drawn = fakeCanvases()
  engine = { ...(await loadEngine()) }
  screen = fakeScreen()
  vi.stubGlobal('innerWidth', 1000)
  vi.stubGlobal('innerHeight', 800)
  vi.stubGlobal('devicePixelRatio', 1)
})

afterEach(() => {
  for (const guest of visits.splice(0)) guest.stop()
  vi.useRealTimers()
})

test('Should hop from window to window and begin again', () => {
  const { onMove } = start()

  frames(2.5 * SECOND)
  expect(onMove.mock.calls).toEqual([[0]])
  frames(7 * SECOND)
  expect(onMove.mock.calls).toEqual([[0], [1], [2], [0]])
})

test('Should be in both windows while it crosses, and only there', () => {
  const { canvases, guest, onMove } = start()

  frames(SECOND)
  expect(shownIn(canvases)).toEqual([0])
  expect(canvases[0]!.style.transform).toBe('translate(0px, 0px)')

  guest.call(1)
  frames(SECOND / 4)
  expect(onMove).toHaveBeenLastCalledWith(1)
  expect(shownIn(canvases)).toEqual([0, 1])
  frames(SECOND)
  expect(shownIn(canvases)).toEqual([1])
  expect(canvases[1]!.style.transform).toBe('translate(0px, 0px)')
})

test('Should go where it is called once it lands, and stay there longer', () => {
  const { guest, onMove } = start()

  guest.call(1)
  frames(5)
  guest.call(2)
  frames(5)
  expect(onMove).toHaveBeenLastCalledWith(1)
  frames(SECOND)
  expect(onMove).toHaveBeenLastCalledWith(2)
  frames(5 * SECOND)
  expect(onMove).toHaveBeenLastCalledWith(2)
  frames(3 * SECOND)
  expect(onMove).toHaveBeenLastCalledWith(0)
})

test('Should go along with who scrolls, and not where nobody would see it', () => {
  vi.stubGlobal('innerHeight', 400)
  const { canvases, onMove, scroll } = start(COLUMN)

  frames(10)
  drawn.mockClear()
  scroll(600)
  frames(SECOND)
  expect(onMove.mock.calls).toEqual([[0], [2]])
  expect(drawn).not.toHaveBeenCalledWith(canvases[0])
  expect(drawn).toHaveBeenCalledWith(canvases[2])

  frames(8 * SECOND)
  expect(onMove).toHaveBeenCalledTimes(2)
  scroll(5000)
  frames(8 * SECOND)
  expect(onMove).toHaveBeenCalledTimes(2)
})

test('Should go where it is called however long it has been somewhere', () => {
  vi.stubGlobal('innerHeight', 400)
  const { guest, onMove } = start(COLUMN)

  frames(20 * SECOND)
  expect(onMove.mock.calls).toEqual([[0]])
  // Only the top of that one is on the screen.
  guest.call(1)
  frames(7 * SECOND)
  expect(onMove.mock.calls).toEqual([[0], [1]])
  frames(SECOND)
  expect(onMove.mock.calls).toEqual([[0], [1], [0]])
})

test('Should answer who calls it where it already is', () => {
  const play = vi.spyOn(engine, 'play')
  const { guest, onMove } = start()

  frames(2.5 * SECOND)
  expect(play).not.toHaveBeenCalled()
  guest.call(0)
  frames(6 * SECOND)
  expect(play).toHaveBeenCalledOnce()
  expect(onMove).toHaveBeenCalledOnce()
})

test('Should look at the pointer only when it is near', () => {
  const look = vi.spyOn(engine, 'look_at')
  const ignore = vi.spyOn(engine, 'look_away')
  const point = (clientX: number, clientY: number): void => {
    look.mockClear()
    ignore.mockClear()
    window.dispatchEvent(new PointerEvent('pointermove', { clientX, clientY }))
    frames(1)
  }

  start()
  point(900, 400)
  expect(look).not.toHaveBeenCalled()
  expect(ignore).toHaveBeenCalled()

  point(200, 400)
  const [, x, y] = look.mock.lastCall!

  // Its middle is at 100, 400 and it is 400 wide for the engine.
  expect([x, y]).toEqual([600, 200])
  expect(ignore).not.toHaveBeenCalled()
})

test('Should be whoever the page is about without leaving its window', () => {
  const { canvases, guest, onMove } = start()

  frames(2)
  const before = pictureOf(canvases[0]!)

  guest.rename('linus')
  frames(SECOND)
  expect(pictureOf(canvases[0]!)).not.toEqual(before)
  expect(onMove).toHaveBeenCalledOnce()
})

test('Should rest while nobody sees it', () => {
  const advance = vi.spyOn(engine, 'advance')

  start()
  frames(3)
  expect(advance).toHaveBeenCalledTimes(3)
  screen.show(false)
  frames(3)
  expect(advance).toHaveBeenCalledTimes(3)
})

test('Should leave to the page whether it has to move', () => {
  const advance = vi.spyOn(engine, 'advance')

  start()
  screen.preferStillness(true)
  frames(3)
  expect(advance).toHaveBeenCalledTimes(3)
})

test('Should draw in terminals at half the pace', () => {
  const { guest } = start()

  frames(10)
  expect(drawn).toHaveBeenCalledTimes(5)
  guest.call(2)
  frames(SECOND)
  drawn.mockClear()
  frames(10)
  expect(drawn).toHaveBeenCalledTimes(10)
})

test('Should paint with fewer pixels rather than make the page wait', () => {
  vi.stubGlobal('devicePixelRatio', 3)
  const widths: number[] = []
  const { pixels } = engine
  let clock = 0

  vi.spyOn(performance, 'now').mockImplementation(() => clock)
  vi.spyOn(engine, 'pixels').mockImplementation((bot, width) => {
    widths.push(width)
    clock += 5

    return pixels(bot, width)
  })
  const { guest } = start()

  guest.call(2)
  frames(SECOND)
  expect([...new Set(widths)]).toEqual([200, 140, 98])
  expect(widths.slice(0, 4)).toEqual([200, 200, 200, 140])
})

test('Should clean up after itself', () => {
  const destroy = vi.spyOn(engine, 'destroy')
  const { canvases, guest } = start()

  frames(3)
  visits.pop()
  guest.stop()
  drawn.mockClear()
  frames(10)
  expect(drawn).not.toHaveBeenCalled()
  expect(destroy).toHaveBeenCalledOnce()
  expect(shownIn(canvases)).toEqual([0, 1, 2])
  expect(canvases[0]!.style.transform).toBe('')
})

test('Should leave a still picture in each window for who prefers so', () => {
  const { canvases, guest, onMove } = start(ROW, portray)
  const pictures = () => canvases.map(pictureOf)
  const before = pictures()

  expect(drawn).toHaveBeenCalledTimes(3)
  expect(before[2]!.width).toBe(160)
  guest.call(1)
  frames(SECOND)
  expect(drawn).toHaveBeenCalledTimes(3)
  expect(onMove).not.toHaveBeenCalled()

  guest.rename('linus')
  for (const [index, picture] of pictures().entries()) {
    expect(picture).not.toEqual(before[index])
  }
  guest.rename('ada')
  expect(pictures()).toEqual(before)
})
