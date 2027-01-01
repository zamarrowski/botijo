import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { createMeter } from '../../src/audio/index.ts'

const speakers = {}

let volume = 0
let sources = 0

class FakeNode {
  readonly outputs = new Set<unknown>()
  readonly context: FakeContext

  constructor(context: FakeContext) {
    this.context = context
  }

  connect = (node: unknown) => this.outputs.add(node)
  disconnect = (node: unknown) => this.outputs.delete(node)
}

class FakeAnalyser extends FakeNode {
  fftSize = 2048

  getFloatTimeDomainData = (samples: Float32Array) => {
    for (let index = 0; index < samples.length; index++) {
      samples[index] = Math.sin(index / 4) * volume
    }
  }
}

class FakeContext {
  state = 'suspended'
  destination = speakers

  resume = async () => {
    this.state = 'running'
  }

  createAnalyser = () => new FakeAnalyser(this)

  createMediaStreamSource = () => {
    sources++

    return new FakeNode(this)
  }

  createMediaElementSource = () => {
    sources++

    return new FakeNode(this)
  }
}

const listen = (level: () => number, milliseconds: number): number => {
  let value = 0

  for (let elapsed = 0; elapsed < milliseconds; elapsed += 16) {
    vi.advanceTimersByTime(16)
    value = level()
  }

  return value
}

beforeEach(() => {
  volume = 0
  sources = 0
  vi.useFakeTimers({ toFake: ['performance'] })
  vi.stubGlobal('AudioNode', FakeNode)
  vi.stubGlobal('AudioContext', FakeContext)
})

afterEach(() => {
  vi.useRealTimers()
})

test('Should go from silence to loud and back', () => {
  const { level } = createMeter({} as MediaStream)

  expect(listen(level, 300)).toBeCloseTo(0, 2)

  volume = 0.6

  expect(listen(level, 300)).toBeGreaterThan(0.9)

  volume = 0.02

  const soft = listen(level, 900)

  expect(soft).toBeGreaterThan(0.1)
  expect(soft).toBeLessThan(0.6)

  volume = 0

  expect(listen(level, 1200)).toBeLessThan(0.05)
})

test('Should not go deaf because of a sample that is not a number', () => {
  const { level } = createMeter({} as MediaStream)

  volume = Number.NaN
  listen(level, 100)
  volume = Infinity
  listen(level, 100)
  volume = 0.6

  expect(listen(level, 300)).toBeGreaterThan(0.9)
})

test('Should rise faster than it falls', () => {
  const { level } = createMeter({} as MediaStream)

  volume = 0.6

  const rise = listen(level, 48)

  listen(level, 600)
  volume = 0

  const fall = 1 - listen(level, 48)

  expect(rise).toBeGreaterThan(fall)
})

test('Should measure an audio node without waking up a context', () => {
  const node = new FakeNode(new FakeContext())
  const { stop } = createMeter(node as unknown as AudioNode)

  expect(node.outputs.size).toBe(1)
  expect(sources).toBe(0)

  stop()

  expect(node.outputs.size).toBe(0)
})

test('Should tap a media element once and keep it audible', () => {
  const audio = document.createElement('audio')

  createMeter(audio).stop()
  createMeter(audio)

  expect(sources).toBe(1)
})
