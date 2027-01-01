import { act } from 'react'
import type { Root } from 'react-dom/client'
import { createRoot } from 'react-dom/client'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { Moving } from '../../../site/src/parts/bot.tsx'
import { loadEngine } from '../../../site/src/rust/bot.ts'
import { Rust } from '../../../site/src/sections/rust.tsx'
import { fakeScreen, frames } from '../../helpers.ts'
import { fakeCanvases } from './engine.ts'

let host: HTMLElement
let root: Root
let drawn: ReturnType<typeof fakeCanvases>

const show = async (name: string, moving = true): Promise<void> => {
  await act(async () => {
    root.render(
      <Moving value={moving}>
        <Rust name={name} />
      </Moving>,
    )
  })
  await act(async () => frames(1))
}

const panes = (): HTMLElement[] => [...host.querySelectorAll('figure')]

const homes = (): number[] => {
  return panes().flatMap((pane, index) =>
    pane.dataset.home === 'true' ? [index] : [],
  )
}

const call = async (label: string): Promise<void> => {
  const button = host.querySelector<HTMLButtonElement>(
    `[aria-label="${label}"]`,
  )!

  await act(async () => button.click())
  await act(async () => frames(40))
}

const commands = (): (string | null | undefined)[] => {
  return panes().map((pane) => pane.querySelector('.install code')?.textContent)
}

const typed = (): string => host.querySelector('.shell code')!.textContent

const crew = (): (string | null)[] => {
  return [...host.querySelectorAll('.box i')].map((mate) => mate.textContent)
}

beforeEach(async () => {
  vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true)
  drawn = fakeCanvases()
  await loadEngine()
  fakeScreen()
  vi.stubGlobal('IntersectionObserver', undefined)
  vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue(
    new DOMRect(0, 100, 200, 200),
  )
  host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
})

afterEach(() => {
  act(() => root.unmount())
  host.remove()
  vi.useRealTimers()
})

test('Should bring the bot to the window that the visitor picks', async () => {
  await show('ada')
  expect(homes()).toEqual([0])
  expect(host.querySelector('.tui small')!.textContent).toBe('away')

  await call('Call ada to your app')
  expect(homes()).toEqual([2])
  await call('Call ada to your TUI')
  expect(homes()).toEqual([1])
  expect(host.querySelector('.tui small')!.textContent).toBe('working')
  expect(drawn).toHaveBeenCalled()
})

test('Should tell how to add it to each of them', async () => {
  await show('ada')
  expect(commands()).toEqual([
    '$ cargo install botijo-cli',
    '$ cargo add botijo-ratatui',
    '$ cargo add botijo-gpui',
  ])

  const library = host.querySelector('select')!

  await act(async () => {
    Reflect.set(HTMLSelectElement.prototype, 'value', 'iced', library)
    library.dispatchEvent(new Event('change', { bubbles: true }))
  })
  expect(commands()[2]).toBe('$ cargo add botijo-iced')
  expect(panes()[2]!.querySelector('strong')!.textContent).toContain('iced')
})

test('Should be about whoever the page is about', async () => {
  await show('ada')
  expect(typed()).toBe('$ botijo ada --state love')

  await show("Zoë's bot")
  expect(typed()).toBe(`$ botijo 'Zoë'\\''s bot' --state love`)
  expect(host.querySelector('.heading p')!.textContent).toContain(
    "Zoë's bot hops in",
  )

  await show('')
  expect(typed()).toBe(`$ botijo '' --state love`)
  expect(
    host.querySelector('[aria-label="Call it to your shell"]'),
  ).not.toBeNull()
})

test('Should not have the same name twice in the crew', async () => {
  await show('ada')
  expect(crew()).toEqual(['ada', 'grace', 'linus'])
  await show('grace')
  expect(crew()).toEqual(['grace', 'linus', 'alan'])
})

test('Should have a still bot in every window with motion turned off', async () => {
  await show('ada', false)

  expect(drawn).toHaveBeenCalledTimes(3)
  expect(homes()).toEqual([0, 1, 2])
  expect(host.querySelectorAll('figure > button:disabled')).toHaveLength(3)
  expect(host.querySelector('.heading p')!.textContent).not.toContain('hops')
  expect(host.querySelector<HTMLElement>('.cog')!.style.transform).toBe('')

  await act(async () => frames(60))
  expect(drawn).toHaveBeenCalledTimes(3)
  await show('linus', false)
  expect(drawn).toHaveBeenCalledTimes(6)
})

test('Should start and stop with the page', async () => {
  await show('ada', false)
  await show('ada', true)
  expect(homes()).toEqual([0])
  expect(host.querySelectorAll('figure > button:enabled')).toHaveLength(3)

  await call('Call ada to your TUI')
  await show('ada', false)
  expect(homes()).toEqual([0, 1, 2])
  drawn.mockClear()
  await act(async () => frames(60))
  expect(drawn).not.toHaveBeenCalled()
})
