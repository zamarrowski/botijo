import { expect, test } from 'vitest'
import type { Pose } from '../../src/motion/pose.ts'
import { REST } from '../../src/motion/pose.ts'
import { integrate, isCalm, motionless } from '../../src/motion/springs.ts'

const FRAME = 1 / 60

const settle = (
  pose: Pose,
  speed: Pose,
  target: Pose,
  frames: number,
): void => {
  for (let frame = 0; frame < frames; frame++) {
    integrate(pose, speed, target, FRAME)
  }
}

test('Should bring every channel to its target', () => {
  const pose = { ...REST }
  const speed = motionless()
  const target = { ...REST, tilt: 8, yaw: 0.5, open: 0.2, arc: 1 }

  settle(pose, speed, target, 240)

  expect(pose.tilt).toBeCloseTo(8, 1)
  expect(pose.yaw).toBeCloseTo(0.5, 2)
  expect(pose.open).toBeCloseTo(0.2, 2)
  expect(pose.arc).toBeCloseTo(1, 2)
  expect(isCalm(pose, speed, target)).toBe(true)
})

test('Should overshoot on the way, like something with weight', () => {
  const pose = { ...REST }
  const speed = motionless()
  let highest = 0

  for (let frame = 0; frame < 120; frame++) {
    integrate(pose, speed, { ...REST, tilt: 10 }, FRAME)
    highest = Math.max(highest, pose.tilt)
  }

  expect(highest).toBeGreaterThan(10.3)
})

test('Should jump, fall, squash against the ground and rest on it', () => {
  const pose = { ...REST }
  const speed = { ...motionless(), y: -110 }
  let highest = 0
  let flattest = 0

  for (let frame = 0; frame < 240; frame++) {
    integrate(pose, speed, { ...REST }, FRAME)
    highest = Math.min(highest, pose.y)
    flattest = Math.max(flattest, pose.squash)
  }

  expect(highest).toBeLessThan(-6)
  expect(flattest).toBeGreaterThan(0.06)
  expect(pose.y).toBe(0)
  expect(isCalm(pose, speed, REST)).toBe(true)
})

test('Should stay stable on a slow frame', () => {
  const pose = { ...REST }
  const speed = motionless()

  for (let frame = 0; frame < 60; frame++) {
    integrate(pose, speed, { ...REST, grow: 1.4, wink: 1 }, 0.05)
  }

  expect(pose.grow).toBeCloseTo(1.4, 2)
  expect(pose.wink).toBeCloseTo(1, 2)
})

test('Should stay stable when it is in a hurry to look elsewhere', () => {
  const pose = { ...REST, yaw: 40 }
  const speed = motionless()

  for (let frame = 0; frame < 120; frame++) {
    integrate(pose, speed, { ...REST, yaw: 0.6 }, FRAME, 1 + pose.yaw ** 2)
  }

  expect(pose.yaw).toBeCloseTo(0.6, 2)
})

test('Should stand still when no time goes by', () => {
  const pose = { ...REST }

  integrate(pose, motionless(), { ...REST, tilt: 10 }, 0)

  expect(pose).toEqual(REST)
})

test('Should not follow a target that is not a number', () => {
  const pose = { ...REST }
  const speed = motionless()

  settle(pose, speed, { ...REST, tilt: Number.NaN, x: Infinity }, 10)
  settle(pose, speed, { ...REST, tilt: 5 }, 240)

  expect(pose.tilt).toBeCloseTo(5, 1)
  expect(pose.x).toBe(0)
})

test('Should not call it calm while something still moves', () => {
  expect(isCalm(REST, { ...motionless(), tilt: 1 }, REST)).toBe(false)
  expect(isCalm({ ...REST, tilt: 1 }, motionless(), REST)).toBe(false)
  expect(isCalm({ ...REST, y: -3 }, motionless(), REST)).toBe(false)
})
