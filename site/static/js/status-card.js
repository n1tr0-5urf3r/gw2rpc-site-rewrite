// Draws a Discord status the way GW2RPC sets it. Used by the hero and the status builder.

const el = (tag, className, text) => {
  const node = document.createElement(tag)
  if (className) node.className = className
  if (text !== undefined) node.textContent = text
  return node
}

const image = (className, src, alt) => {
  const node = el('img', className)
  node.src = src
  node.alt = alt
  return node
}

export const artUrl = (name) => `/static/art/${name}.webp`

/** Discord image name of a specialization, e.g. "prof_dragonhunter". */
export const specImage = (spec) => `prof_${spec.toLowerCase().replaceAll(' ', '')}`

const formatElapsed = (seconds) => {
  const pad = (n) => String(n).padStart(2, '0')
  const h = Math.floor(seconds / 3600), m = Math.floor(seconds / 60) % 60
  return (h ? `${h}:${pad(m)}` : m) + `:${pad(seconds % 60)}`
}

/**
 * @param {HTMLElement} target
 * @param {{name: string, tag?: string, spec: string, state: string, image: string, place: string,
 *          commander?: boolean, combat?: boolean, startedAt: number, poi?: string}} status
 */
export function renderStatus(target, status) {
  const card = el('div', 'status')
  const art = el('div', 'status-art')
  art.append(
    image('status-large', artUrl(status.image), status.place),
    image('status-small', artUrl(status.commander ? 'commander_tag' : specImage(status.spec)), status.commander ? 'Commander' : status.spec),
  )

  const name = status.name + (status.tag ? ` [${status.tag}]` : '')
  const time = el('p', 'status-time')
  time.dataset.startedAt = status.startedAt

  const lines = el('div', 'status-lines')
  lines.append(
    el('p', 'status-game', 'Guild Wars 2'),
    el('p', '', `${status.commander ? 'Commander: ' : ''}${name}${status.combat ? ' ⚔️' : ''}`),
    el('p', '', status.state),
    time,
  )

  const body = el('div', 'status-body')
  body.append(art, lines)
  card.append(el('p', 'status-heading', 'Playing'), body)

  // Drawn as on Discord, but not real buttons here.
  if (status.poi) card.append(el('div', 'status-button', `Closest PoI: ${status.poi}`))

  target.replaceChildren(card)
  tick()
}

function tick() {
  for (const time of document.querySelectorAll('[data-started-at]')) {
    time.textContent = formatElapsed(Math.max(0, Math.floor((Date.now() - time.dataset.startedAt) / 1000)))
  }
}
setInterval(tick, 1000)
