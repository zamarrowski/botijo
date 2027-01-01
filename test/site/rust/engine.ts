import { readFileSync } from 'node:fs'
import { vi } from 'vitest'

export interface Picture {
  readonly width: number
  readonly height: number
  readonly data: Uint8ClampedArray
}

type Pixel = readonly [red: number, green: number, blue: number, alpha: number]

class FakeImageData implements Picture {
  readonly data: Uint8ClampedArray
  readonly width: number
  readonly height: number

  constructor(data: Uint8ClampedArray, width: number, height: number) {
    this.data = data
    this.width = width
    this.height = height
  }
}

const pictures = new WeakMap<HTMLCanvasElement, Picture>()
const WASM = readFileSync('site/src/rust/botijo.wasm')

/** Gives out the real engine, and keeps what canvases would show. */
export const fakeCanvases = () => {
  const drawn = vi.fn<(canvas: HTMLCanvasElement) => void>()

  vi.stubGlobal(
    'fetch',
    vi.fn<() => Promise<Response>>(async () => {
      const headers = { 'content-type': 'application/wasm' }

      return new Response(WASM, { headers })
    }),
  )
  vi.stubGlobal('ImageData', FakeImageData)
  Object.defineProperty(HTMLCanvasElement.prototype, 'getContext', {
    configurable: true,
    value(this: HTMLCanvasElement) {
      return {
        putImageData: ({ data, width, height }: ImageData) => {
          pictures.set(this, { width, height, data: data.slice() })
          drawn(this)
        },
      }
    },
  })

  return drawn
}

export const pictureOf = (canvas: HTMLCanvasElement): Picture => {
  return pictures.get(canvas)!
}

export const pixelAt = (
  { width, data }: Picture,
  x: number,
  y: number,
): Pixel => {
  const start = (y * width + x) * 4
  const [red = 0, green = 0, blue = 0, alpha = 0] = data.subarray(start)

  return [red, green, blue, alpha]
}

/** How many pixels are of a kind, and where they are on average. */
export const findAll = (picture: Picture, isOne: (pixel: Pixel) => boolean) => {
  const { width, height } = picture
  let [count, x, y] = [0, 0, 0]

  for (let index = 0; index < width * height; index++) {
    const [column, row] = [index % width, Math.floor(index / width)]

    if (!isOne(pixelAt(picture, column, row))) continue

    count++
    x += column
    y += row
  }

  return { share: count / (width * height), x: x / count, y: y / count }
}

export const isSolid = ([, , , alpha]: Pixel): boolean => alpha === 255

export const isDark = ([red, green, blue, alpha]: Pixel): boolean => {
  return alpha === 255 && red + green + blue < 120
}
