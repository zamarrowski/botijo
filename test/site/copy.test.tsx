import { act } from 'react'
import { createRoot } from 'react-dom/client'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { copyText } from '../../site/src/copy-text.ts'
import { Copy, Install } from '../../site/src/parts/copy.tsx'

beforeEach(() => {
  vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true)
  vi.useFakeTimers()
})

afterEach(() => {
  vi.useRealTimers()
  Reflect.deleteProperty(document, 'execCommand')
})

test('Should confirm a copied install command and make room again', async () => {
  const writeText = vi.fn<() => Promise<void>>().mockResolvedValue()
  vi.stubGlobal('navigator', { clipboard: { writeText } })
  const host = document.createElement('div')
  const root = createRoot(host)

  act(() => root.render(<Install />))

  const button = host.querySelector('button')!
  const message = host.querySelector('[role=status]')!

  await act(async () => button.click())

  expect(writeText).toHaveBeenCalledWith('npm i botijo')
  expect(message.textContent).toBe('Copied!')
  act(() => {
    vi.advanceTimersByTime(2000)
  })
  expect(message.textContent).toBe('')
  act(() => root.unmount())
})

test('Should get the crate instead of the package in Rust', () => {
  const host = document.createElement('div')
  const root = createRoot(host)

  act(() => root.render(<Install framework="Rust" />))

  const { textContent, ariaLabel } = host.querySelector('button')!

  expect(textContent).toContain('cargo add botijo')
  expect(textContent).toContain('Copy cargo command')
  expect(ariaLabel).toBe('Copy cargo command, cargo add botijo')
  act(() => root.unmount())
})

test('Should leave focus on the button when copying over plain HTTP', async () => {
  const trigger = document.createElement('button')
  document.body.append(trigger)
  trigger.focus()
  let selection = ''
  document.execCommand = (command) => {
    selection = document.querySelector('textarea')!.value

    return command === 'copy'
  }

  expect(await copyText('a sample')).toBe(true)
  expect(selection).toBe('a sample')
  expect(document.querySelector('textarea')).toBeNull()
  expect(document.activeElement).toBe(trigger)
  trigger.remove()
})

test('Should tell the visitor when both clipboard methods are blocked', async () => {
  const host = document.createElement('div')
  const root = createRoot(host)

  act(() => root.render(<Copy text="a sample" />))
  await act(async () => host.querySelector('button')!.click())

  expect(host.querySelector('[role=status]')!.textContent).toBe('Copy failed')
  expect(document.querySelector('textarea')).toBeNull()
  act(() => root.unmount())
})

test('Should remove the fallback field even when the document has no focused element', async () => {
  vi.spyOn(document, 'activeElement', 'get').mockReturnValue(null)
  document.execCommand = () => true

  expect(await copyText('a sample')).toBe(true)
  expect(document.querySelector('textarea')).toBeNull()
})
