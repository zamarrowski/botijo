import { expect, test } from 'vitest'
import { CATALOG } from '../../src/catalog.ts'
import { routineOf } from '../../src/film/loops.ts'
import { defineState } from '../../src/motion/define.ts'
import type { State } from '../../src/motion/states.ts'

test('Should have a length for every state', () => {
  const lengths = CATALOG.state.map((state) => routineOf({ state }).seconds)

  expect(Math.min(...lengths)).toBeGreaterThan(0)
  expect(Math.max(...lengths)).toBeLessThan(10)
})

test('Should rest in a state nobody knows', () => {
  expect(routineOf({})).toEqual(routineOf({ state: 'idle' }))
  expect(routineOf({ state: 'toString' as State })).toEqual(
    routineOf({ state: 'idle' }),
  )
})

test('Should repeat what a state only does when it begins', () => {
  expect(routineOf({ state: 'success' }).state).toHaveProperty('every')
  expect(routineOf({ state: 'surprised' }).state).toHaveProperty('every')
})

test('Should last what a custom state takes to repeat itself', () => {
  const lengths = [
    routineOf({ state: { every: ['hop', 3.5] } }).seconds,
    routineOf({ state: { every: ['hop', 0.1] } }).seconds,
    routineOf({ state: { every: ['hop', 500] } }).seconds,
    routineOf({ state: { every: ['hop', Number.NaN] } }).seconds,
    routineOf({ state: {} }).seconds,
  ]

  expect(lengths).toEqual([3.5, 2, 12, 2, 6])
})

test('Should keep a full turn in a custom working state unless given a period', () => {
  const look = { shape: 'star', finish: 'crochet' } as const
  const state = defineState({ from: 'working', pose: { open: 0.6 } })
  const twice = { ...state, every: ['hop', 7] as const }

  expect(routineOf({ ...look, state }).seconds).toBe(3.5)
  expect(routineOf({ ...look, state: twice }).seconds).toBe(7)
})
