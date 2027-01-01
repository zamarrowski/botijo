import type { Terminal } from '../rust/bot.ts'
import { createRustBot, DOTS, loadEngine } from '../rust/bot.ts'
import { follow, live, middleOf } from '../rust/live.ts'

const COLUMNS = 24
/** Half as many as columns, and three more on each side for it to jump. */
const ROWS = COLUMNS / 2 + 6
const TERMINAL: Terminal = { blocks: 'half', ground: '#1f1f25' }

const rust = await loadEngine()

export const mount = (host: Element, animate: boolean): (() => void) => {
  const bot = createRustBot(rust, { name: 'rust', animate })
  const [across, down] = DOTS[TERMINAL.blocks]
  const canvas = Object.assign(document.createElement('canvas'), {
    className: 'crust',
    width: COLUMNS * across,
    height: ROWS * down,
    play: bot.play,
  })
  const draw = (): void => bot.print(canvas, TERMINAL)
  let box = new DOMRect()

  canvas.style.background = TERMINAL.ground
  host.append(canvas)
  draw()

  const leave =
    animate &&
    live(canvas, {
      measure: () => {
        box = canvas.getBoundingClientRect()
      },
      step: (seconds) => {
        follow(bot, middleOf(box), box.width)
        bot.advance(seconds)

        return 1
      },
      draw,
    })

  return () => {
    if (leave) leave()

    canvas.remove()
    bot.destroy()
  }
}
