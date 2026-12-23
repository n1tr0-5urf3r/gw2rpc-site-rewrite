import { artUrl, renderStatus } from './status-card.js'

const SECONDS_PER_SCENE = 7

const scenes = [
  { label: 'Exploring Grothmar Valley', image: '1330', place: 'Grothmar Valley', state: 'on raptor in Grothmar Valley', name: 'Hánara', tag: 'nFIX', spec: 'Dragonhunter', elapsed: 312, poi: '[&BA4MAAA=]' },
  { label: 'Fighting Deimos', image: 'deimos', place: 'Deimos', state: 'fighting Deimos', name: 'Nèevo', tag: 'nFIX', spec: 'Spellbreaker', elapsed: 264, commander: true, combat: true },
  { label: 'Visiting Seitung Province', image: '1442', place: 'Seitung Province', state: 'on skyscale in Seitung Province', name: 'Nèevo', tag: 'DoD', spec: 'Troubadour', elapsed: 1507, poi: '[&BJ4MAAA=]' },
  { label: 'Fighting Arkk', image: 'arkk', place: 'Fractals of the Mists', state: 'fighting Arkk in Shattered Observatory', name: 'Berthilde S M', spec: 'Scourge', elapsed: 71, combat: true },
  { label: 'Exploring Starlit Weald', image: '1593', place: 'Starlit Weald', state: 'on warclaw in Starlit Weald', name: 'Breaking Suraya', tag: 'One', spec: 'Evoker', elapsed: 623 },
]

const art = document.getElementById('hero-art')
const card = document.getElementById('hero-card')
const list = document.getElementById('scenes')
const pause = document.getElementById('scenes-pause')
const pageStart = Date.now()

let current = 0
let timer
let paused = matchMedia('(prefers-reduced-motion: reduce)').matches

function show(index) {
  current = index
  const scene = scenes[index]

  const next = new Image()
  next.alt = ''
  next.src = `/static/art/large/${scene.image}.webp`
  next.decode().catch(() => {}).then(() => {
    if (current !== index) return
    const previous = [...art.children]
    art.append(next)
    next.getBoundingClientRect() // so that the browser fades in from the start
    next.classList.add('is-shown')
    setTimeout(() => previous.forEach((image) => image.remove()), 1200)
  })

  renderStatus(card, { ...scene, startedAt: pageStart - scene.elapsed * 1000 })
  ;[...list.children].forEach((button, i) => button.setAttribute('aria-pressed', i === index))
}

function schedule() {
  clearInterval(timer)
  if (!paused) timer = setInterval(() => { if (!document.hidden) show((current + 1) % scenes.length) }, SECONDS_PER_SCENE * 1000)
  pause.textContent = paused ? 'Play' : 'Pause'
  pause.setAttribute('aria-label', paused ? 'Play scenes' : 'Pause scenes')
}

scenes.forEach((scene, index) => {
  const button = document.createElement('button')
  button.type = 'button'
  button.title = scene.label
  button.setAttribute('aria-label', scene.label)
  button.style.backgroundImage = `url("${artUrl(scene.image)}")`
  button.addEventListener('click', () => {
    paused = true // The visitor has chosen, so leave it there.
    show(index)
    schedule()
  })
  list.append(button)
})

pause.removeAttribute('aria-pressed')
pause.addEventListener('click', () => { paused = !paused; schedule() })

show(0)
schedule()

// Says how many players are on the live map, as soon as there are any.
fetch('/api/live/players')
  .then((response) => (response.ok ? response.json() : null))
  .then((answer) => {
    const count = answer?.players?.length ?? 0
    if (count > 0) document.getElementById('hero-map-text').textContent = `${count} ${count === 1 ? 'player is' : 'players are'} exploring Tyria right now`
  })
  .catch(() => {})
