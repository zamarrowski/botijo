import { runInThisContext } from 'node:vm'
import { createComponent, hydrate } from '@solidjs/web'
import { flush } from 'solid-js'
import { createServer } from 'vite'
import { expect, test, vi } from 'vitest'
import { solid } from '../../scripts/build/solid.ts'
import { Bots } from './bots.ts'

/** Solid has another build for servers, so the page has to come from one. */
const renderOnServer = async (): Promise<{ head: string; body: string }> => {
  const server = await createServer({
    configFile: false,
    server: { middlewareMode: true, ws: false, watch: null },
    appType: 'custom',
    logLevel: 'error',
    ssr: { noExternal: true },
    plugins: [solid()],
  })

  try {
    const page = await server.ssrLoadModule('/test/solid/bots.server.ts')

    return { head: String(page.head), body: String(page.body) }
  } finally {
    await server.close()
  }
}

test('Should hydrate without complaints', async () => {
  const complain = vi.spyOn(console, 'warn').mockImplementation(() => {})
  const fail = vi.spyOn(console, 'error').mockImplementation(() => {})
  const { head, body } = await renderOnServer()
  const host = document.createElement('div')

  runInThisContext(head.replaceAll(/<\/?script>/g, ''))
  host.innerHTML = body

  const [ada, grace] = host.children
  const dispose = hydrate(() => createComponent(Bots, {}), host)

  flush()

  expect(host.children).toHaveLength(2)
  expect(host.children[0]).toBe(ada)
  expect(host.children[1]).toBe(grace)
  expect(ada).toHaveProperty('play')
  expect(grace).toHaveProperty('play')
  expect(complain).not.toHaveBeenCalled()
  expect(fail).not.toHaveBeenCalled()

  dispose()
})
