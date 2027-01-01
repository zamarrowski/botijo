import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { COG, COG_SIZE, roll } from '../../../site/src/rust/cog.ts'
import { fakeScreen, frames, numbersOf } from '../../helpers.ts'

const TOOTH = 25
const SIDE = TOOTH * COG_SIZE
const PLACE = 1000

/** A cog on an edge that is at some height of a window of 1000. */
const setUp = (height: number) => {
  const edge = document.createElement('div')
  const cog = document.createElement('span')
  let bottom = height

  edge.append(cog)
  document.body.append(edge)
  edge.getBoundingClientRect = () => new DOMRect(0, bottom - 100, 1440, 100)
  cog.style.width = `${SIDE}px`
  Object.defineProperty(cog, 'offsetLeft', { value: PLACE })

  return {
    cog,
    stop: roll(cog),
    at: () => {
      const [x, degrees] = numbersOf(cog.style.transform)

      return { x: x!, degrees: degrees! }
    },
    scroll: (next: number, count = 200): void => {
      bottom = next
      window.dispatchEvent(new Event('scroll'))
      frames(count)
    },
  }
}

beforeEach(() => {
  fakeScreen()
  vi.stubGlobal('innerHeight', 1000)
})

afterEach(() => {
  document.body.replaceChildren()
  vi.useRealTimers()
})

test('Should have ten teeth, and one of them right at the bottom', () => {
  const { radii } = COG
  const highest = Math.max(...radii)
  const middle = (highest + Math.min(...radii)) / 2
  const teeth = radii.filter((radius, index) => {
    return radius > middle && radii.at(index - 1)! <= middle
  })

  expect(teeth).toHaveLength(10)
  expect(radii[radii.length / 4]).toBe(highest)
})

test('Should come from out of sight and stop in its place, face up', () => {
  const { at, scroll, stop } = setUp(1200)

  expect(at().x).toBe(-PLACE - SIDE)
  scroll(700)
  const halfway = at().x

  expect(halfway).toBeGreaterThan(-PLACE - SIDE)
  expect(halfway).toBeLessThan(0)
  scroll(100)
  expect(at()).toEqual({ x: 0, degrees: 0 })
  scroll(700)
  expect(at().x).toBeCloseTo(halfway, 0)
  stop()
})

test('Should put each of its teeth in the next gap', () => {
  const { at, scroll, stop } = setUp(1000)

  for (const height of [900, 750, 620, 480, 350]) {
    scroll(height, 9)
    const { x, degrees } = at()

    expect(degrees / 36).toBeCloseTo(x / TOOTH, 2)
  }

  stop()
})

test('Should measure its way again when the window changes', () => {
  const { at, cog, stop } = setUp(1000)

  cog.style.width = `${SIDE * 2}px`
  window.dispatchEvent(new Event('resize'))
  expect(at().x).toBe(-PLACE - SIDE * 2)
  stop()
})

test('Should leave everything as it was', () => {
  const { cog, scroll, stop } = setUp(700)

  window.dispatchEvent(new Event('scroll'))
  stop()
  expect(cog.style.transform).toBe('')
  scroll(300)
  window.dispatchEvent(new Event('resize'))
  expect(cog.style.transform).toBe('')
})
