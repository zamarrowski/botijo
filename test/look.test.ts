import { expect, test } from 'vitest'
import { COLORS } from '../src/core/colors.ts'
import { defineShape } from '../src/core/define-shape.ts'
import { moldOf } from '../src/core/shapes.ts'
import { traitsOf } from '../src/core/traits.ts'
import type { Look } from '../src/look.ts'
import { lookOf } from '../src/look.ts'
import { STATES } from '../src/motion/states.ts'
import type { BotijoOptions } from '../src/options.ts'

const look = (options: BotijoOptions): Look => lookOf(options, 'id')

const paintOf = (options: BotijoOptions) => look(options).rig.tones.paint

const eyesIn = (eyes: string) => {
  const state = { eyes } as BotijoOptions['state']
  const { rig, glyph } = look({ eyes: 'dot', state })

  return [rig.traits.eyes, glyph]
}

test('Should dress the bot with the traits of its name', () => {
  const { traits, figure, tones } = look({ name: 'ada' }).rig
  const { shape, color, gap } = traitsOf('ada')

  expect(traits).toEqual(traitsOf('ada'))
  expect(figure).toEqual({ ...moldOf(shape), gap })
  expect(tones.paint).toEqual([COLORS[color], COLORS[color]])
})

test('Should let options override the name', () => {
  const { traits } = look({ name: 'ada', shape: 'cat' }).rig

  expect(traits.shape).toBe('cat')
  expect(traits.eyes).toBe(traitsOf('ada').eyes)
  expect(paintOf({ name: 'ada', color: 'cherry' })[0]).toBe(COLORS.cherry)
})

test('Should fall back to the name when it does not know a value', () => {
  const options = { name: 'ada', shape: 'cone', color: 'beige', state: 'bored' }
  const { rig, state } = look(options as unknown as BotijoOptions)

  expect(rig.traits).toEqual(traitsOf('ada'))
  expect(rig.tones.paint[0]).toBe(COLORS[traitsOf('ada').color])
  expect(state).toBe(STATES.idle)
})

test('Should take null as a missing option', () => {
  const nothing = {
    name: null,
    shape: null,
    color: null,
    eyes: null,
    state: null,
    finish: null,
  }

  expect(look(nothing as unknown as BotijoOptions).rig).toEqual(look({}).rig)
})

test('Should let a state change the eyes', () => {
  expect(eyesIn('heart')).toEqual(['dot', 'heart'])
  expect(eyesIn('big')).toEqual(['big', undefined])
  expect(eyesIn('nose')).toEqual(['dot', undefined])
})

test('Should wear a body of its own', () => {
  const mouse = defineShape({
    softness: 4,
    parts: [
      [0, 8, 28],
      [26, -20, 17],
    ],
  })
  const { traits, figure } = look({ name: 'ada', shape: mouse }).rig

  expect(figure).toEqual({ ...mouse, gap: traits.gap })
})

test('Should fall back to the name when a shape is still in pieces', () => {
  for (const shape of [{ parts: [[0, 0, 9]] }, { radii: [1, 2, 1, 2] }]) {
    const options = { name: 'ada', shape }
    const { figure } = look(options as unknown as BotijoOptions).rig

    expect(figure).toEqual(look({ name: 'ada' }).rig.figure)
  }
})

test('Should not be fooled by the names of object methods', () => {
  const options = { state: 'constructor', finish: 'toString' }
  const { rig, state } = look(options as unknown as BotijoOptions)

  expect(state).toBe(STATES.idle)
  expect(rig.finish).toBe('gloss')
})

test('Should paint with a name, a hex colour or two of them', () => {
  expect(paintOf({ color: 'sky' })).toEqual([COLORS.sky, COLORS.sky])
  expect(paintOf({ color: '#369' })).toEqual(['#369', '#369'])
  expect(paintOf({ color: ['honey', '#ff5c86'] })).toEqual([
    COLORS.honey,
    '#ff5c86',
  ])
})

test('Should wash the colour of the state over both ends', () => {
  const [light, shade] = paintOf({
    color: ['honey', 'sky'],
    state: { tint: ['#000000', 1] },
  })

  expect([light, shade]).toEqual(['#000000', '#000000'])
})

const washed = (amount: number): string => {
  return paintOf({ color: '#808080', state: { tint: ['cherry', amount] } })[0]
}

test('Should not wash a colour with more than all of another one', () => {
  expect([Infinity, 40].map(washed)).toEqual([washed(1), washed(1)])
  expect([-3, Number.NaN].map(washed)).toEqual([washed(0), washed(0)])
  expect(washed(0)).toBe('#808080')
})

test('Should drain the colour of a bot without power', () => {
  expect(paintOf({ color: 'cherry', state: 'offline' })).not.toEqual(
    paintOf({ color: 'cherry' }),
  )
})

test('Should simplify the drawing at small sizes', () => {
  expect(look({ size: 24 }).rig.small).toBe(true)
  expect(look({ size: 96 }).rig.small).toBe(false)
  expect(look({ size: '2em' }).rig.small).toBe(false)
  expect(look({}).rig.small).toBe(false)
})

test('Should tell what kind of change separates two looks', () => {
  const before = look({ name: 'ada', color: 'sky' })
  const recolored = look({ name: 'ada', color: 'cherry' })
  const reshaped = look({ name: 'ada', color: 'sky', shape: 'cat' })
  const moody = look({ name: 'ada', color: 'sky', state: 'happy' })
  const polished = look({ name: 'ada', color: 'sky', finish: 'flat' })

  expect(recolored).toMatchObject({
    structure: before.structure,
    identity: before.identity,
    mood: before.mood,
  })
  expect(reshaped.identity).not.toBe(before.identity)
  expect(reshaped.structure).toBe(before.structure)
  expect(moody.mood).not.toBe(before.mood)
  expect(moody.identity).toBe(before.identity)
  expect(polished.structure).not.toBe(before.structure)
})

test('Should still be the same bot while it is sculpted', () => {
  const [before, after] = [20, 21].map((radius) => {
    return look({ shape: defineShape({ parts: [[0, 0, radius, 9, 0, 9]] }) })
  })

  expect(after!.rig.figure).not.toEqual(before!.rig.figure)
  expect(after!.identity).toBe(before!.identity)
  expect(look({ shape: 'cat' }).identity).not.toBe(before!.identity)
})
