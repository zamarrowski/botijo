import type { ReactElement } from 'react'
import { PlainConcepts, Reveni } from '../parts/logos.tsx'
import { Pass } from '../parts/pass.tsx'

export const Staff = (): ReactElement => {
  return (
    <section className="staff" id="staff">
      <div className="hall">
        <div>
          <h2>They already have a job</h2>
          <p>Botijos are on staff at Plain Concepts and Reveni.</p>
        </div>
        <ul>
          <Pass
            className="at-plain-concepts"
            logo={<PlainConcepts />}
            look={{
              name: 'plain-concepts',
              shape: 'squircle',
              color: 'cobalt',
              eyes: 'pill',
            }}
            arrival={1.8}
          />
          <Pass
            className="at-reveni"
            logo={<Reveni />}
            look={{
              name: 'reveni',
              shape: 'pebble',
              color: 'leaf',
              eyes: 'oval',
            }}
            arrival={-1.5}
          />
        </ul>
      </div>
    </section>
  )
}
