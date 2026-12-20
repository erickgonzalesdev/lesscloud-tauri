# lesscloud-tauri

**Cloud OS** — Rust + Tauri 2 + Svelte 5 rewrite of the cohesive minimal web/cloud suite and management panel. The interface is plain shadcn-svelte from [tauri2-svelte5-shadcn](https://github.com/alysonhower/tauri2-svelte5-shadcn), preset `buFzo9A`, in Geist type and Geist colors. Radius stays square.

The panel is the system shell. The web surface is primary. The native window is optional.

## Run the panel

```
npm install
npm run build
cargo run -p panel
```

Open http://127.0.0.1:8080. `/` is the instance directory: Apps, Storage, and Network. The header is that path and the only menu.

For UI work, run the panel and Vite together:

```
cargo run -p panel
npm run dev
```

The panel hosts the first suite apps: lessorg, Northline, trainer, and grid-synth. They are listed in `storage/apps.json`. App data lives in `storage/data`, or `LESSCLOUD_DATA`. Storage and network are read from this machine.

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
