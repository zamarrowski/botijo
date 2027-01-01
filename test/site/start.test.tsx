import type { ComponentProps } from 'react'
import { act } from 'react'
import { createRoot } from 'react-dom/client'
import { beforeEach, expect, onTestFinished, test, vi } from 'vitest'
import { Moving } from '../../site/src/parts/bot.tsx'
import { FRAMEWORKS } from '../../site/src/parts/framework.tsx'
import type { Island } from '../../site/src/parts/island.tsx'
import { Start } from '../../site/src/sections/start.tsx'
import { SNIPPETS } from '../../site/src/snippets.ts'
import { fakeScreen } from '../helpers.ts'
import { fakeCanvases } from './rust/engine.ts'

type Load = ComponentProps<typeof Island>['load']

const loads = vi.hoisted<Load[]>(() => [])

vi.mock(import('../../site/src/parts/island.tsx'), () => ({
  Island: ({ load }) => {
    loads.push(load)

    return <span />
  },
}))

const open = (index: number) => {
  const host = document.createElement('div')
  const root = createRoot(host)

  act(() =>
    root.render(
      <Moving value={false}>
        <Start framework={[index, () => undefined]} />
      </Moving>,
    ),
  )
  onTestFinished(() => act(() => root.unmount()))

  return {
    tabs: [...host.querySelectorAll('[role=tab]')],
    install: host.querySelector('.command .install')!.textContent,
  }
}

beforeEach(() => {
  vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true)
  fakeScreen().preferStillness(true)
})

test.each([...FRAMEWORKS.entries()])(
  'Should open tab %i for the logo of %s, with the way to install it',
  (index, name) => {
    const { tabs, install } = open(index)
    const command = name === 'Rust' ? 'cargo add botijo' : 'npm i botijo'

    expect(tabs[index]!.textContent).toBe(name)
    expect(tabs[index]!.getAttribute('aria-selected')).toBe('true')
    expect(install).toContain(command)
  },
)

test('Should have the same tabs as the code of the playground', () => {
  const names = open(0).tabs.map((tab) => tab.textContent)

  expect(names).toEqual(Object.keys(SNIPPETS))
})

// That of Svelte needs its compiler, which is not here.
test.each(['Vue', 'Solid', 'Preact', 'Rust'])(
  'Should have a bot that %s draws in its tab',
  async (name) => {
    fakeCanvases()
    open(FRAMEWORKS.indexOf(name))

    const { mount } = await loads.at(-1)!()
    const host = document.createElement('div')
    const unmount = mount(host, false)

    expect(host.querySelectorAll('svg, canvas')).toHaveLength(1)
    unmount()
    expect(host.querySelector('svg, canvas')).toBeNull()
  },
)
