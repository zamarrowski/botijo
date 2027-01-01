import { TAU, clamp, lerp } from '../core/geometry.ts'
import { DIRECTIONS } from '../core/sculpt.ts'
import type { Point } from '../core/types.ts'
import type { Pose } from '../motion/pose.ts'
import { sagAt } from './body.ts'
import { shifted } from './fur.ts'
import type { Attrs, Frame } from './nodes.ts'
import { live, tag } from './nodes.ts'
import type { Figure, Rig } from './rig.ts'

/**
 * A stitch is a V of two strands. These are the corners of the right one, and
 * the line that its fibres follow, in parts of a stitch.
 */
const STRAND: readonly Point[] = [
  [0.05, 0.96],
  [-0.02, -0.18],
  [0.45, -1],
  [0.52, 0.14],
]
const FIBRE: readonly Point[] = [
  [0.13, 0.48],
  [0.39, -0.52],
]

/** How many stitches fit in half a round. The rest only vary in size. */
const COUNTS = [13, 8, 5] as const
/** Of a stitch, in tenths, so that no number needs decimals. */
const WIDTH = 108
const HEIGHT = 83
const TENTH = 0.1
/** On a small bot they are larger, or nobody would see them. */
const LARGE = 1.55

const QUARTER = TAU / 4

/** Where a round of stitches goes, and how wide the body is there. */
interface Band {
  readonly middle: Point
  readonly half: number
  readonly tall: number
  /** How much wider it gets on its way down, and how far to the right. */
  readonly flare: Point
}

interface Round extends Band {
  /** How many stitches it has in half a turn. */
  readonly count: number
}

/** Rounds look flatter the closer they are to the top and to the bottom. */
const BEND = 0.85
const SLOPE = 1.3

const scaleOf = (small: boolean): number => (small ? LARGE : 1) * TENTH

/**
 * Rounds to each side of the middle, at most. No body needs nearly as many, but
 * one that melts out of all proportion would never end.
 */
const MOST = 60

/** What else changes the shape of a body, besides turning and stretching. */
interface Shape {
  readonly melt: number
  readonly sag: number
  /** How far down the front goes as the body tips over, in rounds. */
  readonly nod: number
  /** How soon a round makes room for a wider part of the body. */
  readonly slope: number
  /** Rounds out of sight, that show up when the body tips over. */
  readonly over: number
  readonly under: number
}

/** The rounds that cover a body, however much it melts or sags. */
const roundsOf = (
  { figure, small }: Rig,
  { melt, sag, nod, slope, over, under }: Shape,
): Round[] => {
  const { radii, size } = figure
  const edge = radii.map((radius, ray): Point => {
    const [x, y] = DIRECTIONS[ray]!
    const reach = lerp(radius, size, melt)

    return [x * reach, y * reach]
  })
  const downs = edge.map(([, y]) => y)
  const top = Math.min(...downs)
  const high = (Math.max(...downs) - top) / 2
  const scale = scaleOf(small)
  const angle = (HEIGHT * scale * Math.sin(BEND)) / high
  const most = Math.min(Math.ceil(BEND / angle), MOST)
  const first = Math.max(-most - over, -MOST)
  const last = Math.min(most + under, MOST)
  const lean = Math.asin(clamp(nod * angle, -1, 1))
  const rounds: Omit<Round, 'flare'>[] = []

  const levelOf = (row: number, tipped = 0): number => {
    return top + high * (1 + Math.sin(row * angle + tipped) / Math.sin(BEND))
  }

  for (let row = first; row < last; row++) {
    const inside = clamp(row, -most, most - 1)
    const from = levelOf(inside)
    const to = levelOf(inside + 1)
    // What comes to the front as the body tips over looks taller there.
    const tall = levelOf(row + 1, lean) - levelOf(row, lean)
    const y = (levelOf(row, lean) + levelOf(row + 1, lean)) / 2
    let left = Infinity
    let right = -Infinity

    for (const [x, down] of edge) {
      const away = Math.max(from - down, down - to, 0) * slope

      left = Math.min(left, x + away)
      right = Math.max(right, x - away)
    }

    const wide = ((right - left) / 2) * sagAt(sag, y)
    const fit = (wide * Math.PI) / WIDTH / scale

    if (!(wide > 0 && tall > 0)) continue

    rounds.push({
      count: COUNTS.find((count, next) => {
        return count * (COUNTS[next + 1] ?? 0) < fit ** 2
      })!,
      middle: [(left + right) / 2, y - nod * tall],
      half: wide,
      tall,
    })
  }

  // Each round ends where the next one begins, or there would be a step.
  return rounds.map(({ count, middle, half, tall }, row) => {
    const [above, below] = [rounds[row - 1], rounds[row + 1]]
    const wider = (below?.half ?? half) - (above?.half ?? half)
    const aside = (below?.middle ?? middle)[0] - (above?.middle ?? middle)[0]

    return { count, middle, half, tall, flare: [wider / 2, aside / 2] }
  })
}

