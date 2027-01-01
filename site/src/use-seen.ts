import type { RefObject } from 'react'
import { startTransition, useEffect, useState } from 'react'

/** Whether that share of an element, or more, is on the screen. */
export const useSeen = (
  element: RefObject<Element | null>,
  once = false,
  share = 0.3,
): boolean => {
  const [seen, setSeen] = useState(false)

  useEffect(() => {
    if (!element.current) return undefined
    if (typeof IntersectionObserver === 'undefined') {
      const frame = requestAnimationFrame(() => setSeen(true))

      return () => cancelAnimationFrame(frame)
    }

    const observer = new IntersectionObserver(
      ([entry]) => {
        const visible = (entry?.intersectionRatio ?? 0) >= share

        // What shows up then is built bit by bit, between frames.
        startTransition(() => setSeen(visible))
        if (once && visible) observer.disconnect()
      },
      { threshold: share },
    )

    observer.observe(element.current)

    return () => observer.disconnect()
  }, [element, once, share])

  return seen
}
