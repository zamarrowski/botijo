import type { BotijoOptions } from 'botijo'
import type { ReactElement } from 'react'
import { SNIPPETS } from '../snippets.ts'
import { Code } from './code.tsx'
import { Install } from './copy.tsx'
import { Icon } from './icon.tsx'
import { Save } from './save.tsx'
import type { Selection } from './tabs.tsx'
import { Tabs } from './tabs.tsx'

interface SnippetsProps {
  readonly options: BotijoOptions
  readonly framework: Selection
}

export const Snippets = ({
  options,
  framework,
}: SnippetsProps): ReactElement => {
  const tabs = Object.entries(SNIPPETS).map(([name, snippet]) => ({
    name,
    content: <Code label={`${name} code`}>{snippet(options)}</Code>,
  }))

  return (
    <div className="snippets">
      <Tabs label="Framework" tabs={tabs} selection={framework} />
      <div className="setup">
        <Install framework={tabs[framework[0]]!.name} />
        <Save options={options} json />
        <a href="#start">
          Get started <Icon name="arrow" size={18} />
        </a>
      </div>
    </div>
  )
}
