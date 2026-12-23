| `tools/check-container.sh` | Tries out the containers || `tools/check-container.sh`, `tools/deploy.sh` | Try out the containers, and start them on the server |
<div align="center">
  <img src="./site/static/img/logo.png" alt="GW2RPC Logo" width="140"/>

  <h1>gw2rpc.info</h1>

[![Containers](https://github.com/n1tr0-5urf3r/gw2rpc-site-rewrite/actions/workflows/containers.yml/badge.svg)](https://github.com/n1tr0-5urf3r/gw2rpc-site-rewrite/actions/workflows/containers.yml)
</div>

The website of [GW2RPC](https://github.com/Maselkov/GW2RPC), which shows your Guild Wars 2 status on Discord, and the small API its clients use. It is plain HTML, CSS and JavaScript without a build step: the contents of `site` are served as they are.

## Structure

| Path | Purpose |
|---|---|
| `site/index.html` | Home page |
| `site/changelog` | All versions |
| `site/copy-paste` | Opened by the "Closest PoI" button on Discord. Takes `chat_code`, `name` and `character` as query parameters |
| `site/map` | Live map. `/map?demo` shows made-up players |
| `live` | [Position service](live/README.md) for the live map |
| `docker`, `compose.yml` | [Containers](DEPLOYMENT.md) for the website and the position service |
| `site/api/v2` | Registry of maps, bosses and specializations, latest version of the standalone client, support link. Hosted without the `.json` ending |
| `site/static/img` | Images that clients and other pages link to. **Do not move or rename them** |
| `site/static/art` | Small copies of the images of the Discord application, used by the status builder |
| `tools/check.sh` | Checks required files, links and images |
| `tools/update-art.sh` | Fetches new images and map names |
| `tools/update-live-maps.sh` | Updates the maps on which positions can be shared |

## Development

Serve the `site` folder with any web server, for example:

```
python -m http.server --directory site
```

Run the checks with `bash tools/check.sh`. GitHub runs them for every push, and [deploys](DEPLOYMENT.md) `master` if they pass.

**New maps and bosses:** upload the image to the Discord application, add the entry to `site/api/v2/registry.json` and run `bash tools/update-art.sh`.

**New elite specializations:** also add `site/static/img/professions/prof_<name>.png` for raid announcements, and the name to the list at the top of `site/static/js/builder.js`.

**New versions of the Blish HUD module or the Nexus addon:** add them to `site/changelog/index.html`. For the addon, also change the version in its download link in `site/index.html`, because GitHub only has a link to the latest version for the standalone client. The module is installed from within Blish HUD, so its version has to be submitted there.

**New client versions:** add them to `site/changelog/index.html`. Only change `site/api/v2/build.json` once the release is available, because the standalone client then tells everyone to update. The client reads `version`, such as "3.0.0". Version 2.55 and older read `build`, a plain number that has to be above 2.55, such as 3.0.

## Donate

GW2RPC is free and maintained by volunteers. If you find it helpful, please consider supporting development:

[![Donate with PayPal](https://www.paypalobjects.com/en_US/i/btn/btn_donateCC_LG.gif)](https://www.paypal.com/cgi-bin/webscr?cmd=_s-xclick&hosted_button_id=UEBHM63V547KN)

## Legal

This is an unofficial fan project and not affiliated with ArenaNet, NCSOFT or Discord. Artwork by ArenaNet, some of it from the [Guild Wars 2 Wiki](https://wiki.guildwars2.com).

© ArenaNet LLC. All rights reserved. NCSOFT, ArenaNet, Guild Wars, Guild Wars 2, GW2, Heart of Thorns, Path of Fire, End of Dragons, Secrets of the Obscure, Janthir Wilds, Visions of Eternity, and all associated logos, designs, and composite marks are trademarks or registered trademarks of NCSOFT Corporation. All other trademarks are the property of their respective owners.
