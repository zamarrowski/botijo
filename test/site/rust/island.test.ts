import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import type { BotijoElement } from '../../../src/index.ts'
import type { FakeScreen } from '../../helpers.ts'
import { fakeScreen, frames } from '../../helpers.ts'
import { fakeCanvases, pictureOf } from './engine.ts'

const host = document.createElement('div')
let screen: FakeScreen
let drawn: ReturnType<typeof fakeCanvases>

const mount = async (animate: boolean) => {
  const island = await import('../../../site/src/islands/rust.ts')
  const unmount = island.mount(host, animate)
  const canvas = host.querySelector('canvas')!

  canvas.getBoundingClientRect = () => new DOMRect(100, 100, 200, 200)
  screen.show(true)

  return { canvas, unmount }
}

beforeEach(() => {
  drawn = fakeCanvases()
  screen = fakeScreen()
})

afterEach(() => {
  vi.useRealTimers()
})

test('Should live in a page like those of any other framework', async () => {
  const { canvas, unmount } = await mount(true)
  const first = pictureOf(canvas)
  const { play } = canvas as unknown as BotijoElement

  frames(10)
  expect(drawn).toHaveBeenCalledTimes(11)
  play('spin')
  frames(20)
  expect(pictureOf(canvas)).not.toEqual(first)

  unmount()
  drawn.mockClear()
  frames(10)
  expect(drawn).not.toHaveBeenCalled()
  expect(host.childElementCount).toBe(0)
})

test('Should be a picture while the page holds still', async () => {
  const { canvas, unmount } = await mount(false)

  frames(10)
  expect(drawn).toHaveBeenCalledOnce()
  expect(pictureOf(canvas).width).toBe(24)
  unmount()
  expect(host.childElementCount).toBe(0)
})
