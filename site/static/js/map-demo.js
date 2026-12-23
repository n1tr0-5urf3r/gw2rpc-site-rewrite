// Made-up players for /map?demo, in the same format that the position service uses.

const PLAYERS = 600
const NAMES = ['Nèevo', 'Logan Thackeray', 'Zojja', 'Rytlock Brimstone', 'Caithe', 'Eir Stegalkin', 'Marjory Delaqua', 'Kasmeer Meade', 'Taimi', 'Braham Eirsson', 'Rox Whetstone', 'Canach', 'Gorrik', 'Countess Anise', 'Trahearne', 'Phlunt', 'Queen Jennah', 'Almorra Soulkeeper', 'Zafirah', 'Aurene']
const pick = (list) => list[Math.floor(Math.random() * list.length)]

export function createDemo(maps, registry) {
  const ids = Object.keys(maps)
  const popular = ['50', '1155', '1593', '1595', '1442', '15', '1550', '1452', '1052', '1041', '1210']
  const specs = Object.keys(registry.elitespecs)
  const mounts = Object.keys(registry.mounts)

  const players = Array.from({ length: PLAYERS }, (_, id) => {
    const m = Math.random() < 0.45 ? pick(popular) : pick(ids)
    const [west, north, east, south] = maps[m].rect
    // Most players are somewhere in the middle, not at the borders.
    const between = (from, to) => from + (to - from) * (0.15 + 0.7 * Math.random())
    return {
      player: { id, m: Number(m), x: between(west, east), y: between(north, south), p: 1, s: Number(pick(specs)), r: Math.random() < 0.6 ? Number(pick(mounts)) : 0, c: Math.random() < 0.04 ? 1 : 0, ...(NAMES[id] && { n: NAMES[id] }) },
      direction: Math.random() * 2 * Math.PI,
    }
  })

  return async () => {
    const counts = {}
    for (const walker of players) {
      const { player } = walker
      const [west, north, east, south] = maps[player.m].rect
      const distance = player.r ? 170 : 60
      walker.direction += (Math.random() - 0.5) * 1.6
      const x = player.x + Math.cos(walker.direction) * distance
      const y = player.y + Math.sin(walker.direction) * distance
      if (x > west + 80 && x < east - 80 && y > north + 80 && y < south - 80) walker.player = { ...player, x, y }
      else walker.direction += Math.PI
      counts[player.m] = (counts[player.m] ?? 0) + 1
    }
    return { delay: 60, players: players.map(({ player }) => player), maps: counts }
  }
}
