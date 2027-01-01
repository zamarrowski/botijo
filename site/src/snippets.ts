import type { BotijoOptions, ShapeDefinition } from 'botijo'

type Entry = readonly [key: string, value: unknown]

const LINE = 64

const quote = (value: unknown): string => {
  if (typeof value === 'string') return `'${value.replace(/[\\']/g, '\\$&')}'`
  if (Array.isArray(value)) return `[${value.map(quote).join(', ')}]`

  return String(value)
}

const entriesOf = (options: BotijoOptions): Entry[] => {
  return Object.entries(options).filter(([, value]) => value !== undefined)
}

const escapeAttr = (text: string): string => {
  return text.replaceAll('&', '&amp;').replaceAll('"', '&quot;')
}

const jsxAttr = ([key, value]: Entry): string => {
  if (value === true) return key
  if (typeof value === 'string' && !/["&{]/.test(value)) {
    return `${key}="${value}"`
  }

  return `${key}={${quote(value)}}`
}

const vueAttr = ([key, value]: Entry): string => {
  if (value === true) return key
  if (typeof value === 'string') return `${key}="${escapeAttr(value)}"`

  return `:${key}="${quote(value)}"`
}

const element = (attrs: readonly string[], indent = ''): string => {
  const short = `<Botijo ${attrs.join(' ')} />`

  if (short.length + indent.length <= LINE) return indent + short

  return [
    `${indent}<Botijo`,
    ...attrs.map((attr) => `${indent}  ${attr}`),
    `${indent}/>`,
  ].join('\n')
}

export const reactElement = (options: BotijoOptions): string => {
  return element(entriesOf(options).map(jsxAttr))
}

const jsxSnippet = (options: BotijoOptions, from: string): string => {
  return `import { Botijo } from 'botijo/${from}'

${reactElement(options)}`
}

export const reactSnippet = (options: BotijoOptions): string => {
  return jsxSnippet(options, 'react')
}

export const solidSnippet = (options: BotijoOptions): string => {
  return jsxSnippet(options, 'solid')
}

export const preactSnippet = (options: BotijoOptions): string => {
  return jsxSnippet(options, 'preact')
}

export const svelteSnippet = (options: BotijoOptions): string => {
  return `<script>
  import { Botijo } from 'botijo/svelte'
</script>

${reactElement(options)}`
}

export const vueSnippet = (options: BotijoOptions): string => {
  return `<script setup>
import { Botijo } from 'botijo/vue'
</script>

<template>
${element(entriesOf(options).map(vueAttr), '  ')}
</template>`
}

const properties = (options: BotijoOptions): string => {
  const lines = entriesOf(options).map(([key, value]) => {
    return `  ${key}: ${quote(value)},`
  })

  return lines.join('\n')
}

export const jsSnippet = (options: BotijoOptions): string => {
  return `import { mountBotijo } from 'botijo'

const botijo = mountBotijo('#botijo', {
${properties(options)}
})`
}

export const serverSnippet = (options: BotijoOptions): string => {
  const still = {
    ...options,
    animate: undefined,
    follow: undefined,
    interactive: undefined,
    speed: undefined,
    size: options.size ?? 512,
  }

  return `import { renderBotijo } from 'botijo'

const svg = renderBotijo({
${properties(still)}
})`
}

const capital = (word: string): string => {
  return word.charAt(0).toUpperCase() + word.slice(1)
}

const KINDS: Readonly<Record<string, string>> = { badgeColor: 'Color' }

const rustValue = ([key, value]: Entry): string => {
  if (typeof value === 'number') {
    return Number.isInteger(value) ? value.toFixed(1) : String(value)
  }
  if (typeof value !== 'string') return String(value)
  if (value.startsWith('#')) return `Rgb::hex(0x${value.slice(1)})`

  const variant = value.split('-').map(capital).join('')

  return `${KINDS[key] ?? capital(key)}::${variant}`
}

const rustCall = ([key, value]: Entry): string => {
  const method = key.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`)

  if (!Array.isArray(value)) return `.${method}(${rustValue([key, value])})`

  return `.${method}s(${value.map((one) => rustValue([key, one])).join(', ')})`
}

export const rustSnippet = ({ name = '', ...rest }: BotijoOptions): string => {
  // There it has no name for the lack of a badge.
  const chosen = entriesOf(rest).filter(([, value]) => value !== 'none')
  const calls = chosen.map(rustCall)
  const start = `let options = Options::new("${name.replace(/["\\]/g, '\\$&')}")`
  const short = `${start}${calls.join('')};`
  const long = [start, ...calls.map((call) => `    ${call}`)].join('\n')
  const kinds = calls.join('').match(/[A-Z]\w+(?=::)/g) ?? []
  const used = new Set(['Options', 'Portrait', ...kinds])

  return `use botijo::{${[...used].sort().join(', ')}};

${short.length > LINE ? `${long};` : short}
let mut portrait = Portrait::new(options);`
}

/** A word as a shell takes it, in case it has spaces or quotes. */
export const shellWord = (word: string): string => {
  if (/^[\p{L}\p{N}@._-]+$/u.test(word)) return word

  return `'${word.replaceAll("'", "'\\''")}'`
}

const measurements = (shape: ShapeDefinition): string => {
  if (shape.radii) return `  radii: ${quote(shape.radii)},`

  const parts = shape.parts ?? shape.contour
  const lines = parts.map((part) => `    ${quote(part)},`)
  const field = shape.parts ? 'parts' : 'contour'
  const settings = shape.parts
    ? { softness: shape.softness }
    : { center: shape.center }
  const extra = Object.entries(settings)
    .filter(([, value]) => value !== undefined)
    .map(([key, value]) => `  ${key}: ${quote(value)},`)

  return [...extra, `  ${field}: [`, ...lines, '  ],'].join('\n')
}

export const shapeSnippet = (shape: ShapeDefinition): string => {
  return `import { defineShape } from 'botijo'
import { Botijo } from 'botijo/react'

const shape = defineShape({
${measurements(shape)}
})

export const Logo = () => (
  <Botijo shape={shape} color="tangerine" eyes="dot" />
)`
}

export const SNIPPETS = {
  React: reactSnippet,
  Vue: vueSnippet,
  Svelte: svelteSnippet,
  Solid: solidSnippet,
  Preact: preactSnippet,
  Rust: rustSnippet,
  JavaScript: jsSnippet,
  Server: serverSnippet,
}