/** The rounds that a body needs out of sight to tip over that much. */
const spareFor = (nod: number): number => 1 + Math.ceil(Math.max(nod, 0))

/** A film has to draw at once all that it shows at some time. */
const FILM_SPARE = 3
/** How far a film turns the stitches, at most. */
const SWAY = 0.7

/**
 * The corners of all the strands that can be seen of a round, one after
 * another: how far across and down each one is, from -1 to 1, and where it is
 * in its own stitch. A single list, as this runs many times in every frame.
 */
const strandsOf = (
  count: number,
  corners: readonly Point[],
  turn: number,
  tip: number,
  film: boolean | undefined,
): number[] => {
  const width = Math.PI / count
  const reach = QUARTER + width / 2
  const from = film ? -reach - SWAY : -reach - turn
  const to = film ? reach + SWAY : reach - turn
  const last = corners.length * 2 - 1
  const spots: number[] = []

  for (let stitch = Math.ceil(from / width); stitch * width < to; stitch++) {
    const middle = stitch * width + turn
    const isHidden = Math.abs(middle) > reach

    for (let at = 0; at <= last; at++) {
      // Both have to go around the same way, or they would cancel out.
      const isRight = at < corners.length
      const [aside, down] = corners[isRight ? at : last - at]!
      const angle = clamp(
        middle + (isRight ? aside : -aside) * width,
        -QUARTER,
        QUARTER,
      )

      spots.push(
        Math.sin(angle),
        isHidden ? 0 : down + Math.cos(angle) * tip,
        down,
      )
    }
  }

  return spots
}

/** Halfway between two points, in tenths. */
const amid = (from: number, to: number): number => Math.round((from + to) / 2)

/** Draws strands where a round is, larger than it is if its numbers are. */
const draw = (
  strands: readonly number[],
  isLine: boolean,
  { middle: [x, y], half, tall, flare: [wider, aside] }: Band,
  scale = 1,
): string => {
  const xOf = (at: number): number => {
    const level = strands[at + 2]!

    return (x + aside * level + strands[at]! * (half + wider * level)) * scale
  }
  const yOf = (at: number): number => (y + strands[at + 1]! * tall) * scale
  let path = ''

  // One long text for each strand is faster than many short ones.
  for (let at = 0; at < strands.length; at += isLine ? 6 : 12) {
    const [x1, x2] = [xOf(at), xOf(at + 3)]
    const [y1, y2] = [yOf(at), yOf(at + 3)]
    const cornerX = Math.round(x1)
    const cornerY = Math.round(y1)

    if (isLine) {
      path += `M${cornerX} ${cornerY}l${Math.round(x2) - cornerX} ${Math.round(y2) - cornerY}`

      continue
    }

    const [x3, x4] = [xOf(at + 6), xOf(at + 9)]
    const [y3, y4] = [yOf(at + 6), yOf(at + 9)]
    const fromX = amid(x4, x1)
    const fromY = amid(y4, y1)
    const firstX = amid(x1, x2)
    const firstY = amid(y1, y2)
    const secondX = amid(x2, x3)
    const secondY = amid(y2, y3)
    const thirdX = amid(x3, x4)
    const thirdY = amid(y3, y4)

    path += `M${fromX} ${fromY}q${cornerX - fromX} ${cornerY - fromY} ${firstX - fromX} ${firstY - fromY}t${secondX - firstX} ${secondY - firstY} ${thirdX - secondX} ${thirdY - secondY} ${fromX - thirdX} ${fromY - thirdY}`
  }

  return path
}

