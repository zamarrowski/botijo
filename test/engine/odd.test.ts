import { afterEach, expect, test, vi } from 'vitest'
import type { Animation, BotijoElement } from '../../src/engine/animate.ts'
import { animateBotijo } from '../../src/engine/animate.ts'
import type { Pose } from '../../src/motion/pose.ts'
import type { StateSpec } from '../../src/motion/states.ts'
import type { BotijoOptions } from '../../src/options.ts'
import { poseOf } from '../../src/pose.ts'
import { recordBotijo } from '../../src/record-string.ts'
import { renderBotijo } from '../../src/render-string.ts'
import type { Spot } from '../helpers.ts'
import { boxOf, createSvg, fakeScreen, frames, spotsOf } from '../helpers.ts'

const BROKEN = /NaN|Infinity|undefined/

const ODD_STATES: Record<string, StateSpec> = {
  breathless: { breath: [0, 0] },
  deep: { breath: [Infinity, 3] },
  ageless: { still: Number.NaN },
  ancient: { still: Infinity },
  lost: { pose: { yaw: Number.NaN, puff: Infinity } },
  // There is nothing to divide by when it begins.
  swaying: {
    motion: (pose: Pose, { since }) => {
      pose.tilt += Math.sin(since) / since
    },
  },
  furious: { tint: ['cherry', Infinity] },
  cold: { tint: ['sky', Number.NaN] },
  gone: { pose: { puff: 0 } },
  molten: { pose: { melt: 1e8 } },
}

const running: Animation[] = []

const bring = (options: BotijoOptions) => {
  const screen = fakeScreen()
  const svg = createSvg() as BotijoElement
  const animation = animateBotijo(svg, { name: 'ada', ...options })

  running.push(animation)
  screen.show(true)

  return { svg, animation }
}

const outlineOf = (svg: Element, key: string): Spot[] => {
  return spotsOf(svg.querySelector(`[data-b=${key}]`)!.getAttribute('d')!)
}

const gapBetween = (before: Spot[], after: Spot[]): number => {
  return Math.max(
    ...before.map(([x, y], index) => {
      return Math.hypot(after[index]![0] - x, after[index]![1] - y)
    }),
  )
}

afterEach(() => {
  for (const animation of running.splice(0)) animation.stop()

  document.body.replaceChildren()
  vi.useRealTimers()
})

test.each(Object.entries(ODD_STATES))(
  'Should draw and record a bot that is %s',
  (_, state) => {
    for (const finish of ['gloss', 'crochet'] as const) {
      const options = { name: 'ada', color: '#808080', finish, state } as const

      expect(renderBotijo(options)).not.toMatch(BROKEN)
      expect(recordBotijo(options)).not.toMatch(BROKEN)
      expect(Object.values(poseOf(options).pose).every(Number.isFinite)).toBe(
        true,
      )
    }
  },
)

test.each(Object.entries(ODD_STATES))(
  'Should get over being %s',
  (_, state) => {
    const usual = outlineOf(bring({}).svg, 'skin')

    for (const animate of [true, 'hover'] as const) {
      const { svg, animation } = bring({ color: '#808080', state, animate })

      expect(svg.innerHTML).not.toMatch(BROKEN)
      frames(30)
      expect(svg.innerHTML).not.toMatch(BROKEN)

      animation.update({ name: 'ada' })
      frames(300)

      expect(gapBetween(usual, outlineOf(svg, 'skin'))).toBeLessThan(3)
    }
  },
)

test.each([2, 8, 1e8, Infinity, Number.NaN])(
  'Should stay in one piece when it is pressed and lives %d times as fast',
  (speed) => {
    const options = { shape: 'circle', interactive: true, speed } as const
    const { svg } = bring(options)
    const event = { clientX: 40, clientY: 0 }

    svg.dispatchEvent(new MouseEvent('pointerenter', event))
    svg.dispatchEvent(new MouseEvent('pointerdown', event))

    for (let frame = 0; frame < 60; frame++) {
      frames(1)

      const { width, height } = boxOf(outlineOf(svg, 'skin'))

      expect(Math.max(width, height)).toBeLessThan(110)
      expect(Math.min(width, height)).toBeGreaterThan(48)
    }
  },
)

test('Should come out of nothing without a broken drawing', () => {
  const { svg } = bring({ finish: 'crochet' })
  const drawings: string[] = []

  svg.play('pop')

  for (let frame = 0; frame < 20; frame++) {
    frames(1)
    drawings.push(svg.innerHTML)
  }

  expect(drawings.join('')).not.toMatch(BROKEN)
})

test('Should change its eyes even if it rests', () => {
  const { svg, animation } = bring({ eyes: 'pill', animate: 'hover' })

  animation.update({ name: 'ada', eyes: 'big', animate: 'hover' })
  frames(300)

  const goal = createSvg()

  goal.innerHTML = renderBotijo({ name: 'ada', eyes: 'big' })

  const eyes = outlineOf(svg, 'eyeR')
  const outlines = [...goal.querySelectorAll('path')].map((path) => {
    return spotsOf(path.getAttribute('d') ?? '')
  })
  const gaps = outlines
    .filter((outline) => outline.length === eyes.length)
    .map((outline) => gapBetween(outline, eyes))

  expect(Math.min(...gaps)).toBeLessThan(0.05)
})
