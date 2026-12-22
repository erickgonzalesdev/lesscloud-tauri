# lesscloud-tauri

This repository has moved. New work belongs in [suite](https://github.com/erickgonzalesdev/suite), under `panel/`. This repository stays in place.

**Cloud OS** — Rust + Tauri 2 + Svelte 5 rewrite of the cohesive minimal web/cloud suite and management panel. The interface is plain shadcn-svelte from [tauri2-svelte5-shadcn](https://github.com/alysonhower/tauri2-svelte5-shadcn), preset `buFzo9A`, in Geist type and Geist colors. Radius stays square.

The panel is the system shell. The web surface is primary. The native window is optional.

## Run the panel

```
npm install
npm run build
cargo run -p panel
```

Open http://127.0.0.1:8080. The top bar shows the mode, the name, the message, the host status, and the clock. The homepage is a fixed status dashboard arranged as named blocks: Host, Performance, Network, Services, and Inventory. On a wide page the blocks sit in a grid; on a narrow page they stack. CPU, memory, and disk percents also show a text bar. `:` opens the command bar at the bottom, Escape closes it, `f` shows hints, and `j`/`k` move the selection. Pages open by command.

Northline is command-first. `:build` runs Hugo into the site preview, `:preview` reloads or toggles the inline pane, and `:set`, `:get`, and `:fields` edit site fields. Keys such as `b` and `p` run those same commands. Hugo must be on the host; the panel image includes it.

For UI work, run the panel and Vite together:

```
cargo run -p panel
npm run dev
```

The panel is the host for suite services. When the Docker socket is reachable, deploy creates a container, publishes the port, mounts the volume, and writes `compose.yaml` beside the service. When Docker is not available, the same services run as supervised processes. lessorg, Northline, trainer, and grid-synth start with the panel. Set `LESSCLOUD_INSTALL=grid-synth` before the first start to install only that app. `:install lessorg` adds another catalog app later.

Run one catalog app by itself:

```
LESSCLOUD_DEV=1 PORT=9104 PANEL_DIST=dist LESSCLOUD_DATA=/tmp/grid-synth cargo run -p panel -- --service grid-synth
```

Open http://127.0.0.1:9104/grid-synth. The app serves its own page. `:grid-synth` on the panel opens the service page. `:launch grid-synth` opens the app in a new tab. `:deploy id image port` creates a service. `o`, `s`, `x`, and `r` open `launch`, `start`, `stop`, and `restart` and wait for a service. Enter with no service name uses the selected service. Escape leaves the command unfinished. The service page shows logs and the compose file. App data lives under `storage/data/services`, or `LESSCLOUD_DATA`. Storage and network are read from this machine. Mount `/var/run/docker.sock` to use the Docker engine. A service container listens on every interface so the published port answers; a supervised process stays on loopback.

```
npm test
```

## Railway test deploy

The panel is a web service. Railway builds the `Dockerfile` and sends traffic to the port in `PORT`. `/up` is the health check.

A release build enforces the license. For this test deploy, set `LESSCLOUD_DEV=1` until a license key is in place. The same image can move to a Hetzner machine later.

```
docker build -t lesscloud .
docker run --rm -p 8080:8080 -e PORT=8080 -e LESSCLOUD_DEV=1 lesscloud
```

## License check

Development builds bypass the license check. Set `LESSCLOUD_LICENSE_ENFORCE=1` to require `LESSCLOUD_LICENSE_KEY` and `KEYGEN_ACCOUNT_ID`. Release builds enforce the check unless `LESSCLOUD_DEV=1`.

## Related

- Original panel: [lesscloud](https://github.com/erickgonzalesdev/lesscloud)
- Desktop companion: [suite-tauri](https://github.com/erickgonzalesdev/suite-tauri)

See `CONTEXT.md` for the architectural and design context.
