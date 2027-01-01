import { defineShape } from 'botijo'
import { clamp } from '../../../src/core/geometry.ts'
import { LONGEST_FRAME } from '../../../src/engine/stage.ts'

const TEETH = 10
const SAMPLES = 240
/** How far its teeth stick out, and how square they are. */
const DEPTH = 0.11
const SQUARENESS = 3

/** A cog with a tooth right at the bottom. */
export const COG = defineShape({
  radii: Array.from({ length: SAMPLES }, (_, index) => {
    const turn = (index / SAMPLES - 0.25) * Math.PI * 2
    const wave = Math.tanh(SQUARENESS * Math.cos(turn * TEETH))

    return 1 + (DEPTH * wave) / Math.tanh(SQUARENESS)
  }),
})

/** The side of its picture, in teeth of the edge where it goes. */
export const COG_SIZE = 3.88

/** How far up the window the edge has to be for it to get to its place. */
const WAY = 0.68
/** How fast it goes after the page. */
const RATE = 7
const STILL = 0.2

/**
 * Makes a cog roll along an edge with teeth while the page goes by. It starts out
 * of sight and stops in its own place with its face up. On the way, its teeth
 * always go in the gaps.
 */
export const roll = (cog: HTMLElement): (() => void) => {
  const edge = cog.parentElement!
  let request = 0
  let last = 0
  let left = 0
  let start = 0
  let degrees = 0

  const aim = (): number => {
    const { bottom } = edge.getBoundingClientRect()
    const share = (innerHeight - bottom) / innerHeight / WAY

    return start * (1 - clamp(share, 0, 1))
  }

  const place = (x: number): void => {
    left = x
    cog.style.transform = `translateX(${x.toFixed(2)}px) rotate(${(x * degrees).toFixed(2)}deg)`
  }

  const step = (now: number): void => {
    const seconds = Math.min((now - last) / 1000, LONGEST_FRAME)
    const goal = aim()
    const rest = (left - goal) * Math.exp(-RATE * seconds)
    const isThere = Math.abs(rest) < STILL

    last = now
    request = isThere ? 0 : requestAnimationFrame(step)
    place(isThere ? goal : goal + rest)
  }

  const wake = (): void => {
    if (request) return

    last = performance.now()
    request = requestAnimationFrame(step)
  }

  const measure = (): void => {
    const side = parseFloat(getComputedStyle(cog).width)

    start = -(cog.offsetLeft + side)
    degrees = (360 / TEETH) * (COG_SIZE / side)
    place(aim())
  }

  measure()
  window.addEventListener('scroll', wake, { passive: true })
  window.addEventListener('resize', measure)

  return () => {
    cancelAnimationFrame(request)
    window.removeEventListener('scroll', wake)
    window.removeEventListener('resize', measure)
    cog.style.transform = ''
  }
}
