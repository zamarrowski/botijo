import { expect, test } from 'vitest'
import type { Pendulum } from '../../site/src/pendulum.ts'
import { carry, push, swing } from '../../site/src/pendulum.ts'

const FRAME = 1 / 60

/** Every angle that it goes through until it is still. */
const swingOf = (pendulum: Pendulum): number[] => {
  const angles = [pendulum.angle]

  while (!swing(pendulum, FRAME) && angles.length < 1000)
    angles.push(pendulum.angle)

  return angles
}

test('Should swing to both sides, less each time, and end up straight down', () => {
  const pendulum: Pendulum = { angle: 0, spin: 0 }

  push(pendulum, 2)

  const angles = swingOf(pendulum)
  const furthest = Math.max(...angles)
  const back = -Math.min(...angles)

  expect(furthest).toBeGreaterThan(0.2)
  expect(back).toBeGreaterThan(0.1)
  expect(back).toBeLessThan(furthest)
  expect(angles.length * FRAME).toBeLessThan(10)
  expect(pendulum.angle).toBeCloseTo(0, 2)
})

test('Should go where the hand takes it and leave at the same speed', () => {
  const pendulum: Pendulum = { angle: 0, spin: 0 }

  carry(pendulum, 0.1, 0.05)
  expect(pendulum).toEqual({ angle: 0.1, spin: 2 })

  swing(pendulum, FRAME)
  expect(pendulum.angle).toBeGreaterThan(0.1)

  // Two events of the same moment say nothing of the speed.
  const { spin } = pendulum
  carry(pendulum, 0.2, 0)
  expect(pendulum).toEqual({ angle: 0.2, spin })
})

test('Should not turn over however hard it is pushed or pulled', () => {
  const pendulum: Pendulum = { angle: 0, spin: 0 }

  for (let i = 0; i < 50; i++) push(pendulum, -5)
  expect(Math.min(...swingOf(pendulum))).toBeGreaterThan(-0.5)

  carry(pendulum, 3, 0.001)
  expect(Math.max(...swingOf(pendulum))).toBeLessThan(0.65)
})

test('Should not go over the speed of a gentle push, nor lose what it had', () => {
  const slow: Pendulum = { angle: 0, spin: 0 }
  const fast: Pendulum = { angle: 0, spin: 2 }

  push(slow, 5, 1)
  push(fast, 5, 1)
  expect([slow.spin, fast.spin]).toEqual([1, 2])

  push(fast, -0.5, 1)
  expect(fast.spin).toBe(1.5)
})
