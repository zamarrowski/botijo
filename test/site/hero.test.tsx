import { CATALOG } from 'botijo'
import { act, useRef } from 'react'
import type { Root } from 'react-dom/client'
import { createRoot } from 'react-dom/client'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { Moving } from '../../site/src/parts/bot.tsx'
import { Hero } from '../../site/src/sections/hero.tsx'
import { useSeen } from '../../site/src/use-seen.ts'
import { fakeScreen } from '../helpers.ts'

let host: HTMLElement
let root: Root

const render = (
  moving: boolean,
  select = vi.fn<(index: number) => void>(),
): void => {
  act(() =>
    root.render(
      <Moving value={moving}>
        <Hero onSelect={select} />
      </Moving>,
    ),
  )
}

const scroll = (position: number): void => {
  vi.stubGlobal('scrollY', position)
  act(() => window.dispatchEvent(new Event('scroll')))
}

const color = (letter: string): string | null => {
  return host
    .querySelector(`.${letter} [data-b=base]`)!
    .getAttribute('stop-color')
}

const finishes = () => {
  const letters = host.querySelectorAll<HTMLElement>('.wordmark button:enabled')

  return new Set([...letters].map((letter) => letter.dataset.finish))
}

const flying = (bounds = new DOMRect(80, 120, 200, 200)) => {
  vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue(
    bounds,
  )
  const animate = vi.fn<
    (
      frames: Keyframe[],
      timing: KeyframeAnimationOptions,
    ) => Pick<Animation, 'pause' | 'play' | 'cancel' | 'playState'>
  >(() => {
    const action = {
      playState: 'running' as AnimationPlayState,
      pause: () => {
        action.playState = 'paused'
      },
      play: () => {
        action.playState = 'running'
      },
      cancel: () => {
        action.playState = 'idle'
      },
    }

    return action
  })

  Object.defineProperty(Element.prototype, 'animate', {
    configurable: true,
    value: animate,
  })

  return animate
}

const handle = (button: HTMLButtonElement) => {
  button.setPointerCapture = vi.fn<(id: number) => void>()

  return (type: string, options: PointerEventInit = {}, time = 100): void => {
    const event = new PointerEvent(type, {
      bubbles: true,
      pointerId: 1,
      isPrimary: true,
      ...options,
    })

    Object.defineProperty(event, 'timeStamp', { value: time })
    act(() => button.dispatchEvent(event))
  }
}

beforeEach(() => {
  vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true)
  vi.stubGlobal('innerHeight', 1000)
  fakeScreen()
  host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
})

afterEach(() => {
  act(() => root.unmount())
  Reflect.deleteProperty(Element.prototype, 'animate')
  host.remove()
  vi.useRealTimers()
})

test('Should add bots to the title as the page scrolls and clear them on the way back', () => {
  const letters = (): NodeListOf<Element> =>
    host.querySelectorAll('.wordmark button:enabled')

  render(true)
  expect(host.querySelector('h1')?.textContent).toBe('botijo')
  expect(letters()).toHaveLength(6)

  scroll(30)
  scroll(32)
  expect(letters()).toHaveLength(7)

  scroll(300)
  expect(letters()).toHaveLength(11)
  expect(finishes()).toEqual(new Set(CATALOG.finish))

  act(() => host.querySelector<HTMLButtonElement>('.shuffle')!.click())
  expect(finishes()).toEqual(new Set(CATALOG.finish))
  expect(host.querySelector('.sprout [data-b^=strand]')).not.toBeNull()

  scroll(0)
  expect(letters()).toHaveLength(6)
})

test('Should not draw again the bots that fall into the title', () => {
  const drawings = (): (Element | null)[] =>
    [...host.querySelectorAll('.wordmark button svg')].map(
      (svg) => svg.firstElementChild,
    )

  flying()
  render(true)
  const before = drawings()
  window.dispatchEvent(
    new PointerEvent('pointermove', { clientX: 900, clientY: 40 }),
  )
  scroll(300)
  expect(host.querySelectorAll('.wordmark button:enabled')).toHaveLength(11)
  expect(drawings()).toEqual(before)
  expect(drawings().every((node, index) => node === before[index])).toBe(true)
})

test('Should go straight to the gallery with motion turned off', () => {
  const target = (): string | null =>
    host.querySelector('.scroll-cue')!.getAttribute('href')

  render(true)
  expect(target()).toBe('#drop')
  render(false)
  expect(target()).toBe('#names')

  scroll(300)
  expect(host.querySelectorAll('.wordmark button:enabled')).toHaveLength(6)
  render(true)
  expect(host.querySelectorAll('.wordmark button:enabled')).toHaveLength(11)
})

