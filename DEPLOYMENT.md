# Running gw2rpc.info with Docker

Two small containers: `site` serves the website with nginx, `live` is the [position service](live/README.md) for the live map. The web server that already runs on the server takes care of HTTPS and forwards everything to `site`, which passes `/api/live/` on to `live`.

Whenever something changes on `master`, GitHub builds and tests both images, publishes them, and lets the server pull and start them over SSH.

## Setting it up

1. Install Docker, and put two files on the server that only root can change:

   ```
   sudo apt install docker.io docker-compose
   sudo install -d /opt/gw2rpc
   sudo install -m 644 compose.yml /opt/gw2rpc/compose.yml
   sudo install -m 755 docker/gw2rpc-deploy /usr/local/sbin/gw2rpc-deploy
   ```

   Allow the user that GitHub logs in with to start the script, but nothing else. In `/etc/sudoers.d/gw2rpc-deploy` (edit it with `visudo -f`):

   ```
   ci_deploy ALL=(root) NOPASSWD: /usr/local/sbin/gw2rpc-deploy ""
   ```

   And in front of the key in `~ci_deploy/.ssh/authorized_keys`:

   ```
   command="sudo /usr/local/sbin/gw2rpc-deploy",restrict ssh-ed25519 AAAA...
   ```

   Do not add that user to the group `docker`, which would give them the rights of root. The secrets `SSH_HOST`, `SSH_PORT`, `SSH_USER` and `SSH_KEY` on GitHub are used to log in.

   If port 8080 is taken, write another one into `/opt/gw2rpc/.env`, for example `PORT=8085`.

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

3. Merge to `master`. This starts the containers. The last step of the workflow fails until the web server forwards to them, so do both shortly after one another. Then check the result:

   ```
   curl https://gw2rpc.info/api/v2/registry
   curl https://gw2rpc.info/api/live/players
   ```

## Updating

This happens by itself with every merge to `master`. The new images are pulled first, so the website is only gone for a moment.

Changes to `compose.yml` and `docker/gw2rpc-deploy` are the exception. Install them on the server by hand, as in the first step, so that nobody can change them through GitHub.

## Going back

Every version also has a tag like `sha-1a2b3c4`. To go back to one, write `SITE_TAG=sha-1a2b3c4` or `LIVE_TAG=sha-1a2b3c4` into `/opt/gw2rpc/.env` on the server and run `sudo docker compose up -d` in that folder. Later deployments keep that version until you remove the line. If the images are private on GitHub, make them public under *Package settings > Change visibility* first, or log in with `docker login ghcr.io`.

A restart of `live` clears the live map for about half a minute, until the clients have sent new positions.
