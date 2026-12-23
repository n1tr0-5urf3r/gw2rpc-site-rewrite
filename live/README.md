# Position service for the live map

Collects the positions of players who share them and hands them to <https://gw2rpc.info/map>. Written in Rust, runs as a small Docker container.

## Privacy

- Positions are kept in memory only. Nothing about players is stored or logged, and a restart clears everything.
- Others see a position 60 seconds late and rounded to about 30 metres. The service itself keeps no more than it needs for that delay.
- Players who send nothing for 90 seconds, leave, or enter a map that is not on the list disappear at once.
- Only open world maps and cities are accepted (`site/data/live-maps.json`). WvW, PvP, instances and guild halls are not.
- There are no names. A client identifies itself with a random secret that others never see.
- Addresses are used only to limit requests, for one minute, and are not connected to positions.

Positions come from the clients and cannot be verified, so somebody could send made-up ones.

## Installing on the server

1. Start the container. Run this in the root of the repository:

   ```
   docker compose -f live/compose.yml up -d --build
   curl http://127.0.0.1:8090/api/live/health
   ```

2. Let Apache forward requests to it. Add this to the virtual host of gw2rpc.info. The last three lines keep visitors' addresses out of the access log; adapt the path of the log to the existing line.

   ```apache
   ProxyPass        /api/live/ http://127.0.0.1:8090/api/live/
   ProxyPassReverse /api/live/ http://127.0.0.1:8090/api/live/

   # Replaces the existing CustomLog line
   SetEnvIf Request_URI "^/api/live/" no-log
   CustomLog ${APACHE_LOG_DIR}/access.log combined env=!no-log
   ```

   ```
   sudo a2enmod proxy proxy_http
   sudo apachectl configtest && sudo systemctl reload apache2
   curl https://gw2rpc.info/api/live/players
   ```

The website is deployed on its own and does not touch the container. To update the service, run `git pull` and the first command again.

## Interface

| Request | Purpose |
|---|---|
| `POST /api/live/position` | Shares a position. Clients send every 10 seconds |
| `DELETE /api/live/position` | Stops sharing at once. Body: `{"id": "..."}` |
| `GET /api/live/players` | Everything the map shows, renewed every 5 seconds |
| `GET /api/live/health` | Answers `ok` |

```json
{
  "id": "32 random hexadecimal digits, new for each session",
  "map": 15, "x": 44000.0, "y": 29000.0,
  "profession": 1, "specialization": 27, "mount": 5, "commander": false
}
```

`x` and `y` are continent coordinates, the others are ids from the game. Answers: `204` accepted, `422` not allowed on this map, `429` too many requests, `503` full.

## Development

```
cargo test
cargo clippy --all-targets -- -D warnings
cargo run
```

`/map?demo` on the website shows made-up players and needs no service. New maps: run `tools/update-live-maps.sh`, then rebuild the container.
