import type { ReactElement } from 'react'
import { useState } from 'react'
import { Bot } from '../parts/bot.tsx'
import { CurtainCall } from '../parts/curtain-call.tsx'
import { Icon } from '../parts/icon.tsx'

const REPO = 'https://github.com/zamarrowski/botijo'

export const Footer = (): ReactElement => {
  const [awake, setAwake] = useState(false)

  return (
    <footer>
      <div className="credits">
        <a
          className="back"
          href="#top"
          onPointerEnter={() => setAwake(true)}
          onPointerLeave={() => setAwake(false)}
          onFocus={() => setAwake(true)}
          onBlur={() => setAwake(false)}
        >
          <Bot
            name="botijo"
            shape="cloud"
            color="lilac"
            state={awake ? 'happy' : 'sleeping'}
            size={94}
            shadow
          />
          <span>Back to top</span> <Icon name="up" size={18} />
        </a>
        <div className="project">
          <p>
            Made by <a href="https://x.com/zamarrowski">@zamarrowski</a>.
          </p>
          <p className="resources">
            <a href="./about/">About</a>
            <a href="./contact/">Contact</a>
            <a href="./privacy/">Privacy</a>
          </p>
        </div>
        <p className="resources">
          <a href="./docs/">Docs</a>
          <a href={REPO}>GitHub</a>
          <a href={`${REPO}/blob/main/CHANGELOG.md`}>Changelog</a>
        </p>
      </div>
      <CurtainCall />
    </footer>
  )
}
