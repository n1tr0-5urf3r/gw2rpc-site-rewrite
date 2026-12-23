# Position service for the live map

Collects the in-game positions of players who share them and hands them to <https://gw2rpc.info/map>. Written in Rust, runs as a small Docker container.

## Privacy

- Positions are kept in memory only. Nothing about players is stored or logged, and a restart clears everything.
- Others see a position 30 seconds late and rounded to about 30 metres. The service itself keeps no more than it needs for that delay.
- Players who send nothing for 90 seconds, leave, or enter a map that is not on the list disappear at once.
- Only open world maps and cities are accepted (`site/data/live-maps.json`). WvW, PvP, instances and guild halls are not.
- The name of a character is only sent and shown if the player turned that on as well. It has to follow the rules of the game for names, but nobody checks whether it is really theirs.
- A client identifies itself with a random secret that others never see.
- Addresses are used only to limit requests, for one minute, and are not connected to positions.

Positions come from the clients and cannot be verified, so somebody could send made-up ones.

## Installing

It runs next to the website, see [DEPLOYMENT.md](../DEPLOYMENT.md).

## Interface

| Request | Purpose |
|---|---|
| `POST /api/live/position` | Shares a position. Clients send every 10 seconds |
| `POST /api/live/leave` | Stops sharing at once| Stops sharing at once. Body: `{"id": "..."}` |
| `GET /api/live/players` | Everything the map shows, renewed every 5 seconds |
| `GET /api/live/health` | Answers `ok` |

```json
{
  "id": "32 random hexadecimal digits, new for each session",
  "map": 15, "x": 44000.0, "y": 29000.0,
  "profession": 1, "specialization": 27, "mount": 5, "commander": false,
  "name": "Logan Thackeray"
}
```

`x` and `y` are continent coordinates, the others are ids from the game. `name` is optional. Answers: `204` accepted, `422` not allowed on this map, `429` too many requests, `503` full.

## Development

```
cargo test
cargo clippy --all-targets -- -D warnings
cargo run
```

To try out both containers together, run this in the root of the repository:

```
export SITE_TAG=test LIVE_TAG=test
docker build -f docker/Dockerfile -t ghcr.io/n1tr0-5urf3r/gw2rpc-site:test .
docker build -f live/Dockerfile -t ghcr.io/n1tr0-5urf3r/gw2rpc-live:test .
bash tools/check-container.sh
```

`/map?demo` on the website shows made-up players and needs no service. New maps: run `tools/update-live-maps.sh`, and push the change.
