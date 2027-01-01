import type { BotijoElement } from 'botijo'
import type { ReactElement, ReactNode } from 'react'
import { useContext } from 'react'
import { AgentPrompt } from '../parts/agent-prompt.tsx'
import { Bot, Moving } from '../parts/bot.tsx'
import { Code } from '../parts/code.tsx'
import { Install } from '../parts/copy.tsx'
import { Island } from '../parts/island.tsx'
import type { Selection } from '../parts/tabs.tsx'
import { Tabs } from '../parts/tabs.tsx'

const REACT = `import { useRef } from 'react'
import { Botijo } from 'botijo/react'

export const Avatar = ({ user, status }) => {
  const botijo = useRef(null)

  return (
    <Botijo
      ref={botijo}
      name={user}
      state={status}
      size={96}
      onClick={() => botijo.current.play('spin')}
    />
  )
}`

const VUE = `<script setup>
import { ref } from 'vue'
import { Botijo } from 'botijo/vue'

defineProps(['user', 'status'])

const botijo = ref()
</script>

<template>
  <Botijo
    ref="botijo"
    :name="user"
    :state="status"
    :size="96"
    @click="botijo.play('spin')"
  />
</template>`

const SVELTE = `<script>
  import { Botijo } from 'botijo/svelte'

  let { user, status } = $props()
  let botijo
</script>

<Botijo
  bind:this={botijo}
  name={user}
  state={status}
  size={96}
  onclick={() => botijo.play('spin')}
/>`

const SOLID = `import { Botijo } from 'botijo/solid'

export const Avatar = (props) => {
  let botijo

  return (
    <Botijo
      ref={botijo}
      name={props.user}
      state={props.status}
      size={96}
      onClick={() => botijo.play('spin')}
    />
  )
}`

const PREACT = `import { useRef } from 'preact/hooks'
import { Botijo } from 'botijo/preact'

export const Avatar = ({ user, status }) => {
  const botijo = useRef(null)

  return (
    <Botijo
      ref={botijo}
      name={user}
      state={status}
      size={96}
      onClick={() => botijo.current.play('spin')}
    />
  )
}`

const RUST = `use botijo::{Options, Portrait, State};

let ada = Options::new("ada").state(State::Thinking);
let mut portrait = Portrait::new(ada.clone());

// On each frame:
portrait.advance(1.0 / 60.0);

if let Some(picture) = portrait.paint(192) {
    // It has changed. Show its pixels.
}

// When something happens:
portrait.bot_mut().update(ada.state(State::Success));`

const PLAIN = `import { mountBotijo } from 'botijo'

const host = document.querySelector('#avatar')
const botijo = mountBotijo(host, { name: 'ada', size: 96 })

botijo.update({ state: 'thinking' })
host.addEventListener('click', () => botijo.play('spin'))`

const SERVER = `import { renderBotijo } from 'botijo'

app.get('/avatars/:name', (request, response) => {
  const { name } = request.params

  response.type('svg').send(renderBotijo({ name, size: 256 }))
})`

type Option = readonly [name: string, type: string, does: string]

const OPTIONS: readonly Option[] = [
  ['name', 'string', 'Any text. The same name always gives the same botijo.'],
  ['state', 'State', 'What it is doing. One of 25, or one of yours.'],
  ['shape', 'Shape', 'One of 18 bodies, or one of yours. Comes from the name.'],
  [
    'color',
    'Color | #hex | [a, b]',
    'A colour name, any hex, or two of them. Comes from the name.',
  ],
  ['eyes', 'Eyes', 'One of 6 pairs. Comes from the name.'],
  ['finish', 'Finish', 'What it is made of. Gloss unless you say otherwise.'],
  ['badge', 'Badge', 'A dot or sign. Use none to hide the badge of a state.'],
  [
    'badgeCorner',
    'BadgeCorner',
    'The corner it follows. Top right by default.',
  ],
  ['badgeColor', 'Color | #hex', 'Override the colour of the badge.'],
  ['size', 'number | string', 'Pixels, or any CSS length. 64 by default.'],
  ['animate', "boolean | 'hover'", 'Always, never, or under the pointer.'],
  ['follow', 'boolean', 'Looks at the pointer wherever it goes.'],
  [
    'lookAt',
    '{ x, y } | Element',
    'Looks at a point of the window or an element, or asks a function.',
  ],
  ['interactive', 'boolean', 'Perks up on hover and gives way when pressed.'],
  ['shadow', 'boolean', 'Leaves room for a shadow under it.'],
  ['level', 'number | () => number', 'Loudness, from 0 to 1.'],
  ['speed', 'number', 'Playback speed.'],
  ['label', 'string', 'Name for screen readers. Without it, it is decoration.'],
]

interface SpinProps {
  readonly children: ReactNode
}

