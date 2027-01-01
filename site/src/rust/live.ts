import type { Point } from '../../../src/core/types.ts'
import type { Performer, Player } from '../../../src/engine/stage.ts'
import { enter, leave, pointer, rest, wake } from '../../../src/engine/stage.ts'
import type { RustBot } from './bot.ts'

/**
 * Lets a bot move on the stage of all the others, which shares out the time of
 * each frame. It rests while nobody sees its element.
 */
export const live = (element: Element, player: Player): (() => void) => {
  const performer: Performer = {
    ...player,
    element,
    reveal: (visible) => (visible ? wake(performer) : rest(performer)),
    refresh: () => undefined,
  }

  enter(performer)

  return () => leave(performer)
}

/** Whether a point is in a box, or not further than that from it. */
export const isInside = (box: DOMRect, [x, y]: Point, reach = 0): boolean => {
  return (
    x + reach > box.left &&
    x - reach < box.right &&
    y + reach > box.top &&
    y - reach < box.bottom
  )
}

export const middleOf = ({ left, top, width, height }: DOMRect): Point => {
  return [left + width / 2, top + height / 2]
}

/** Makes a bot look at the pointer, from where its middle is. */
export const follow = (bot: RustBot, [x, y]: Point, width: number): void => {
  const spot: Point = [
    (pointer.x - x) / width + 0.5,
    (pointer.y - y) / width + 0.5,
  ]

  bot.lookAt(pointer.active ? spot : undefined)
}
