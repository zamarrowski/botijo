import type { ReactElement } from 'react'
import { memo } from 'react'
import { Copy } from './copy.tsx'

const TOKEN =
  /(?<comment>(?<!:)\/\/[^\n]*)|(?<string>'(?:\\.|[^'\\\n])*'|"[^"\n]*")|(?<tag><\/?[A-Za-z]\w*|\/>|(?<![=\s])>)|\b(?<keyword>import|from|const|let|export|default|await|return|async|use|mut|if)\b|(?<attr>[:@]?[\w:-]+)(?==)/g

/** The start of some arguments, and a method. */
const FOLD = /(?<=\()(?![)\s])|(?=\.\w+\()/g

/** Lets a line that does not fit go on there, and not in the middle of a word. */
const fold = (text: string, start: number): (string | ReactElement)[] => {
  const pieces: (string | ReactElement)[] = []
  let end = 0

  for (const { index } of text.matchAll(FOLD)) {
    pieces.push(text.slice(end, index))
    pieces.push(<wbr key={`fold-${start + index}`} />)
    end = index
  }

  return [...pieces, text.slice(end)]
}

const paint = (code: string): (string | ReactElement)[] => {
  const pieces: (string | ReactElement)[] = []
  let end = 0

  for (const match of code.matchAll(TOKEN)) {
    const [kind, text] = Object.entries(match.groups!).find(([, value]) => {
      return value !== undefined
    })!

    pieces.push(...fold(code.slice(end, match.index), end))
    pieces.push(
      <span key={match.index} className={`code-${kind}`}>
        {text}
      </span>,
    )
    end = match.index + match[0].length
  }

  return [...pieces, ...fold(code.slice(end), end)]
}

interface CodeProps {
  readonly children: string
  readonly label: string
}

const Block = ({ children, label }: CodeProps): ReactElement => {
  return (
    <figure
      className={children.includes('\n') ? 'code long' : 'code'}
      aria-label={label}
    >
      <pre tabIndex={0}>
        <code>{paint(children)}</code>
      </pre>
      <Copy text={children} />
    </figure>
  )
}

export const Code = memo(Block)