const Spin = ({ children }: SpinProps): ReactElement => {
  const moving = useContext(Moving)

  return (
    <button
      type="button"
      className="spin"
      disabled={!moving}
      aria-label="Spin the botijo"
      onClick={(event) => {
        event.currentTarget
          .querySelector<BotijoElement>('svg, canvas')
          ?.play('spin')
      }}
    >
      {children}
    </button>
  )
}

const ISLANDS = {
  vue: () => import('../islands/vue.ts'),
  svelte: () => import('../islands/svelte.ts'),
  solid: () => import('../islands/solid.ts'),
  preact: () => import('../islands/preact.ts'),
  rust: () => import('../islands/rust.ts'),
}

const TABS = [
  {
    name: 'React',
    content: (
      <div className="recipe">
        <Code label="React example">{REACT}</Code>
        <figure>
          <Spin>
            <Bot name="react" size="100%" interactive follow />
          </Spin>
          <figcaption>This one runs on React</figcaption>
        </figure>
      </div>
    ),
  },
  {
    name: 'Vue',
    content: (
      <div className="recipe">
        <Code label="Vue example">{VUE}</Code>
        <figure>
          <Spin>
            <Island load={ISLANDS.vue} />
          </Spin>
          <figcaption>This one runs on Vue</figcaption>
        </figure>
      </div>
    ),
  },
  {
    name: 'Svelte',
    content: (
      <div className="recipe">
        <Code label="Svelte example">{SVELTE}</Code>
        <figure>
          <Spin>
            <Island load={ISLANDS.svelte} />
          </Spin>
          <figcaption>This one runs on Svelte</figcaption>
        </figure>
      </div>
    ),
  },
  {
    name: 'Solid',
    content: (
      <div className="recipe">
        <Code label="Solid example">{SOLID}</Code>
        <figure>
          <Spin>
            <Island load={ISLANDS.solid} />
          </Spin>
          <figcaption>This one runs on Solid</figcaption>
        </figure>
      </div>
    ),
  },
  {
    name: 'Preact',
    content: (
      <div className="recipe">
        <Code label="Preact example">{PREACT}</Code>
        <figure>
          <Spin>
            <Island load={ISLANDS.preact} />
          </Spin>
          <figcaption>This one runs on Preact</figcaption>
        </figure>
      </div>
    ),
  },
  {
    name: 'Rust',
    content: (
      <div className="recipe">
        <Code label="Rust example">{RUST}</Code>
        <figure>
          <Spin>
            <Island load={ISLANDS.rust} />
          </Spin>
          <figcaption>This one runs on Rust</figcaption>
        </figure>
      </div>
    ),
  },
  {
    name: 'JavaScript',
    content: (
      <div className="recipe">
        <Code label="JavaScript example">{PLAIN}</Code>
        <figure>
          <Spin>
            <Bot name="javascript" size="100%" interactive follow />
          </Spin>
          <figcaption>No framework needed</figcaption>
        </figure>
      </div>
    ),
  },
  {
    name: 'Server',
    content: (
      <div className="recipe">
        <Code label="Server example">{SERVER}</Code>
        <figure>
          <Bot name="server" size="100%" animate={false} />
          <figcaption>A still drawing, ready for any image tag</figcaption>
        </figure>
      </div>
    ),
  },
]

const FACTS: readonly (readonly [title: string, text: string])[] = [
  [
    'It rests when nobody looks',
    'Botijos off screen stop working. All of them share one clock, and big crowds take turns.',
  ],
  [
    'It asks before moving',
    'People who prefer reduced motion get a still pose that says the same.',
  ],
  [
    'It is there from the first byte',
    'Every framework renders it on the server and picks it up without a flash.',
  ],
  [
    'It is only SVG',
    'No canvas, no images, no stylesheet to import. Sharp at any size and fine with a strict CSP.',
  ],
]

export const Start = ({
  framework,
}: {
  readonly framework: Selection
}): ReactElement => {
  return (
    <section className="start" id="start">
      <div className="command">
        <h2>Get started</h2>
        <div className="install-choices">
          <Install framework={TABS[framework[0]]!.name} />
          <AgentPrompt framework={TABS[framework[0]]!.name} />
        </div>
      </div>
      <Tabs label="Framework" tabs={TABS} selection={framework} />
      <details id="options">
        <summary>All {OPTIONS.length} options</summary>
        <table>
          <thead>
            <tr>
              <th scope="col">Option</th>
              <th scope="col">Type</th>
              <th scope="col">What it does</th>
            </tr>
          </thead>
          <tbody>
            {OPTIONS.map(([name, type, does]) => (
              <tr key={name}>
                <th scope="row">
                  <code>{name}</code>
                </th>
                <td>
                  <code>{type}</code>
                </td>
                <td>{does}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </details>
      <dl className="good">
        {FACTS.map(([title, text]) => (
          <div key={title}>
            <dt>{title}</dt>
            <dd>{text}</dd>
          </div>
        ))}
      </dl>
    </section>
  )
}
