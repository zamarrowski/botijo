import type { ReactElement, ReactNode } from 'react'
import { useEffect, useState } from 'react'
import { copyText } from '../copy-text.ts'
import { Icon } from './icon.tsx'

interface CopyProps {
  readonly text: string
  readonly command?: boolean
  readonly link?: boolean
  readonly children?: ReactNode
}

export const Copy = ({
  text,
  command = false,
  link = false,
  children,
}: CopyProps): ReactElement => {
  const [status, setStatus] = useState('')
  const [tool] = text.split(' ')
  const label = link
    ? 'Copy link'
    : command
      ? `Copy ${tool} command, ${text}`
      : 'Copy code'

  useEffect(() => {
    if (!status) return undefined

    const timer = setTimeout(() => setStatus(''), 1800)

    return () => clearTimeout(timer)
  }, [status])

  const handleClick = async (): Promise<void> => {
    const value = link ? new URL(text, document.baseURI).href : text
    setStatus((await copyText(value)) ? 'Copied!' : 'Copy failed')
  }

  return (
    <button
      type="button"
      className={command || link ? 'install' : 'copy round-button'}
      aria-label={status ? `${label}. ${status}` : label}
      onClick={() => void handleClick()}
    >
      {link && label}
      {command && (
        <>
          <code>
            <span aria-hidden="true">$ </span>
            {text}
          </code>
          <span className="short-command">Copy {tool} command</span>
        </>
      )}
      <Icon name={status === 'Copied!' ? 'check' : 'copy'} size={19} />
      <span role="status" className="copy-status">
        {status}
      </span>
      {children}
    </button>
  )
}

interface InstallProps extends Pick<CopyProps, 'children'> {
  readonly framework?: string
}

export const Install = ({
  children,
  framework,
}: InstallProps): ReactElement => {
  const tool = framework === 'Rust' ? 'cargo add' : 'npm i'

  return (
    <Copy text={`${tool} botijo`} command>
      {children}
    </Copy>
  )
}
