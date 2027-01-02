import { act } from 'react'
import type { Root } from 'react-dom/client'
import { createRoot } from 'react-dom/client'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { Moving } from '../../site/src/parts/bot.tsx'
import { Staff } from '../../site/src/sections/staff.tsx'
import { fakeScreen, frames } from '../helpers.ts'

let host: HTMLElement
let root: Root
let arrive: () => void

const render = (moving: boolean): void => {
  act(() =>
    root.render(
      <Moving value={moving}>
        <Staff />
      </Moving>,
    ),
  )
}

interface Move extends PointerEventInit {
  readonly time?: number
}

const passOf = (index: number) => {
  const pass = host.querySelectorAll<HTMLElement>('.pass')[index]!
  const card = pass.querySelector<HTMLElement>('.card')!
  const capture = vi.fn<(id: number) => void>()

  card.setPointerCapture = capture

  const pointer = (type: string, options: Move = {}): void => {
    const { time = 100, movementX = 0, ...rest } = options
    const event = new PointerEvent(type, {
      bubbles: true,
      pointerId: 1,
      isPrimary: true,
      pointerType: 'mouse',
      ...rest,
    })

    Object.defineProperties(event, {
      timeStamp: { value: time },
      movementX: { value: movementX },
    })
    act(() => card.dispatchEvent(event))
  }

  return {
    pointer,
    capture,
    isInFront: () => pass.style.zIndex === '1',
    angle: () => parseFloat(pass.style.transform.slice('rotate('.length)) || 0,
  }
}

beforeEach(() => {
  vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true)
  fakeScreen()

  const waiting: (() => void)[] = []

  vi.stubGlobal(
    'IntersectionObserver',
    class {
      private readonly callback: (entries: unknown[]) => void

      constructor(callback: (entries: unknown[]) => void) {
        this.callback = callback
      }

      observe = (target: Element): void => {
        if (!target.matches('.pass')) return

        waiting.push(() => this.callback([{ intersectionRatio: 0.5 }]))
      }

      unobserve = vi.fn<() => void>()
      disconnect = vi.fn<() => void>()
    },
  )
  arrive = () => {
    act(() => {
      for (const show of waiting) show()
    })
  }
  host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
})

afterEach(() => {
  act(() => root.unmount())
  host.remove()
  vi.useRealTimers()
})

test('Should link to each employer and give them a pass with their logo and a photo', () => {
  render(false)

  const links = [...host.querySelectorAll('p a')]
  const passes = [...host.querySelectorAll('li')]

  expect(
    links.map((link) => [link.textContent, link.getAttribute('href')]),
  ).toEqual([
    ['Plain Concepts', 'https://www.plainconcepts.com/'],
    ['Reveni', 'https://www.reveni.com/'],
    ['Native Code', 'https://nativecode.zeryn.pro/'],
    ['cornercase', 'https://usecornercase.dev/'],
  ])
  expect(passes).toHaveLength(links.length)
  for (const [index, pass] of passes.entries()) {
    expect(pass.querySelector('[role=img]')?.getAttribute('aria-label')).toBe(
      links[index]!.textContent,
    )
    expect(pass.querySelector('.photo svg')).not.toBeNull()
  }
})

test('Should swing when they show up, each to its side, and end up still', () => {
  render(true)

  const passes = [0, 1, 2, 3].map(passOf)
  const angles = (): number[] => passes.map((pass) => pass.angle())

  frames(5)
  expect(angles()).toEqual([0, 0, 0, 0])

  arrive()
  frames(10)
  for (const [index, angle] of angles().entries()) {
    const direction = index % 2 ? -1 : 1
    expect(angle * direction).toBeGreaterThan(0.05)
  }

  frames(700)
  expect(angles()).toEqual([0, 0, 0, 0])
})