/** Stitches keep up with the eyes, which go around a smaller ball. */
const PACE = 0.65
/** We see every bot a bit from above. */
const ABOVE = 0.1

/** The least that a body turns before its stitches are worked out again. */
const FINEST = 0.001

interface Knit {
  readonly key: string
  readonly frame: Frame
}

/** The last stitches of each body. They only change when it turns. */
const knits = /* @__PURE__ */ new WeakMap<Figure, Knit>()

/**
 * How far to the side a bot looks, also when it has its back to us. The rest of
 * a turn goes around its body, or one that has rolled would go head over heels.
 */
const asideOf = (yaw: number): number => {
  return Math.abs(yaw) > QUARTER ? Math.asin(Math.sin(yaw)) : yaw
}

/** How the stitches go around, turned and tipped along with the face. */
export const yarnFrame = (rig: Rig, pose: Pose): Frame => {
  const { figure, small, still, film, slack = 0 } = rig
  const { roll, yaw, pitch, melt, sag } = pose
  const sway = Math.sin(yaw) * PACE
  const aside = film ? Math.sin(yaw) : asideOf(yaw)
  const around = film ? 0 : yaw - aside
  const spin = aside - Math.sin(yaw) + sway
  const rise = ABOVE - Math.sin(pitch)
  // The face stays upright, however much the body rolls under it.
  const turn = around + spin * Math.cos(roll) + rise * Math.sin(roll)
  const tip = rise * Math.cos(roll) - spin * Math.sin(roll)
  const least = Math.max(slack / figure.size, FINEST)
  const key = [turn, tip, melt, sag]
    .map((value) => Math.round(value / least))
    .concat([small, still, film].map(Number))
    .join()
  const knit = knits.get(figure)

  if (knit?.key === key) return knit.frame

  const inRounds = figure.room / HEIGHT / scaleOf(small)
  const nod = tip * inRounds
  // Rounds that share their stitches never tip over, but get in each other's
  // way, so that nothing shows between them.
  const shape: Shape = {
    melt,
    sag,
    nod: still ? ABOVE * inRounds : nod,
    slope: still ? SLOPE / (1 + (film ? 1 : Math.abs(nod))) : SLOPE,
    over: film ? FILM_SPARE : spareFor(nod),
    under: film ? FILM_SPARE : spareFor(-nod),
  }
  const rounds = roundsOf(rig, shape)
  const frame: Frame = { knit: { ...shape } }
  const parts = small ? { strand: STRAND } : { strand: STRAND, fibre: FIBRE }

  for (const [part, corners] of Object.entries(parts)) {
    const isLine = corners === FIBRE
    let path = ''

    for (const count of COUNTS) {
      const alike = rounds.filter((round) => round.count === count)

      if (!alike.length) continue

      const strands = strandsOf(count, corners, turn, nod, film)

      if (still) {
        const half = (WIDTH * count) / Math.PI
        const ring = draw(strands, isLine, {
          middle: [0, 0],
          half,
          tall: HEIGHT,
          flare: [0, 0],
        })

        frame[part + count] = { d: ring.replaceAll(' -', '-') }
      } else {
        for (const round of alike) {
          path += draw(strands, isLine, round, 1 / TENTH)
        }
      }
    }

    if (!still) frame[part] = { d: path }
  }

  knits.set(figure, { key, frame })

  return frame
}

/** The rounds of a drawing that stays still, which share their stitches. */
const roundsMarkup = (rig: Rig, rounds: readonly Round[]): string => {
  return rounds
    .map(({ count, middle, half, tall }) => {
      const wide = (half * Math.PI) / WIDTH / count
      const place = [wide, 0, 0, tall / HEIGHT, ...middle].map((value) => {
        return +value.toFixed(3)
      })

      return tag('use', {
        href: `#${rig.id}-${count}`,
        transform: `matrix(${place.join(' ')})`,
      })
    })
    .join('')
}

