import type { BotijoOptions } from 'botijo'
import type { PointerEvent, ReactElement } from 'react'
import { useContext, useEffect, useRef } from 'react'
import type { Grip } from '../flight.ts'
import { grab, pull } from '../flight.ts'
import type { Pendulum } from '../pendulum.ts'
import { carry, push, swing } from '../pendulum.ts'
import { useSeen } from '../use-seen.ts'
import { Bot, Moving } from './bot.tsx'
import { Written } from './pen.tsx'

const STALE = 90
const SLOWEST_FRAME = 0.032
/** Spin that a mouse gives it for each pixel, as it brushes past. */
const BRUSH = 0.018
/** So that the bot does not run away from the mouse that wants to click it. */
const FASTEST_BRUSH = 1.2

interface Hand extends Grip {
  /** How far below the hook it is. */
  readonly depth: number
}

interface PassProps {
  readonly className: string
  readonly logo: ReactElement
  readonly look: BotijoOptions
  /** The spin that it arrives with. */
  readonly arrival: number
}

/** The pass of somebody on the staff. It hangs from a strap and swings. */
export const Pass = ({
  className,
  logo,
  look,
  arrival,
}: PassProps): ReactElement => {
  const item = useRef<HTMLLIElement>(null)
  const pendulum = useRef<Pendulum>({ angle: 0, spin: 0 })
  const hand = useRef<Hand>(null)
  const wake = useRef<() => void>(null)
  const moving = useContext(Moving)
  const seen = useSeen(item, true)

  useEffect(() => {
    if (!moving) return undefined

    const node = item.current!
    let frame = 0
    let last = 0

    const settle = (): void => {
      node.style.transform = ''
      node.style.zIndex = ''
    }
    // Left to the browser as an animation, the rest of the page would lose
    // frames meanwhile.
    const step = (now: number): void => {
      const seconds = Math.min(SLOWEST_FRAME, (now - last) / 1000)

      last = now
      frame = 0

      if (!hand.current && swing(pendulum.current, seconds)) {
        settle()

        return
      }

      node.style.transform = `rotate(${pendulum.current.angle.toFixed(4)}rad)`
      frame = requestAnimationFrame(step)
    }

    wake.current = () => {
      if (frame) return

      last = performance.now()
      frame = requestAnimationFrame(step)
    }

    return () => {
      cancelAnimationFrame(frame)
      wake.current = null
      hand.current = null
      pendulum.current = { angle: 0, spin: 0 }
      settle()
    }
  }, [moving])

  useEffect(() => {
    if (!seen || !wake.current) return

    push(pendulum.current, arrival)
    wake.current()
  }, [seen, arrival])

  const start = (event: PointerEvent): void => {
    if (event.button || !event.isPrimary || !wake.current) return

    const hook = item.current!.parentElement!.getBoundingClientRect()
    const depth = Math.max(1, event.clientY - hook.y)
    const x = -Math.tan(pendulum.current.angle) * depth

    hand.current = { ...grab(event.nativeEvent, x), depth }
    wake.current()
  }

  const move = (event: PointerEvent): void => {
    const grip = hand.current

    if (!wake.current) return
    if (!grip) {
      if (event.pointerType !== 'mouse') return

      push(pendulum.current, -event.movementX * BRUSH, FASTEST_BRUSH)
      wake.current()

      return
    }
    if (grip.id !== event.pointerId) return

    const { time, dragging } = grip

    pull(grip, event.nativeEvent)

    if (!grip.dragging) return
    // Until here it could be a tap for the bot in the photo.
    if (!dragging) {
      event.currentTarget.setPointerCapture(grip.id)
      item.current!.style.zIndex = '1'
    }

    carry(
      pendulum.current,
      -Math.atan(grip.x / grip.depth),
      (grip.time - time) / 1000,
    )
  }

  const release = (event: PointerEvent): void => {
    const grip = hand.current

    if (!grip || grip.id !== event.pointerId) return
    if (grip.dragging && event.timeStamp - grip.time > STALE)
      pendulum.current.spin = 0

    hand.current = null
  }

  return (
    <li ref={item} className={`pass ${className}`}>
      <div
        className="card"
        onPointerDown={start}
        onPointerMove={move}
        onPointerUp={release}
        onPointerCancel={release}
        onPointerLeave={release}
      >
        <svg className="strap" viewBox="0 0 120 440" aria-hidden="true">
          <path d="M-24 0H2L70 374H53Z" />
          <path d="M144 0H118L50 374H67Z" />
          <path d="M60 388v7c-11 1.5-13.5 11-10 19 4 8.5 16 8.5 20 0 3.5-8 1-17.5-10-19" />
          <rect x="46" y="364" width="28" height="25" rx="6" />
        </svg>
        <span className="slot" />
        {logo}
        <div className="photo">
          <Bot {...look} size="100%" follow interactive />
        </div>
        <svg className="signature" viewBox="-10 -14 114 62" aria-hidden="true">
          <g transform="translate(0 12) rotate(-7) skewX(-14)">
            <Written text="botijo" />
            <path d="M71 14C84 8.5 94 15 85 24 74 34.5 34 37.5-2 36 28 33 66 32 104 25.5" />
          </g>
        </svg>
      </div>
    </li>
  )
}