test('Should let a visitor change a single letter or shuffle the whole cast while paused', () => {
  render(false)
  const first = color('first-o')
  const last = color('last-o')

  act(() => host.querySelector<HTMLButtonElement>('.first-o')!.click())
  expect(color('first-o')).not.toBe(first)
  expect(color('last-o')).toBe(last)

  act(() => host.querySelector<HTMLButtonElement>('.shuffle')!.click())
  expect(color('last-o')).not.toBe(last)
})

test('Should show all finishes in two sets of six while paused', () => {
  render(false)
  const initial = finishes()

  expect(initial.size).toBe(6)
  act(() => host.querySelector<HTMLButtonElement>('.shuffle')!.click())
  const shuffled = finishes()

  expect(shuffled.size).toBe(6)
  expect(new Set([...initial, ...shuffled])).toEqual(new Set(CATALOG.finish))
  expect(host.querySelector('.first-o')?.getAttribute('data-finish')).toBe(
    'gloss',
  )
  expect(host.querySelector('.last-o')?.getAttribute('data-finish')).toBe(
    'plush',
  )
})

test.each([
  ['first-o', 'gloss', '[data-b=streak]'],
  ['dot-i', 'crochet', '[data-b^=strand]'],
  ['dot-j', 'fuzz', '[data-b=coat0]'],
  ['last-o', 'plush', '[data-b=coat0]'],
])('Should keep %s in %s when tapped', (place, finish, detail) => {
  render(false)
  const letter = host.querySelector<HTMLButtonElement>(`.${place}`)!

  expect(letter.dataset.finish).toBe(finish)
  expect(letter.querySelector(detail)).not.toBeNull()
  act(() => letter.click())
  expect(letter.querySelector(detail)).not.toBeNull()
})

test('Should squash the supporting letter when a new bot lands and cancel on rewind', () => {
  const animate = flying()
  render(true)
  animate.mockClear()

  scroll(40)

  expect(animate.mock.contexts).toEqual([
    host.querySelector('.cap'),
    host.querySelector('.type-t'),
  ])
  const [drop, bump] = animate.mock.calls

  expect(Number(bump![1].delay)).toBeGreaterThan(0)
  expect(Number(bump![1].delay)).toBeLessThan(Number(drop![1].duration))

  scroll(0)

  expect(animate.mock.results[0]!.value.playState).toBe('idle')
  expect(animate.mock.results[1]!.value.playState).toBe('idle')
})

test('Should let a visitor catch, throw and tap a bot without a throw changing its colour', () => {
  const animate = flying()
  render(true)
  const button = host.querySelector<HTMLButtonElement>('.first-o')!
  const pointer = handle(button)
  const before = color('first-o')
  const action =
    animate.mock.results[animate.mock.contexts.indexOf(button)]!.value

  pointer('pointerdown')
  expect(action.playState).toBe('paused')
  pointer('pointermove', { clientX: 1 })
  expect(button.style.transform).toBe('')
  pointer('lostpointercapture')
  expect(action.playState).toBe('running')

  pointer('pointerdown')
  pointer('pointermove', { clientY: -50 })
  pointer('pointermove', { clientX: 40, clientY: -90 })
  expect(button.style.transform).toContain('translate(40px, -90px)')
  expect(action.playState).toBe('idle')
  pointer('lostpointercapture')
  pointer('click', { detail: 1 })

  expect(color('first-o')).toBe(before)
  expect(button.style.transform).toBe('')
  expect(animate.mock.lastCall![0][0]!.transform).toContain(
    'translate(40px, -90px)',
  )

  act(() => button.click())
  expect(color('first-o')).not.toBe(before)
})

test('Should ignore other pointers and release without bouncing when paused', () => {
  const animate = flying()
  render(false)
  const button = host.querySelector<HTMLButtonElement>('.first-o')!
  const pointer = handle(button)

  pointer('pointerdown', { button: 2 })
  pointer('pointerdown', { isPrimary: false })
  pointer('pointermove', { clientX: 60 })
  pointer('lostpointercapture')
  expect(button.style.transform).toBe('')

  pointer('pointerdown')
  pointer('pointermove', { clientX: 40 })
  pointer('pointermove', { clientX: 70, pointerId: 2 })
  pointer('lostpointercapture', { pointerId: 2 })
  expect(button.style.transform).toContain('translate(40px, 0px)')

  pointer('lostpointercapture')
  expect(button.style.transform).toBe('')
  expect(animate).not.toHaveBeenCalled()
})

