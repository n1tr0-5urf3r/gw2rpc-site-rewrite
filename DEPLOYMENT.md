# Running gw2rpc.info with Docker

Two small containers: `site` serves the website with nginx, `live` is the [position service](live/README.md) for the live map. The web server that already runs on the server takes care of HTTPS and forwards everything to `site`, which passes `/api/live/` on to `live`.

GitHub builds, tests and publishes both images whenever something changes on `master`.

## Setting it up

1. Copy [`compose.yml`](compose.yml) to a folder on the server, for example `/opt/gw2rpc`. Nothing else from this repository is needed. Start it there:

   ```
   docker compose up -d
   curl http://127.0.0.1:8080/api/v2/build
   curl http://127.0.0.1:8080/api/live/health
   ```

   If port 8080 is taken, write another one into a file named `.env`, for example `PORT=8085`.

2. Forward the domain to it. Keep the lines for HTTPS and certificates, and replace those that serve files. The access log leaves out requests that contain or belong to positions and names of players.

   **nginx**

   ```nginx
   # Outside of the server block
   map $uri $gw2rpc_log {
       ~^/(api/live/|copy-paste) 0;
       default                   1;
   }

   # Inside of the server block for gw2rpc.info
   access_log /var/log/nginx/access.log combined if=$gw2rpc_log;

   location / {
       proxy_pass http://127.0.0.1:8080;
       proxy_set_header Host            $host;
       proxy_set_header X-Forwarded-For $remote_addr;
   }
   ```

   **Apache** (needs `sudo a2enmod proxy proxy_http`)

   ```apache
   ProxyPass        / http://127.0.0.1:8080/
   ProxyPassReverse / http://127.0.0.1:8080/
   ProxyPreserveHost On

   SetEnvIf Request_URI "^/(api/live/|copy-paste)" no-log
   CustomLog ${APACHE_LOG_DIR}/access.log combined env=!no-log
   ```

   Remove a `Referrer-Policy: same-origin` header for this domain, or the video on the home page does not play.

3. Check the result:

   ```
   curl https://gw2rpc.info/api/v2/registry
   curl https://gw2rpc.info/api/live/players
   ```

**After the very first publication,** the images are private. Make both public once on GitHub under *Packages > gw2rpc-site / gw2rpc-live > Package settings > Change visibility*, or the server cannot download them without logging in.

Once the server uses the containers, delete `.github/workflows/deploy.yml`. It still copies the files to the old web folder over SSH.

## Updating

```
docker compose pull && docker compose up -d
```

Every version also has a tag like `sha-1a2b3c4`. To go back to one, write `SITE_TAG=sha-1a2b3c4` or `LIVE_TAG=sha-1a2b3c4` into `.env` and run the command again.

A restart of `live` clears the live map for about a minute, until the clients have sent new positions.
