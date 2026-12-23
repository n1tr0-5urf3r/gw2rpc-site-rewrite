import { artUrl, specImage } from './status-card.js'
import { createDemo } from './map-demo.js'

const UPDATE_SECONDS = 10
const TILES = 'https://tiles.guildwars2.com/1/1/{z}/{x}/{y}.jpg'
const WORLD = [81920, 114688] // size of Tyria in continent coordinates
const FULL_ZOOM = 7 // One pixel per unit. The API says 8, but such tiles do not exist.
const PLAYER_ZOOM = 4 // From here on, single players are shown instead of numbers.
const FARTHEST_WALK = 1200 // Units. Markers jump instead of gliding if they moved farther.

const byId = (id) => document.getElementById(id)
const getJson = async (url) => {
  const response = await fetch(url)
  if (!response.ok) throw new Error(`${url}: ${response.status}`)
  return response.json()
}

const [maps, registry] = await Promise.all([getJson('/data/live-maps.json'), getJson('/api/v2/registry.json')])
const isDemo = new URLSearchParams(location.search).has('demo')
const load = isDemo ? createDemo(maps, registry) : () => getJson('/api/live/players')

const map = L.map('map', { crs: L.CRS.Simple, minZoom: 1, maxZoom: FULL_ZOOM + 1, zoomControl: false, attributionControl: false })
const toLatLng = (x, y) => map.unproject([x, y], FULL_ZOOM)
const toBounds = ([west, north, east, south]) => L.latLngBounds(toLatLng(west, north), toLatLng(east, south))
const world = toBounds([0, 0, ...WORLD])

L.control.zoom({ position: 'topright' }).addTo(map)
L.tileLayer(TILES, { minZoom: 1, maxZoom: FULL_ZOOM + 1, maxNativeZoom: FULL_ZOOM, bounds: world, noWrap: true }).addTo(map)
map.setMaxBounds(world.pad(0.15))
map.fitBounds(toBounds([31000, 19000, 63000, 52000]))

const counts = L.layerGroup()
const markers = L.layerGroup()
const names = L.layerGroup()
const shown = new Map() // marker by player id
let current = { players: [], maps: {} }

for (const { name, rect } of Object.values(maps)) {
  const [west, north, east] = rect
  L.tooltip({ permanent: true, direction: 'bottom', className: 'map-name', interactive: false })
    .setLatLng(toLatLng((west + east) / 2, north)).setContent(name).addTo(names)
}

const specOf = (player) => registry.elitespecs[player.s] ?? registry.professions[player.p]

function describe(player) {
  const box = document.createElement('div')
  const title = document.createElement('b')
  title.textContent = player.n ?? specOf(player) ?? 'Player'
  const mount = registry.mounts[player.r]
  if (player.n) box.append(title, `${specOf(player) ?? 'Player'} `)
  else box.append(title)
  box.append(`${mount ? `on ${mount} ` : ''}in ${maps[player.m]?.name ?? "Tyria"}`)
  if (player.c) box.append(document.createElement('br'), 'leading a squad')
  return box
}

/** Markers are only redrawn if this changes. */
const lookOf = (player) => `${specOf(player)} ${player.c} ${player.n}`

function createMarker(player) {
  const spec = specOf(player)
  const image = (name, className = '') => Object.assign(new Image(), { src: artUrl(name), alt: '', className })
  const content = document.createElement('div')
  content.append(image(spec ? specImage(spec) : 'gw2rpclogo'))
  if (player.c) content.append(image('commander_tag', 'tag'))
  // Names come from other people, so they must never be handled as HTML.
  if (player.n) content.append(Object.assign(document.createElement('span'), { className: 'name', textContent: player.n }))
  const marker = L.marker(toLatLng(player.x, player.y), {
    icon: L.divIcon({ className: 'player', iconSize: [34, 34], html: content }),
    alt: player.n ?? spec ?? 'Player',
    zIndexOffset: player.c ? 1000 : 0,
  })
  marker.bindPopup(() => describe(marker.player), { offset: [0, -8] })
  marker.look = lookOf(player)
  return marker
}