test('Should skip the entrance of letters already above the viewport', () => {
  const animate = flying(new DOMRect(0, -300, 150, 150))
  render(true)
  scroll(800)

  expect(animate).not.toHaveBeenCalled()
})

test('Should leave settled bots alone on a tap and forget an old throw after a long hold', () => {
  const animate = flying()
  render(true)
  const button = host.querySelector<HTMLButtonElement>('.first-o')!
  const pointer = handle(button)
  const action =
    animate.mock.results[animate.mock.contexts.indexOf(button)]!.value

  action.playState = 'finished'
  pointer('pointerdown')
  pointer('lostpointercapture')
  expect(action.playState).toBe('finished')

  vi.stubGlobal(
    'DOMMatrixReadOnly',
    class {
      e = 20
      f = -75
    },
  )
  button.style.transform = 'matrix(1, 0, 0, 1, 20, -75)'
  pointer('pointerdown')
  pointer('pointermove', { clientY: -35 }, 120)
  expect(button.style.transform).toContain('translate(20px, -110px)')

  pointer('lostpointercapture', {}, 430)
  const [start, contact] = animate.mock.lastCall![0]
  expect(start!.transform).toContain('translate(20px, -110px)')
  expect(contact!.transform).toContain('scale')
})

const Heading = (): string => {
  const ref = useRef(null)

  return useSeen(ref) ? 'seen' : 'hidden'
}

test('Should leave an unmounted heading out of view', () => {
  act(() => root.render(<Heading />))
  expect(host.textContent).toBe('hidden')
})

test('Should change shape at rest and keep the chosen design after a tap', () => {
  vi.useFakeTimers()
  render(true)
  const button = host.querySelector<HTMLButtonElement>('.first-o')!
  const outline = (): string | null =>
    button.querySelector('[data-b=skin]')!.getAttribute('d')
  const initial = outline()

  act(() => {
    vi.advanceTimersByTime(8000)
  })
  expect(outline()).not.toBe(initial)
  act(() => {
    vi.advanceTimersByTime(2200)
  })
  expect(outline()).toBe(initial)

  act(() => button.click())
  const chosen = outline()

  act(() => {
    vi.advanceTimersByTime(18000)
  })
  expect(outline()).toBe(chosen)
})

test('Should open the matching code sample from each logo', () => {
  const select = vi.fn<(index: number) => void>()
  render(false, select)
  const links = Array.from(
    host.querySelectorAll<HTMLAnchorElement>('.frameworks a'),
  )
  expect(links.map((link) => link.textContent)).toEqual([
    'React',
    'Vue',
    'Svelte',
    'Solid',
    'Preact',
    'Rust',
  ])

  for (const [index, link] of links.entries()) {
    expect(link.getAttribute('href')).toBe('#start')
    expect(link.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true')
    link.click()
    expect(select).toHaveBeenLastCalledWith(index)
  }
})

/** How far to the right an eye of the wordmark looks. */
const gaze = (): number => {
  const eye = host.querySelector('.first-o [data-b=eyeL]')!

  return Number(eye.getAttribute('d')!.match(/-?[\d.]+/)![0])
}

test('Should say what the package weighs without renaming the command', () => {
  render(true)

  const command = host.querySelector('.calls .install')!

  expect(command.querySelector('.weight')).not.toBeNull()
  expect(command.getAttribute('aria-label')).toBe(
    'Copy npm command, npm i botijo',
  )
  expect(command.nextElementSibling!.textContent).toBe(
    'Only 24 kB: the React component, minified and Brotli-compressed.',
  )
})

test('Should let the eyes follow a pointer and then relax even without a visibility observer', () => {
  vi.useFakeTimers()
  vi.stubGlobal('IntersectionObserver', undefined)
  render(true)

  act(() => {
    vi.advanceTimersByTime(32)
  })
  const resting = gaze()

  act(() =>
    window.dispatchEvent(
      new PointerEvent('pointermove', { clientX: 900, pointerType: 'mouse' }),
    ),
  )
  act(() => {
    vi.advanceTimersByTime(460)
  })

  const focused = gaze()
  expect(focused).toBeGreaterThan(resting)

  act(() => {
    vi.advanceTimersByTime(2300)
  })
  expect(gaze()).toBeLessThan(focused)
})
