import guide from '../public/install.md?raw'

const usage = (framework: string): string => {
  if (framework === 'Server') {
    return 'For a server-rendered SVG, import { renderBotijo } from "botijo". Use renderBotijo({ name, size: 64 }) to produce the SVG without a browser.'
  }
  if (framework === 'JavaScript') {
    return 'For plain JavaScript, import { mountBotijo } from "botijo". Call mountBotijo(host, { name, size: 64 }) and destroy the instance when the host is removed.'
  }
  if (framework === 'Rust') {
    return 'For a Rust app, add the crate for the library that draws its interface: botijo-ratatui, botijo-gpui, botijo-egui or botijo-iced. Follow the example in its README. For any other interface, add botijo and show the pixels that Portrait::paint returns.'
  }

  const path = `botijo/${framework.toLowerCase()}`
  const props =
    framework === 'Vue' ? ':name="name" :size="64"' : 'name={name} size={64}'

  return `If this is a ${framework} app, import { Botijo } from "${path}" and render <Botijo ${props} />.`
}

export const installPrompt = (framework?: string): string => {
  const prompt = guide.trim()

  if (!framework) return prompt

  const [setup, , ...steps] = prompt.split('\n\n')

  return [setup, usage(framework), ...steps].join('\n\n')
}
