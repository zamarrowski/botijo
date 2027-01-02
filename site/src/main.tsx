import { StrictMode } from 'react'
import { flushSync } from 'react-dom'
import { createRoot, hydrateRoot } from 'react-dom/client'
import { registerAgentTools } from './agents.ts'
import { App } from './app.tsx'
import './styles.css'

const root = document.getElementById('root')!

const app = (
  <StrictMode>
    <App />
  </StrictMode>
)

if (root.firstElementChild) hydrateRoot(root, app)
// In development the browser needs the anchor in the DOM before it scrolls.
else if (location.hash) flushSync(() => createRoot(root).render(app))
else createRoot(root).render(app)

void registerAgentTools().catch(() => undefined)
