import type { CSSProperties, ReactElement, ReactNode } from 'react'
import { Fragment, useContext, useEffect, useRef, useState } from 'react'
import { Bot, Moving } from '../parts/bot.tsx'
import { Copy } from '../parts/copy.tsx'
import { Framework } from '../parts/framework.tsx'
import { Word } from '../parts/word.tsx'
import type { Engine } from '../rust/bot.ts'
import { DOTS, loadEngine, ROOM } from '../rust/bot.ts'
import { COG, COG_SIZE, roll } from '../rust/cog.ts'
import type { Room, Visit } from '../rust/visit.ts'
import { portray, visit } from '../rust/visit.ts'
import { shellWord } from '../snippets.ts'
import { useSeen } from '../use-seen.ts'

/** What `botijo ada` takes in a shell, and the rows that it has to jump. */
const COLUMNS = 24
const ROWS = 12
const AIR = 5

const SHELL: Room = {
  state: 'love',
  terminal: { blocks: 'half', ground: '#17171b' },
}
const TUI: Room = {
  state: 'working',
  terminal: { blocks: 'octant', ground: '#1c1a2e' },
}
const APP: Room = { state: 'speaking' }
const ROOMS = [SHELL, TUI, APP]

const LIBRARIES = ['gpui', 'egui', 'iced']
const CREW = [
  ['grace', 'idle'],
  ['linus', 'done'],
  ['alan', 'idle'],
] as const

/** A botijo with teeth, to roll along those of the section. */
const Cog = (): ReactElement => {
  const cog = useRef<HTMLSpanElement>(null)
  const moving = useContext(Moving)

  useEffect(() => (moving ? roll(cog.current!) : undefined), [moving])

  return (
    <span
      className="cog"
      ref={cog}
      style={{ '--cog': COG_SIZE } as CSSProperties}
    >
      <Bot
        name="cog"
        shape={COG}
        color="#e0561b"
        eyes="pill"
        size="100%"
        interactive
      />
    </span>
  )
}

/** The place of the bot in a window. Its canvas has room for the jumps too. */
const Spot = ({ terminal }: Room): ReactElement => {
  const [across, down] = terminal ? DOTS[terminal.blocks] : []
  const style = {
    '--above': terminal ? AIR / ROWS : ROOM,
    '--beside': terminal ? 0 : ROOM,
  } as CSSProperties

  return (
    <span className="spot" style={style}>
      <canvas
        width={across && COLUMNS * across}
        height={down && (ROWS + 2 * AIR) * down}
      />
    </span>
  )
}

interface PaneProps {
  readonly className: string
  readonly room: Room
  /** Whether the bot is there. */
  readonly isHome: boolean
  readonly onCall: (() => void) | undefined
  readonly label: string
  readonly title: ReactNode
  readonly command: string
  readonly children: ReactNode
}

const Pane = ({
  className,
  room,
  isHome,
  onCall,
  label,
  title,
  command,
  children,
}: PaneProps): ReactElement => {
  return (
    <figure className={`pane ${className}`} data-home={isHome}>
      <button
        type="button"
        aria-label={label}
        aria-pressed={isHome}
        disabled={!onCall}
        style={{ background: room.terminal?.ground }}
        onClick={onCall}
      >
        {children}
        <Spot {...room} />
      </button>
      <figcaption>
        <strong>{title}</strong>
        <Copy text={command} command />
      </figcaption>
    </figure>
  )
}

interface RustProps {
  readonly name: string
}

export const Rust = ({ name }: RustProps): ReactElement => {
  const section = useRef<HTMLElement>(null)
  const stage = useRef<HTMLDivElement>(null)
  const guest = useRef<Visit>(null)
  const latest = useRef(name)
  const moving = useContext(Moving)
  const isNear = useSeen(section, true, 0.01)
  const [rust, setRust] = useState<Engine>()
  const [home, setHome] = useState(0)
  const [library, setLibrary] = useState(LIBRARIES[0]!)
  const who = name || 'it'
  const crew = CREW.filter(([mate]) => mate !== name).slice(0, 2)

  useEffect(() => {
    if (isNear) void loadEngine().then(setRust)
  }, [isNear])

  useEffect(() => {
    latest.current = name
    guest.current?.rename(name)
  }, [name])

  useEffect(() => {
    if (!rust) return undefined

    const start = moving ? visit : portray
    const current = start({
      rust,
      stage: stage.current!,
      rooms: ROOMS,
      name: latest.current,
      onMove: setHome,
    })

    guest.current = current

    return () => {
      guest.current = null
      current.stop()
    }
  }, [rust, moving])

  const at = (index: number) => ({
    room: ROOMS[index]!,
    isHome: !moving || home === index,
    onCall: moving ? () => guest.current?.call(index) : undefined,
  })

  return (
    <section className="rust" id="rust" ref={section}>
      <div className="rack" aria-hidden="true">
        <Cog />
      </div>
      <div className="heading">
        <h2>
          Now in{' '}
          <span>
            <Framework name="Rust" />
            Rust
          </span>
        </h2>
        <p>
          The same botijos, in your terminal and your native apps.
          {moving && ` Pick a window and ${who} hops in.`}
        </p>
      </div>
      <div className="windows" ref={stage}>
        <Pane
          {...at(0)}
          className="shell"
          label={`Call ${who} to your shell`}
          title="Your shell"
          command="cargo install botijo-cli"
        >
          <span className="bar">~</span>
          <code>
            <b>$</b> botijo {shellWord(name)} --state {SHELL.state}
          </code>
        </Pane>
        <Pane
          {...at(1)}
          className="tui"
          label={`Call ${who} to your TUI`}
          title="Your TUI"
          command="cargo add botijo-ratatui"
        >
          <span className="board">
            <span className="box">
              <b>crew</b>
              <i>{name}</i>
              <small>{moving && home !== 1 ? 'away' : TUI.state}</small>
              {crew.map(([mate, state]) => (
                <Fragment key={mate}>
                  <i>{mate}</i>
                  <small>{state}</small>
                </Fragment>
              ))}
            </span>
            <span className="box">
              <b>{name}</b>
            </span>
            <span className="keys">
              <b>↑↓</b> choose <b>q</b> quit
            </span>
          </span>
        </Pane>
        <Pane
          {...at(2)}
          className="app"
          label={`Call ${who} to your app`}
          title={
            <>
              Your{' '}
              <Word
                label="Library"
                value={library}
                options={LIBRARIES}
                onChange={setLibrary}
              />{' '}
              app
            </>
          }
          command={`cargo add botijo-${library}`}
        >
          <span className="sidebar">
            <i />
            <i />
            <i />
            <i />
            <i />
          </span>
          <span className="says">Look, no browser!</span>
        </Pane>
      </div>
    </section>
  )
}
