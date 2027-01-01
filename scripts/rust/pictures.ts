import { Resvg } from '@resvg/resvg-js'
import { blob } from '../../src/core/geometry.ts'
import { fringeOf, tuftsOf } from '../../src/engine/fringe.ts'
import { lookOf } from '../../src/look.ts'
import { gazeOf } from '../../src/render/eyes.ts'
import { paintFrame } from '../../src/render/frame.ts'
import { tag } from '../../src/render/nodes.ts'
import { sceneMarkup } from '../../src/render/scene.ts'
import { INTACT, stillPose } from '../../src/still.ts'
import type { Case } from './cases.ts'

interface Sitting {
  readonly options: Omit<Case, 'shape'>
  /** How far a sweep of light has gone, and how much light there is inside. */
  readonly gleam?: number
  readonly glow?: number
}

const SITTINGS: Readonly<Record<string, Sitting>> = {
  gloss: { options: { name: 'ada', finish: 'gloss' } },
  matte: { options: { name: 'kiko', finish: 'matte' } },
  pearl: { options: { name: 'linus', finish: 'pearl' } },
  glass: { options: { name: 'grace', finish: 'glass' } },
  flat: { options: { name: 'marta', finish: 'flat' } },
  line: { options: { name: 'zoë', finish: 'line' } },
  plush: { options: { name: 'ada', finish: 'plush' } },
  crochet: { options: { name: 'kiko', finish: 'crochet' } },
  fuzz: { options: { name: 'linus', finish: 'fuzz' } },
  'gloss-sign': {
    options: {
      name: 'marta',
      finish: 'gloss',
      badge: 'success',
      shadow: true,
    },
  },
  'line-dot': {
    options: {
      name: 'grace',
      finish: 'line',
      badge: 'dot',
      badgeColor: '#7c3aed',
    },
  },
  'plush-sign': {
    options: {
      name: 'linus',
      finish: 'plush',
      badge: 'question',
      badgeCorner: 'bottom-right',
    },
  },
  'crochet-sign': {
    options: {
      name: 'zoë',
      finish: 'crochet',
      badge: 'warning',
      badgeCorner: 'top-left',
    },
  },
  'fuzz-dot': {
    options: {
      name: 'grace',
      finish: 'fuzz',
      badge: 'dot',
      badgeCorner: 'bottom-left',
    },
  },
  'small-gloss': {
    options: { name: 'zoë', finish: 'gloss', badge: 'error', size: 24 },
  },
  'small-plush': {
    options: { name: 'marta', finish: 'plush', badge: 'info', size: 24 },
  },
  gleam: { options: { name: 'zoë', finish: 'gloss' }, gleam: 0.5 },
  glow: { options: { name: 'grace', finish: 'gloss' }, glow: 0.6 },
  'crochet-glow': { options: { name: 'kiko', finish: 'crochet' }, glow: 0.6 },
}

const SIDE = 64

const pictureOf = ({ options, gleam = 0, glow = 0 }: Sitting): Uint8Array => {
  const look = lookOf({ size: SIDE, ...options }, 'botijo')
  const pose = { ...stillPose(look, undefined, undefined, 0), glow }
  const tufts = tuftsOf(look.rig)
  const frame = paintFrame(
    { ...look.rig, grow: (edge) => fringeOf(undefined, edge, tufts).frame },
    pose,
    {
      gaze: gazeOf(look.rig.traits.eyes, pose, 0, look.glyph),
      glyph: look.glyph,
      time: 0,
      dent: INTACT,
      gleam,
      lag: [0, 0],
    },
    blob,
  )
  const room = {
    xmlns: 'http://www.w3.org/2000/svg',
    viewBox: '0 0 100 100',
    width: SIDE,
    height: SIDE,
  }

  return new Resvg(tag('svg', room, sceneMarkup(look.rig, frame)))
    .render()
    .asPng()
}

/**
 * Bots that live but do not move, in pixels. A still SVG is not the same: it
 * leaves out a few stitches to weigh less.
 */
export const picturesOf = (): readonly (readonly [string, Uint8Array])[] => {
  return Object.entries(SITTINGS).map(([name, sitting]) => {
    return [name, pictureOf(sitting)] as const
  })
}
