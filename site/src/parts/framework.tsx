import type { ReactElement } from 'react'

export const FRAMEWORKS = ['React', 'Vue', 'Svelte', 'Solid', 'Preact', 'Rust']

const LOGOS: Readonly<Record<string, ReactElement>> = {
  React: (
    <g stroke="currentColor" strokeWidth="1.2" fill="none">
      <ellipse cx="12" cy="12" rx="11.3" ry="4.24" />
      <ellipse
        cx="12"
        cy="12"
        rx="11.3"
        ry="4.24"
        transform="rotate(60 12 12)"
      />
      <ellipse
        cx="12"
        cy="12"
        rx="11.3"
        ry="4.24"
        transform="rotate(-60 12 12)"
      />
      <circle cx="12" cy="12" r="2.15" fill="currentColor" stroke="none" />
    </g>
  ),
  Vue: (
    <>
      <path fill="currentColor" d="M0 1.6h9.3L12 6.25l2.7-4.65H24L12 22.4Z" />
      <path fill="var(--vue)" d="M4.8 1.6h4.5L12 6.25l2.7-4.65h4.5L12 14Z" />
    </>
  ),
  Svelte: (
    <>
      <path
        fill="currentColor"
        d="M3.1 13.3A6.7 6.7 0 0 1 5.3 4.6l5.6-3.5A7.2 7.2 0 0 1 20.7 3a6.7 6.7 0 0 1 .2 7.7 6.7 6.7 0 0 1-2.2 8.7l-5.6 3.5a7.2 7.2 0 0 1-9.8-1.9 6.7 6.7 0 0 1-.2-7.7Z"
      />
      <path
        d="M17.9 7a3 3 0 0 0-4.6-2.4L7.7 8.2a2.8 2.8 0 1 0 3 4.7l2.6-1.8a2.8 2.8 0 1 1 3 4.7l-5.6 3.6A3 3 0 0 1 6.1 17"
        fill="none"
        stroke="var(--cutout)"
        strokeWidth="2.8"
        strokeLinecap="round"
      />
    </>
  ),
  Solid: (
    <g fill="currentColor">
      <path opacity=".65" d="M4.6 7 7 3C9.6-1.7 19 2 24 5.5l-2.7 4.6Z" />
      <path d="M21.3 10.1C16.6 6.6 8.1 3.2 4.9 6.8 2.3 10 6.8 14.9 12 13.2Z" />
      <path
        fill="var(--solid)"
        d="M0 18.4 3 13l9.5-3c4.9-1.6 9.6 2.2 7.4 6.1l-3 5.2Z"
      />
      <path d="m0 18.4 9.4-3.1c7.4-2.4 11.5 6.1 4.8 7.6C8 24.4 0 18.4 0 18.4Z" />
    </g>
  ),
  Preact: (
    <>
      <path fill="currentColor" d="m12 0 10.4 6v12L12 24 1.6 18V6Z" />
      <g fill="none" stroke="var(--cutout)" strokeWidth="1.15">
        <ellipse cx="12" cy="12" rx="8.7" ry="3" transform="rotate(32 12 12)" />
        <ellipse
          cx="12"
          cy="12"
          rx="8.7"
          ry="3"
          transform="rotate(-32 12 12)"
        />
      </g>
      <circle fill="var(--cutout)" cx="12" cy="12" r="1.6" />
    </>
  ),
  Rust: (
    <>
      <path
        fill="currentColor"
        d="M10.58 2.2L11.03 0.04A12 12 0 0 1 12.97 0.04L13.42 2.2A9.9 9.9 0 0 1 14.97 2.56L14.97 2.56L16.32 0.8A12 12 0 0 1 18.06 1.64L17.53 3.79A9.9 9.9 0 0 1 18.78 4.78L18.78 4.78L20.75 3.79A12 12 0 0 1 21.96 5.3L20.54 7A9.9 9.9 0 0 1 21.24 8.44L21.24 8.44L23.45 8.39A12 12 0 0 1 23.88 10.28L21.87 11.2A9.9 9.9 0 0 1 21.87 12.8L21.87 12.8L23.88 13.72A12 12 0 0 1 23.45 15.61L21.24 15.56A9.9 9.9 0 0 1 20.54 17L20.54 17L21.96 18.7A12 12 0 0 1 20.75 20.21L18.78 19.22A9.9 9.9 0 0 1 17.53 20.21L17.53 20.21L18.06 22.36A12 12 0 0 1 16.32 23.2L14.97 21.44A9.9 9.9 0 0 1 13.42 21.8L13.42 21.8L12.97 23.96A12 12 0 0 1 11.03 23.96L10.58 21.8A9.9 9.9 0 0 1 9.03 21.44L9.03 21.44L7.68 23.2A12 12 0 0 1 5.94 22.36L6.47 20.21A9.9 9.9 0 0 1 5.22 19.22L5.22 19.22L3.25 20.21A12 12 0 0 1 2.04 18.7L3.46 17A9.9 9.9 0 0 1 2.76 15.56L2.76 15.56L0.55 15.61A12 12 0 0 1 0.12 13.72L2.13 12.8A9.9 9.9 0 0 1 2.13 11.2L2.13 11.2L0.12 10.28A12 12 0 0 1 0.55 8.39L2.76 8.44A9.9 9.9 0 0 1 3.46 7L3.46 7L2.04 5.3A12 12 0 0 1 3.25 3.79L5.22 4.78A9.9 9.9 0 0 1 6.47 3.79L6.47 3.79L5.94 1.64A12 12 0 0 1 7.68 0.8L9.03 2.56A9.9 9.9 0 0 1 10.58 2.2Z M12 4A8 8 0 1 0 12 20A8 8 0 1 0 12 4Z"
      />
      <path
        d="M5 7.6h8.2a2.55 2.55 0 0 1 0 5.1H9.3m0-5.1v8.9m-4.1 0h6.6m.8-3.8c2.6 0 1.7 3.8 3.9 3.8h2.3"
        fill="none"
        stroke="currentColor"
        strokeWidth="2.2"
        strokeLinejoin="round"
      />
    </>
  ),
  JavaScript: (
    <>
      <rect width="24" height="24" rx="3" fill="currentColor" />
      <path
        d="M11 10v8q0 4.8-4.6 1m14-8c-2.3-2.7-6.8-.6-4.6 2.4 1.2 1.7 5.8 1.4 5 5-.6 2.7-4.8 3-6.4.2"
        stroke="var(--letters)"
        fill="none"
        strokeWidth="2"
      />
    </>
  ),
  Server: (
    <g stroke="currentColor" strokeWidth="2" fill="none">
      <rect x="2" y="3" width="20" height="7" rx="2" />
      <rect x="2" y="14" width="20" height="7" rx="2" />
      <path d="M5 6.5h2m-2 11h2" />
    </g>
  ),
}

export const Framework = ({
  name,
}: {
  readonly name: string
}): ReactElement | null => {
  if (!Object.hasOwn(LOGOS, name)) return null

  return (
    <svg
      className={`framework logo-${name.toLowerCase()}`}
      width="1em"
      height="1em"
      aria-hidden="true"
      viewBox="0 0 24 24"
    >
      {LOGOS[name]}
    </svg>
  )
}
