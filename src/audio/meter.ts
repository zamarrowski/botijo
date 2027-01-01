/** Anything that makes a sound the browser can listen to. */
export type SoundSource = MediaStream | HTMLMediaElement | AudioNode

export interface Meter {
  /** Current loudness, from 0 to 1. Pass it as the `level` of a bot. */
  readonly level: () => number
  /** Stop listening and release the audio nodes. */
  readonly stop: () => void
}

const WINDOW = 1024
const FLOOR = -52
const RANGE = 38
const ATTACK = 34
const RELEASE = 10

const elements = new WeakMap<HTMLMediaElement, AudioNode>()

let shared: AudioContext | undefined

const contextOf = (): AudioContext => {
  shared ??= new AudioContext()

  if (shared.state === 'suspended') void shared.resume()

  return shared
}

const tap = (element: HTMLMediaElement): AudioNode => {
  const known = elements.get(element)

  if (known) return known

  const context = contextOf()
  const node = context.createMediaElementSource(element)

  node.connect(context.destination)
  elements.set(element, node)

  return node
}

const nodeOf = (source: SoundSource): AudioNode => {
  if (source instanceof AudioNode) return source
  if (source instanceof HTMLMediaElement) return tap(source)

  return contextOf().createMediaStreamSource(source)
}

const loudness = (samples: Float32Array): number => {
  // A single sample that is not a number would leave it deaf for good.
  const power = samples.reduce((sum, sample) => {
    return sum + (sample * sample || 0)
  }, 0)
  const decibels = 10 * Math.log10(power / samples.length + 1e-9)

  return Math.min(1, Math.max(0, (decibels - FLOOR) / RANGE))
}

/**
 * Measures how loud a microphone, an `<audio>` or any audio node is, so a
 * bot can lip-sync to it.
 *
 * @example
 * const meter = createMeter(await navigator.mediaDevices.getUserMedia({ audio: true }))
 *
 * <Botijo state="listening" level={meter.level} />
 */
export const createMeter = (source: SoundSource): Meter => {
  const node = nodeOf(source)
  const analyser = node.context.createAnalyser()
  const samples = new Float32Array(WINDOW)
  let value = 0
  let last = performance.now()

  analyser.fftSize = WINDOW
  node.connect(analyser)

  return {
    level: () => {
      const now = performance.now()

      analyser.getFloatTimeDomainData(samples)

      const target = loudness(samples)
      const rate = target > value ? ATTACK : RELEASE

      value += (target - value) * (1 - Math.exp((-rate * (now - last)) / 1000))
      last = now

      return value
    },
    stop: () => node.disconnect(analyser),
  }
}
