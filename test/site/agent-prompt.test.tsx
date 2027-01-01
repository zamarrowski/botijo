import { existsSync, readFileSync } from 'node:fs'
import type { ReactElement } from 'react'
import { act, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { beforeEach, expect, onTestFinished, test, vi } from 'vitest'
import { installPrompt } from '../../site/src/install-prompt.ts'
import { AgentPrompt } from '../../site/src/parts/agent-prompt.tsx'
import { Moving } from '../../site/src/parts/bot.tsx'
import { Hero } from '../../site/src/sections/hero.tsx'
import { Start } from '../../site/src/sections/start.tsx'
import { fakeScreen } from '../helpers.ts'

const Setup = (): ReactElement => {
  const framework = useState(0)

  return <Start framework={framework} />
}

const visit = (content: ReactElement = <AgentPrompt />) => {
  const host = document.createElement('div')
  const root = createRoot(host)
  const dialog = (): HTMLDialogElement => host.querySelector('dialog')!
  const button = (text: string): HTMLButtonElement => {
    return [...host.querySelectorAll('button')].find(
      (item) => item.textContent === text,
    )!
  }

  Object.defineProperty(HTMLDialogElement.prototype, 'showModal', {
    configurable: true,
    value: () => {
      dialog().open = true
    },
  })
  document.body.append(host)
  act(() => root.render(<Moving value={false}>{content}</Moving>))
  onTestFinished(() => {
    act(() => root.unmount())
    host.remove()
    Reflect.deleteProperty(HTMLDialogElement.prototype, 'showModal')
    Reflect.deleteProperty(document, 'execCommand')
  })

  return {
    host,
    dialog,
    button,
    text: (): string => dialog().querySelector('[role=region]')!.textContent,
    open: (): void => act(() => button('Agent prompt').click()),
    close: (): void => {
      act(() => {
        dialog().dispatchEvent(new Event('close'))
      })
    },
    copy: async (): Promise<void> => {
      await act(async () => button('Copy prompt').click())
    },
  }
}

beforeEach(() => {
  vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true)
  fakeScreen().preferStillness(true)
})

test('Should let visitors read the public prompt before copying it in the intro', async () => {
  const writeText = vi.fn<() => Promise<void>>().mockResolvedValue()
  vi.stubGlobal('navigator', { clipboard: { writeText } })
  const { host, open, dialog, text, button, copy, close } = visit(
    <Hero onSelect={vi.fn<(index: number) => void>()} />,
  )
  const guide = readFileSync('site/public/install.md', 'utf8').trim()

  expect(host.querySelector('dialog')).toBeNull()
  expect(host.querySelector('.calls .install')!.textContent).toContain(
    'npm i botijo',
  )
  open()
  expect(dialog().open).toBe(true)
  expect(text()).toBe(guide)
  expect(dialog().querySelector('a')!.getAttribute('href')).toBe('install.md')
  expect(writeText).not.toHaveBeenCalled()
  expect(document.activeElement).toBe(button('Copy prompt'))
  await copy()
  expect(writeText).toHaveBeenCalledWith(guide)
  expect(button('Copied!')).toBeDefined()
  close()
  expect(host.querySelector('dialog')).toBeNull()
  open()
  expect(button('Copy prompt')).toBeDefined()
})

test('Should reflect the selected Get started tab each time the prompt opens', () => {
  const { open, close, button, text } = visit(<Setup />)
  open()
  expect(text()).toContain('botijo/react')
  close()

  act(() => button('Server').click())
  open()
  expect(text()).toContain('renderBotijo({ name, size: 64 })')
  expect(text()).not.toContain('botijo/react')
  close()

  act(() => button('JavaScript').click())
  open()
  expect(text()).toContain('mountBotijo(host, { name, size: 64 })')
})

test('Should keep the project’s package manager and give each adapter its own syntax', () => {
  for (const framework of ['React', 'Vue', 'Svelte', 'Solid', 'Preact']) {
    const prompt = installPrompt(framework)

    expect(prompt).toContain('package manager')
    expect(prompt).toContain(`from "botijo/${framework.toLowerCase()}"`)
    expect(prompt).toContain(
      framework === 'Vue' ? '<Botijo :name="name"' : '<Botijo name={name}',
    )
    expect(prompt).toContain('stable name')
    expect(prompt).toContain('checks')
  }
})

test('Should send those who use Rust to crates that exist', () => {
  const prompt = installPrompt('Rust')
  const crates = prompt.match(/botijo-\w+/g)!

  expect(crates).toHaveLength(4)
  for (const crate of crates) {
    expect(existsSync(`rust/${crate}/README.md`)).toBe(true)
  }
  expect(installPrompt().match(/botijo-\w+/g)).toEqual(crates)
  expect(prompt).toContain('Cargo.toml')
  expect(prompt).toContain('stable name')
  expect(prompt).toContain('checks')
  expect(prompt).not.toMatch(/botijo\/rust|<Botijo/)
})

test('Should keep the fallback clipboard selection inside the modal on plain HTTP', async () => {
  const { open, copy, text, dialog, button } = visit()
  let copied = ''
  document.execCommand = () => {
    copied = dialog().querySelector('textarea')!.value

    return true
  }
  open()
  await copy()

  expect(copied).toBe(text())
  expect(dialog().querySelector('textarea')).toBeNull()
  expect(document.activeElement).toBe(button('Copied!'))
})

test('Should select the prompt for manual copying when the clipboard is blocked', async () => {
  const { open, copy, text, dialog } = visit()
  open()
  await copy()

  expect(dialog().querySelector('[role=status]')!.textContent).toContain(
    'Copy blocked',
  )
  expect(window.getSelection()!.toString()).toBe(text())
})
