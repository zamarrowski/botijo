import type { ReactElement } from 'react'
import { Stroke, Written } from './pen.tsx'

/** Points at what weighs that: the package. */
export const Weight = (): ReactElement => {
  return (
    <svg
      className="weight"
      viewBox="0 0 176 62"
      fill="none"
      stroke="currentColor"
      strokeWidth="2.65"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <Stroke
        turn={0}
        long={3}
        d="M55 42C38 47 24 37 31 28.5 37.5 21 48 30 39 37.5 29.5 45 12 34 10.5 5.5"
      />
      <Stroke turn={3} d="M2.5 15.8 10.2 4.5 20.5 13.2" />
      <g transform="translate(63 33) rotate(-6) skewX(-10)">
        <Written text="only 24 kB!" turn={4} />
      </g>
    </svg>
  )
}