/** The yarn of a still drawing, which lets the dye of the body through. */
export const crochetPaints = (rig: Rig, frame: Frame): string => {
  const { id, still, small } = rig

  if (!still) {
    return live(frame, 'dye', 'radialGradient', {
      id: `${id}-q`,
      href: `#${id}-b`,
    })
  }

  const rounds = roundsOf(rig, frame.knit as unknown as Shape)
  const counts = COUNTS.filter((count) => frame[`strand${count}`])
  const stitches = counts.map((count) => {
    const strands = live(frame, `strand${count}`, 'path', { stroke: 'none' })
    const fibres = small ? '' : live(frame, `fibre${count}`, 'path', {})

    return tag('g', { id: `${id}-${count}` }, strands + fibres)
  })

  return (
    stitches.join('') +
    live(
      frame,
      'fabric',
      'mask',
      {
        id: `${id}-q`,
        maskUnits: 'userSpaceOnUse',
        'mask-type': 'alpha',
        fill: '#fff',
      },
      live(
        frame,
        'pelt',
        'g',
        {},
        tag('g', { id: `${id}-z` }, roundsMarkup(rig, rounds)),
      ),
    )
  )
}

/** Fibres twisted into each strand: how far aside, how thick and how clear. */
const TWIST = [
  ['shade', 1.05, 2.8, 0.42],
  ['shade', 0.1, 2.8, 0.36],
  ['shine', -0.9, 4.5, 0.55],
] as const

/** Strands dyed like the body, and the fibres twisted into them. */
export const crochetMarkup = (rig: Rig, frame: Frame): string => {
  const { id, still, small } = rig
  const dye: Attrs = { fill: `url(#${id}-b)`, mask: `url(#${id}-q)` }
  const tenth = { transform: `scale(${TENTH})` }
  const fibre = still
    ? tag('use', { href: `#${id}-z`, fill: 'none' })
    : live(frame, 'fibre', 'path', { ...tenth, fill: 'none' })
  const twist = TWIST.map(([tone, aside, width, opacity]) => {
    return live(
      frame,
      tone,
      'g',
      {
        transform: `translate(${aside})`,
        'stroke-width': width,
        'stroke-opacity': opacity,
      },
      fibre,
    )
  })

  const threads = small ? '' : twist.join('')

  if (still) {
    return (
      tag('g', dye, live(frame, 'fabric', 'rect', {})) +
      live(frame, 'pelt', 'g', {}, threads)
    )
  }

  const strands = live(frame, 'strand', 'path', {
    ...tenth,
    fill: `url(#${id}-q)`,
  })

  return live(frame, 'pelt', 'g', {}, strands + threads)
}

/** How far the loops stick out of the edge of a body. */
const BUMP = 0.8

/** The outline of the loops, one bump for every other point. */
export const looped = (edge: readonly Point[]): Point[] => {
  return shifted(edge, (index) => (index % 2 ? BUMP : -BUMP))
}

/** The stitches of a sign are less than half as large as those of a body. */
const FINE = 0.046
/** What is left between the strands of a stitch and those around it. */
const GAPS =
  'M50 0L43 17L52 60L50 83h8L56 60L65 17L58 0ZM0 0h3L2 20L11 62L4 83H0ZM108 0h-3l1 20L97 62l7 21h4Z'
/** The line that the fibres of each one of its strands follow. */
const FIBRES = 'M68 81l28-83M40 81l-28-83'

/**
 * A flat piece of the same yarn, for a sign. It is too small to go around, and
 * its stitches never turn.
 */
export const swatchMarkup = (
  { id }: Rig,
  dark: string,
  light: string,
): string => {
  const threads = TWIST.map(([tone, aside, width, opacity]) => {
    return tag('path', {
      d: FIBRES,
      stroke: tone === 'shade' ? dark : light,
      transform: `translate(${aside / TENTH})`,
      'stroke-width': width * 1.5,
      'stroke-opacity': opacity,
    })
  })
  const yarn = tag(
    'pattern',
    {
      id: `${id}-yarn`,
      patternUnits: 'userSpaceOnUse',
      width: WIDTH,
      height: HEIGHT,
      patternTransform: `scale(${FINE})`,
    },
    tag('path', { d: GAPS, fill: dark, 'fill-opacity': 0.8 }) +
      threads.join(''),
  )

  return yarn + tag('circle', { r: 20, fill: `url(#${id}-yarn)` })
}
