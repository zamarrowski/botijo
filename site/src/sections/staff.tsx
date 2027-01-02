import type { ReactElement } from 'react'
import {
  Cornercase,
  NativeCode,
  PlainConcepts,
  Reveni,
} from '../parts/logos.tsx'
import { Pass } from '../parts/pass.tsx'

export const Staff = (): ReactElement => {
  return (
    <section className="staff" id="staff">
      <div className="hall">
        <div>
          <h2>They already have a job</h2>
          <p>
            Botijos are on staff at{' '}
            <a href="https://www.plainconcepts.com/">Plain Concepts</a>,{' '}
            <a href="https://www.reveni.com/">Reveni</a>,{' '}
            <a href="https://nativecode.zeryn.pro/">Native Code</a> and{' '}
            <a href="https://usecornercase.dev/">cornercase</a>.
          </p>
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
          <Pass
            className="at-native-code"
            logo={<NativeCode />}
            look={{
              name: 'atlas',
              shape: 'squircle',
              color: '#f76b15',
              eyes: 'block',
              finish: 'plush',
            }}
            arrival={1.4}
          />
          <Pass
            className="at-cornercase"
            logo={<Cornercase />}
            look={{
              name: 'cornercase',
              shape: 'circle',
              color: 'honey',
              eyes: 'pill',
            }}
            arrival={-1.7}
          />
        </ul>
      </div>
    </section>
  )
}
