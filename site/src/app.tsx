import type { ReactElement, ReactNode } from 'react'
import { Children, Suspense, useEffect, useState } from 'react'
import { useReducedMotion } from './calm.ts'
import { travel } from './journey.ts'
import { Moving } from './parts/bot.tsx'
import { Finishes } from './sections/finishes.tsx'
import { Footer } from './sections/footer.tsx'
import { Hero } from './sections/hero.tsx'
import { Link } from './sections/link.tsx'
import { Look } from './sections/look.tsx'
import { Maker } from './sections/maker.tsx'
import { Names } from './sections/names.tsx'
import { Nav } from './sections/nav.tsx'
import { Rust } from './sections/rust.tsx'
import { Sculptor } from './sections/sculptor.tsx'
import { Staff } from './sections/staff.tsx'
import { Start } from './sections/start.tsx'
import { States } from './sections/states.tsx'
import { Uses } from './sections/uses.tsx'
import { Voice } from './sections/voice.tsx'

/** Each one wakes up on its own, so the page can answer in between. */
const OneByOne = ({ children }: { children: ReactNode }): ReactNode => {
  return Children.map(children, (child) => <Suspense>{child}</Suspense>)
}

export const App = (): ReactElement => {
  const [name, setName] = useState('ada')
  const [playing, setPlaying] = useState(true)
  const framework = useState(0)
  const reduced = useReducedMotion()
  const moving = playing && !reduced

  useEffect(() => {
    if (moving) return travel()

    document.documentElement.toggleAttribute('data-paused', true)

    return () => document.documentElement.removeAttribute('data-paused')
  }, [moving])

  return (
    <Moving value={moving}>
      <header className="hero" id="top">
        <Nav moving={moving} onMoving={setPlaying} />
        <Hero onSelect={framework[1]} />
        <div id="drop" aria-hidden="true" />
      </header>
      <main>
        <OneByOne>
          <Names name={name} onName={setName} />
          <States name={name} />
          <Finishes name={name} />
          <Uses />
          <Look />
          <Maker name={name} framework={framework} />
          <Sculptor />
          <Voice name={name} />
          <Link name={name} />
          <Rust name={name} />
          <Start framework={framework} />
          <Staff />
        </OneByOne>
      </main>
      <Suspense>
        <Footer />
      </Suspense>
    </Moving>
  )
}
