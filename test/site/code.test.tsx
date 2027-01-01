import { act } from 'react'
import { createRoot } from 'react-dom/client'
import { beforeEach, expect, test, vi } from 'vitest'
import { Code } from '../../site/src/parts/code.tsx'

/** The code as the page has it, with a mark where a long line can go on. */
const show = (code: string): string => {
  const host = document.createElement('div')
  const root = createRoot(host)

  act(() => root.render(<Code label="Example">{code}</Code>))
  for (const mark of host.querySelectorAll('wbr')) mark.replaceWith('↩')

  const { textContent } = host.querySelector('code')!

  act(() => root.unmount())

  return textContent
}

beforeEach(() => {
  vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true)
})

test.each([
  [
    `Options::new("ada").state(State::Love);`,
    `Options::new(↩"ada")↩.state(↩State::Love);`,
  ],
  ["document.querySelector('#avatar')", "document↩.querySelector(↩'#avatar')"],
  ["'ada'.toUpperCase()", "'ada'↩.toUpperCase()"],
])('Should let %s go on in other lines at its calls', (code, folded) => {
  expect(show(code)).toBe(folded)
})

test.each([
  'https://example.com/botijo/ada?state=love',
  '{ ...options, size: 1.5 }',
  '// See portrait.paint(192)',
])('Should have nowhere to fold in %s', (code) => {
  expect(show(code)).toBe(code)
})

test('Should change nothing of what there is to read', () => {
  const code = `import { Botijo } from 'botijo/react'

mount(
  <Botijo name="ada" />,
  document.body,
)`

  expect(show(code)).toBe(code)
})