test('Should go with the hand that pulls and swing back when it lets go', () => {
  render(true)

  const { pointer, capture, angle, isInFront } = passOf(0)

  pointer('pointerdown', { clientX: 100, clientY: 200 })
  expect(isInFront()).toBe(false)

  pointer('pointermove', { clientX: 140, clientY: 200, time: 150 })
  frames(30)
  expect(capture).toHaveBeenCalledWith(1)
  expect(isInFront()).toBe(true)
  expect(angle()).toBeCloseTo(-Math.atan(40 / 200), 3)

  pointer('pointermove', { clientX: 900, clientY: 200, pointerId: 2 })
  pointer('pointerup', { pointerId: 2 })
  frames(1)
  expect(angle()).toBeCloseTo(-Math.atan(40 / 200), 3)

  pointer('pointerup', { time: 600 })
  frames(1)
  expect(angle()).toBeGreaterThan(-Math.atan(40 / 200))

  frames(30)
  expect(angle()).toBeGreaterThan(0)
  expect(isInFront()).toBe(true)

  frames(700)
  expect(angle()).toBe(0)
  expect(isInFront()).toBe(false)
})

test('Should be taken from where it is in the middle of a swing', () => {
  render(true)

  const { pointer, angle } = passOf(0)

  arrive()
  frames(10)
  pointer('pointerdown', { clientX: 100, clientY: 200 })

  const pressed = angle()

  frames(10)
  expect(pressed).toBeGreaterThan(0.05)
  expect(angle()).toBe(pressed)

  pointer('pointermove', { clientX: 110, clientY: 200, time: 150 })
  frames(1)
  expect(angle()).toBeCloseTo(-Math.atan(10 / 200 - Math.tan(pressed)), 3)
})

test('Should fly on when it is thrown', () => {
  render(true)

  const { pointer, angle } = passOf(0)

  pointer('pointerdown', { clientX: 100, clientY: 200 })
  pointer('pointermove', { clientX: 120, clientY: 200, time: 130 })
  pointer('pointerup', { clientX: 120, clientY: 200, time: 135 })
  frames(4)

  expect(angle()).toBeLessThan(-Math.atan(20 / 200))
})

test('Should leave a tap to the bot in the photo', () => {
  render(true)

  const { pointer, capture, angle } = passOf(1)

  pointer('pointerdown', { clientX: 100, clientY: 200 })
  pointer('pointermove', { clientX: 103, clientY: 201, time: 120 })
  pointer('pointerup', { clientX: 103, clientY: 201, time: 130 })
  frames(10)

  expect(capture).not.toHaveBeenCalled()
  expect(angle()).toBe(0)
})

test('Should give way to a mouse that brushes past, not to a finger', () => {
  render(true)

  const { pointer, angle } = passOf(0)

  pointer('pointermove', { movementX: 40, pointerType: 'touch' })
  frames(5)
  expect(angle()).toBe(0)

  pointer('pointermove', { movementX: 40 })
  frames(5)
  expect(angle()).toBeLessThan(-0.02)
})

test('Should not run away from the mouse that comes to click the bot', () => {
  render(true)

  const { pointer, angle } = passOf(0)
  let furthest = 0

  for (let i = 0; i < 20; i++) pointer('pointermove', { movementX: 60 })

  for (let i = 0; i < 60; i++) {
    frames(1)
    furthest = Math.max(furthest, Math.abs(angle()))
  }

  expect(furthest).toBeGreaterThan(0.1)
  expect(furthest).toBeLessThan(0.22)
})

test('Should hang still with motion turned off, even from the middle of a pull', () => {
  render(true)

  const { pointer, capture, angle } = passOf(0)

  pointer('pointerdown', { button: 2 })
  pointer('pointerdown', { isPrimary: false })
  pointer('pointermove', { clientX: 90, clientY: 200 })
  expect(capture).not.toHaveBeenCalled()

  pointer('pointerdown', { clientX: 100, clientY: 200 })
  pointer('pointermove', { clientX: 150, clientY: 200, time: 150 })
  frames(1)
  expect(angle()).not.toBe(0)

  render(false)
  arrive()
  capture.mockClear()
  pointer('pointermove', { movementX: 40 })
  pointer('pointerdown', { clientX: 100, clientY: 200 })
  pointer('pointermove', { clientX: 150, clientY: 200, time: 250 })
  pointer('pointerup', { time: 260 })
  frames(5)
  expect(capture).not.toHaveBeenCalled()
  expect(angle()).toBe(0)
})