/** Shows the players in view. Others are left out, so that a crowded world stays fast. */
function drawPlayers() {
  const view = map.getBounds().pad(0.3)
  const visible = new Map(current.players.filter(({ x, y }) => view.contains(toLatLng(x, y))).map((player) => [player.id, player]))

  for (const [id, marker] of shown) {
    const player = visible.get(id)
    if (player && marker.look === lookOf(player)) continue
    markers.removeLayer(marker) // Not marker.remove(), which leaves it in the group. It would be back after zooming.
    shown.delete(id)
  }

  for (const [id, player] of visible) {
    let marker = shown.get(id)
    if (!marker) {
      marker = createMarker(player).addTo(markers)
      shown.set(id, marker)
    } else {
      const before = marker.player
      const element = marker.getElement()
      const isFar = before.m !== player.m || Math.hypot(before.x - player.x, before.y - player.y) > FARTHEST_WALK
      element.style.transition = isFar ? 'none' : ''
      marker.setLatLng(toLatLng(player.x, player.y))
    }
    marker.player = player
  }
}

function drawCounts() {
  counts.clearLayers()
  for (const [id, count] of Object.entries(current.maps)) {
    const target = maps[id]
    if (!target) continue
    const size = Math.round(24 + 9 * Math.log10(count) * 1.6)
    const [west, north, east, south] = target.rect
    L.marker(toLatLng((west + east) / 2, (north + south) / 2), {
      icon: L.divIcon({ className: 'count', iconSize: [size, size], html: String(count) }),
      title: `${target.name}: ${count}`,
      alt: `${count} players in ${target.name}`,
    }).on('click', () => map.flyToBounds(toBounds(target.rect), { duration: 1.2 })).addTo(counts)
  }
}

function draw() {
  const showPlayers = map.getZoom() >= PLAYER_ZOOM
  map[showPlayers ? 'addLayer' : 'removeLayer'](markers)
  map[showPlayers ? 'addLayer' : 'removeLayer'](names)
  map[showPlayers ? 'removeLayer' : 'addLayer'](counts)
  if (showPlayers) drawPlayers()
  else drawCounts()
}

function drawPanel() {
  const total = current.players.length
  byId('online').textContent = total === 0 ? 'Nobody is sharing their in-game position at the moment.' : `${total.toLocaleString('en')} ${total === 1 ? 'player is' : 'players are'} exploring`
  byId('busiest').replaceChildren(...Object.entries(current.maps).filter(([id]) => maps[id]).sort((a, b) => b[1] - a[1]).slice(0, 6).map(([id, count]) => {
    const button = document.createElement('button')
    button.type = 'button'
    for (const text of [maps[id].name, count]) button.append(Object.assign(document.createElement('span'), { textContent: text }))
    button.addEventListener('click', () => map.flyToBounds(toBounds(maps[id].rect), { duration: 1.2 }))
    const item = document.createElement('li')
    item.append(button)
    return item
  }))
}

/** Lets "neevo" find "Nèevo". */
const simplify = (text) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

function drawResults() {
  const query = simplify(byId('search').value.trim())
  const found = query ? current.players.filter(({ n }) => n && simplify(n).includes(query)).sort((a, b) => a.n.localeCompare(b.n)).slice(0, 8) : []

  const items = found.map((player) => {
    const button = document.createElement('button')
    button.type = 'button'
    button.append(Object.assign(document.createElement('b'), { textContent: player.n }), `${specOf(player) ?? 'Player'} in ${maps[player.m]?.name ?? 'Tyria'}`)
    button.addEventListener('click', () => goTo(player.id))
    const item = document.createElement('li')
    item.append(button)
    return item
  })

  if (query && !found.length) items.push(Object.assign(document.createElement('li'), { textContent: 'Nobody with this name is on the map. Players only appear here if they chose to show their name.' }))
  byId('results').replaceChildren(...items)
}

function goTo(id) {
  const player = current.players.find((candidate) => candidate.id === id)
  if (!player) return
  map.once('moveend', () => shown.get(id)?.openPopup())
  map.flyTo(toLatLng(player.x, player.y), Math.max(map.getZoom(), 6), { duration: 1.2 })
}

async function update() {
  try {
    current = await load()
    drawPanel()
    drawResults()
    draw()
  } catch (error) {
    console.error(error)
    byId('online').textContent = 'The live map cannot be reached right now. It keeps trying.'
  }
}

// Gliding would fight with the zoom animation and with dragging in new markers.
const root = map.getContainer()
map.on('zoomstart', () => root.classList.add('no-glide'))
map.on('zoomend moveend', () => {
  root.classList.add('no-glide')
  draw()
})

byId('search').addEventListener('input', drawResults)
byId('demo').hidden = !isDemo
await update()
setInterval(() => {
  if (document.hidden) return
  root.classList.remove('no-glide')
  update()
}, UPDATE_SECONDS * 1000)
document.addEventListener('visibilitychange', () => { if (!document.hidden) { root.classList.add('no-glide'); update() } })
