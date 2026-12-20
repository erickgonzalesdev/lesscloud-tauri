# lesscloud-tauri

**Cloud OS** — Rust + Tauri 2 + Svelte 5 rewrite of the cohesive minimal web/cloud suite and management panel.

Based on the [tauri2-svelte5-shadcn](https://github.com/alysonhower/tauri2-svelte5-shadcn) boilerplate.

## What this is

The panel and suite for a self-hosted Cloud OS. It is the system shell for an instance: a suckless, dwm/vim-like launcher that also provides TrueNAS / Coolify / Railway-style system management and deployment for the apps that run on it.

Same apps can run locally (via the companion desktop shell) or on the instance (managed by this panel). The backend logic is shared; only the process lifetime and data location change.

## Stack

- [Tauri 2](https://tauri.app/) — native shell (optional for the panel; the web surface is primary)
- [Svelte 5](https://svelte.dev/) — UI
- [shadcn-svelte](https://next.shadcn-svelte.com/) — components (adapted to the suckless aesthetic)
- Rust — core logic, storage, deploy, system management
- Embedded SQLite (PocketBase-style) for app data

## Licensing

Fair Core License (FCL) enforced via [Keygen](https://keygen.sh/).

- Production builds require a valid license key.
- Development and local experimentation bypass licensing by default (environment flag or build feature) so you can test freely without managing keys.
- The licensing path is fully wired and can be enabled or tested at any time.

## Panel responsibilities

- Instance overview (CPU, memory, disk, network, uptime, health)
- App launcher / services list with start/stop/restart and logs
- Storage (volumes, snapshots, simple backups)
- Networking (interfaces, reverse-proxy, domain/TLS)
- Identity (users, groups, shared auth)
- Deploy surface for suite apps (Git → env → volume → domain → health check → logs)
- Path-as-address navigation; header is the only menu

## Related

- Original vision: [lesscloud](https://github.com/erickgonzalesdev/lesscloud)
- Desktop companion: [suite-tauri](https://github.com/erickgonzalesdev/suite-tauri)
- Template: [tauri2-svelte5-shadcn](https://github.com/alysonhower/tauri2-svelte5-shadcn)

See `CONTEXT.md` for the full architectural and design context.
