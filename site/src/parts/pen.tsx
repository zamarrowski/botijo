import type { CSSProperties, ReactElement } from 'react'

type Glyph = readonly [width: number, ...strokes: string[]]

/**
 * What each letter takes to write, in the hand of "Drag me!". The line is at
 * 21, small letters start at 10 and capitals at 3.
 */
const GLYPHS: Readonly<Record<string, Glyph>> = {
  2: [
    12.5,
    'M1.2 7.8C2.6 4.2 6 2.4 8.9 3.3c3.7 1.2 2.9 5.6.3 9C6.7 15.5 3.6 18.6.4 21.2c3.7-1.2 7.6-1.5 12-.9',
  ],
  4: [
    13.5,
    'M6.9 3C5.2 7.3 3.1 11 .6 14.5c4.3.3 8.5-.1 12.9-.9',
    'M10.9 7.6C10.1 12.3 9.3 17.2 8.5 22.2',
  ],
  k: [
    12,
    'M4.4.4C3.5 7.3 2.6 14.2 1.5 21.2',
    'M11.4 9.6C8.7 12.3 5.7 14.3 2.5 15.4c3.7.6 6.5 2.5 9 5.9',
  ],
  B: [
    15.5,
    'M4.4 3.4C3.7 9.4 2.7 15.6 1.5 21.6',
    'M1.4 4.5C7.4.9 14.2 2.2 13.4 6.7c-.6 3.1-4.7 4.7-9.3 5.1 5.6-.6 10.3 1.1 9.3 5C12.3 21 6.3 22.7.6 21.5',
  ],
  b: [
    12,
    'M4.4.4C3.3 7.3 2.2 14 1.3 20.8c4.3 1.5 9.3-1.6 9.6-6 .2-3.8-5.3-4.3-8.4.4',
  ],
  i: [
    6,
    'M3.3 10.5C2.5 13.9 1.7 17.2 1.7 19c0 1.7 1.1 2.1 2.6 1.3',
    'M4.7 4.9 4.9 4.3',
  ],
  j: [
    6,
    'M4.9 10.2C4.4 16 3.5 22.7 1.8 27.3.7 30.4-2 31.9-4.2 30.3',
    'M6.2 4.6 6.4 4',
  ],
  l: [7, 'M5 .3C3.9 6.5 2.3 12.9 1.9 17.6c-.2 2.7 1 3.7 3.2 2.9'],
  n: [
    13.5,
    'M2.9 10.5C2.6 14 1.9 17.4 1.1 20.9 3.5 15.3 6.6 10.7 9.5 10.3c3.3-.3.9 5.7.7 8.3-.1 1.9 1 2.5 2.6 1.7',
  ],
  o: [
    12,
    'M7.6 10.3C3.9 10 .9 13.7.9 17c0 2.7 1.7 4.2 4 3.9 3.4-.4 6-4 5.8-7.1-.2-2.5-1.9-3.7-4.3-3.1',
  ],
  t: [
    9.5,
    'M5.6 5C4.5 9.7 3.3 14.5 3 18.1c-.2 2.9 2.2 3.5 4.7 2',
    'M.9 11.2C3.9 11.2 6.7 10.7 9.6 9.9',
  ],
  y: [
    12.5,
    'M2.7 10.4C1.8 14 1.1 18 3.7 18.5c2.9.5 6.2-4 7.7-8.4-.9 6.9-2.2 14.1-5 18.7-1.7 2.7-4.9 2.7-5.4.1',
  ],
  '!': [7, 'M5.2.4 1.3 14.4', 'M.2 21 .4 20.4'],
  ' ': [6.5],
}

const GAP = 2.1

interface StrokeProps {
  readonly d: string
  readonly x?: number
  /** When it is drawn, counting strokes. */
  readonly turn: number
  /** How long it takes, counting strokes. */
  readonly long?: number
}

export const Stroke = ({
  d,
  x = 0,
  turn,
  long = 1,
}: StrokeProps): ReactElement => {
  return (
    <path
      d={d}
      pathLength={1}
      transform={x ? `translate(${x.toFixed(1)} 0)` : undefined}
      style={{ '--turn': turn, '--long': long } as CSSProperties}
    />
  )
}

interface WrittenProps {
  readonly text: string
  /** When its first stroke is drawn. */
  readonly turn?: number
}

/** Handwriting, letter by letter. */
export const Written = ({ text, turn = 0 }: WrittenProps): ReactElement => {
  const strokes: ReactElement[] = []
  let x = 0

  for (const letter of text) {
    const [width, ...paths] = GLYPHS[letter]!

    for (const d of paths) {
      const index = strokes.length

      strokes.push(<Stroke key={index} d={d} x={x} turn={turn + index} />)
    }

    x += width + GAP
  }

  return <>{strokes}</>
}
