import type { ReactElement } from 'react'
import { useContext, useEffect, useState } from 'react'
import { waveAt } from '../flight.ts'
import { AgentPrompt } from '../parts/agent-prompt.tsx'
import { Moving } from '../parts/bot.tsx'
import { Install } from '../parts/copy.tsx'
import { FRAMEWORKS, Framework } from '../parts/framework.tsx'
import { Icon } from '../parts/icon.tsx'
import { Weight } from '../parts/weight.tsx'
import { Wordmark } from '../parts/wordmark.tsx'

const useWave = (): number => {
  const moving = useContext(Moving)
  const [wave, setWave] = useState(0)

  useEffect(() => {
    if (!moving) return undefined

    let current = -1
    const update = (): void => {
      const next = waveAt(scrollY, innerHeight)

      if (next !== current) setWave(next)
      current = next
    }

    update()
    window.addEventListener('scroll', update, { passive: true })
    window.addEventListener('resize', update)

    return () => {
      window.removeEventListener('scroll', update)
      window.removeEventListener('resize', update)
    }
  }, [moving])

  return moving ? wave : 0
}

interface HeroProps {
  readonly onSelect: (index: number) => void
}

export const Hero = ({ onSelect }: HeroProps): ReactElement => {
  const [turn, setTurn] = useState(0)
  const moving = useContext(Moving)
  const wave = useWave()

  return (
    <div className={moving ? 'cover' : 'cover paused'}>
      <div className="poster">
        <Wordmark turn={turn} wave={wave} />
        <div className="intro">
          <p className="lead">
            Living botijos for
            <span className="frameworks">
              {FRAMEWORKS.map((name, index) => (
                <a key={name} href="#start" onClick={() => onSelect(index)}>
                  <Framework name={name} />
                  {name}
                </a>
              ))}
            </span>
          </p>
          <p className="tagline">
            One shape. Two eyes. <span>The rest is how they move.</span>
          </p>
          <div className="calls">
            <a href="#make" className="primary">
              Make a botijo <Icon name="arrow" />
            </a>
            <Install>
              <Weight />
            </Install>
            <span className="sr-only">
              Only 24 kB: the React component, minified and Brotli-compressed.
            </span>
            <AgentPrompt />
          </div>
        </div>
      </div>
      <div className="hero-foot">
        <a className="scroll-cue" href={moving && !wave ? '#drop' : '#names'}>
          {moving && !wave ? 'Scroll to play' : 'Meet the botijos'}
          <Icon name="down" size={17} />
        </a>
        <button
          className="shuffle"
          aria-label="Shuffle botijos"
          type="button"
          onClick={() => setTurn(turn + 1)}
        >
          <Icon name="shuffle" size={18} />{' '}
          <span>
            Shuffle<span> botijos</span>
          </span>
        </button>
      </div>
    </div>
  )
}
