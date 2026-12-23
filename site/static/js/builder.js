import { artUrl, renderStatus, specImage } from './status-card.js'

// Elite specializations by profession, in order of release. The registry has no such grouping.
const professions = {
  Guardian: ['Dragonhunter', 'Firebrand', 'Willbender', 'Luminary'],
  Warrior: ['Berserker', 'Spellbreaker', 'Bladesworn', 'Paragon'],
  Engineer: ['Scrapper', 'Holosmith', 'Mechanist', 'Amalgam'],
  Ranger: ['Druid', 'Soulbeast', 'Untamed', 'Galeshot'],
  Thief: ['Daredevil', 'Deadeye', 'Specter', 'Antiquary'],
  Elementalist: ['Tempest', 'Weaver', 'Catalyst', 'Evoker'],
  Mesmer: ['Chronomancer', 'Mirage', 'Virtuoso', 'Troubadour'],
  Necromancer: ['Reaper', 'Scourge', 'Harbinger', 'Ritualist'],
  Revenant: ['Herald', 'Renegade', 'Vindicator', 'Conduit'],
}

const byId = (id) => document.getElementById(id)
const form = byId('builder')
const getJson = async (url) => {
  const response = await fetch(url)
  if (!response.ok) throw new Error(`${url}: ${response.status}`)
  return response.json()
}

const minorWords = new Set(['of', 'the', 'in', 'and'])
const readable = (id) => id.split('_').map((word, i) => (i && minorWords.has(word) ? word : word[0].toUpperCase() + word.slice(1))).join(' ')
const byName = (a, b) => a.name.localeCompare(b.name)
const unique = (places) => [...new Map(places.map((place) => [place.name, place])).values()].sort(byName)

/** Everything that can be shown, taken from the same registry that the clients use. */
function collectPlaces(registry, maps) {
  return {
    Maps: unique(Object.entries(maps).map(([id, name]) => ({ name, image: id, isMap: true, state: `in ${name}` }))),
    'Raids and strikes': unique(Object.values(registry.raids).flat().map(({ id, type }) => (
      { name: readable(id), image: id, state: `${type === 'boss' ? 'fighting' : 'completing'} ${readable(id)}` }))),
    Fractals: unique(registry.fractals.flatMap((fractal) => (fractal.bosses ?? []).map(({ name }) => (
      { name, image: name.toLowerCase().replaceAll('.', '_').replaceAll(' ', '_'), hint: fractal.name, state: `fighting ${name} in ${fractal.name}` })))),
  }
}

/** A radio button that looks like the given content. */
function option(group, value, className, ...content) {
  const label = document.createElement('label')
  const input = document.createElement('input')
  label.className = className
  input.type = 'radio'
  input.name = group
  input.value = value
  label.append(input, ...content)
  return label
}

function picture(src, size) {
  const image = document.createElement('img')
  Object.assign(image, { src, alt: '', width: size, height: size, loading: 'lazy' })
  return image
}

const span = (text) => Object.assign(document.createElement('span'), { textContent: text })
const choose = (group, value) => { for (const input of form.elements[group]) input.checked = input.value === value }
const pick = (list) => list[Math.floor(Math.random() * list.length)]

async function start() {
  const [registry, maps] = await Promise.all([getJson('/api/v2/registry.json'), getJson('/data/maps.json')])
  const places = collectPlaces(registry, maps)
  const all = Object.values(places).flat()
  const specs = Object.entries(professions).flatMap(([profession, elites]) => [profession, ...elites])
  let startedAt = Date.now()
  let lastPlace

  for (const [profession, elites] of Object.entries(professions)) {
    const column = document.createElement('div')
    column.append(...[profession, ...elites].map((spec) => {
      const label = option('spec', spec, 'spec', picture(artUrl(specImage(spec)), 40))
      label.title = spec
      label.firstChild.setAttribute('aria-label', spec)
      return label
    }))
    byId('specs').append(column)
  }

  byId('place-kinds').append(...Object.keys(places).map((kind) => option('kind', kind, 'tab', span(kind))))
  byId('places').append(...all.map((place) => {
    const label = option('place', place.name, 'place', picture(artUrl(place.image), 96), span(place.name))
    label.dataset.kind = Object.keys(places).find((kind) => places[kind].includes(place))
    label.dataset.search = `${place.name} ${place.hint ?? ''}`.toLowerCase()
    return label
  }))
  byId('mounts').append(...['', ...Object.values(registry.mounts)].map((mount) => option('mount', mount, 'chip', span(mount || 'on foot'))))

  function filter() {
    const query = byId('place-search').value.trim().toLowerCase()
    const kind = form.elements.kind.value
    // A search looks through everything, not only the open tab.
    for (const label of byId('places').children) label.hidden = query ? !label.dataset.search.includes(query) : label.dataset.kind !== kind
  }

  function update() {
    const data = new FormData(form)
    const place = all.find((candidate) => candidate.name === data.get('place'))
    if (place !== lastPlace) startedAt = Date.now() - 42_000
    lastPlace = place

    const mount = place.isMap && data.get('mount')
    byId('mount-field').disabled = !place.isMap
    byId('spec-name').textContent = data.get('spec')
    byId('place-name').textContent = place.name
    byId('try-art').style.backgroundImage = `url("${artUrl(place.image)}")`

    renderStatus(byId('builder-card'), {
      name: data.get('name').trim() || 'Your character',
      tag: data.get('tag').trim(),
      spec: data.get('spec'),
      state: (mount ? `on ${mount} ` : '') + place.state,
      image: place.image,
      place: place.name,
      commander: data.has('commander'),
      combat: data.has('combat'),
      startedAt,
    })
  }

  function select({ spec, place, mount }) {
    choose('spec', spec)
    choose('place', place)
    choose('mount', mount)
    choose('kind', Object.keys(places).find((kind) => places[kind].some(({ name }) => name === place)))
    byId('place-search').value = ''
    filter()
    const chosen = byId('places').querySelector('input:checked').parentElement
    byId('places').scrollTop = chosen.offsetTop - byId('places').clientHeight / 2 + chosen.clientHeight / 2
    update()
  }

  form.addEventListener('submit', (event) => event.preventDefault())
  form.addEventListener('input', (event) => (event.target.id === 'place-search' || event.target.name === 'kind' ? filter() : update()))
  byId('surprise').addEventListener('click', () => select({
    spec: pick(specs), place: pick(pick(Object.values(places))).name, mount: pick(['', ...Object.values(registry.mounts)]),
  }))

  select({ spec: 'Firebrand', place: 'Vale Guardian', mount: '' })
}

start().catch((error) => {
  console.error(error)
  form.replaceWith(Object.assign(document.createElement('p'), { textContent: 'The preview could not be loaded. Please try again later.' }))
})
