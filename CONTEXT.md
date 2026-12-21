# lesscloud-tauri — Project Context

You are building the **Cloud OS panel and suite** as a Rust + Tauri 2 + Svelte 5 application.

This is the rewrite of the lesscloud vision: a cohesive, minimal, self-hosted web/cloud environment. The panel is the system shell. Apps are tools that run on the instance. The same apps can also run locally under the companion desktop shell (`suite-tauri`).

## Core Idea

A self-hosted instance runs this panel plus a set of apps. The panel manages the server, the services, and the deploy lifecycle. Apps share philosophy, aesthetic, interaction model, and data conventions.

The panel is a simple, suckless, dwm/vim-like full Cloud OS:

- Launcher / homepage for every app and service
- TrueNAS-style system management (storage, networking, identity, monitoring, backups)
- Coolify / Railway-style deploy surface for the suite apps
- Path-as-address navigation; the homepage is a grid of status blocks, and the top bar reports status

## Stack

Based on [tauri2-svelte5-shadcn](https://github.com/alysonhower/tauri2-svelte5-shadcn):

- Tauri 2 for the optional native shell
- Svelte 5 for the UI
- shadcn-svelte components, preset `buFzo9A`, Geist fonts, and Geist colors. No icons unless a control cannot be named in text.
- Rust for core logic, storage, deploy, and system management
- Embedded SQLite for app data (PocketBase-style single-process model where possible)

## Licensing

Fair Core License (FCL) enforced via Keygen.

- Production and released builds check a license key against Keygen.
- Development, local testing, and experimentation bypass the check by default (via an environment variable, compile-time feature flag, or explicit `--dev` mode). This lets you work without managing keys until you are ready.
- The licensing integration is built in from the start so it can be enabled, tested, or switched on at any time without further architectural changes.

## Philosophy (non-negotiable)

1. Justification — every pixel, process, and dependency must earn its place.
2. Typographic dominance — hierarchy from size, weight, and spacing.
3. Restraint — high contrast, limited palette, one accent at most.
4. Content and structure first — the interface frames the work.
5. Progressive enhancement — semantic HTML works; interactivity is added.
6. Tool-like, not product-like — fast, quiet, keyboard-friendly.
7. Single process / low resource where possible — embedded SQLite, one binary, copy a directory to back up.
8. Plain data remains valid — prefer formats a human can read and edit.
9. Cohesion across the suite — same spacing, focus states, and patterns.
10. You own the instance — self-hostable, no required external SaaS.
11. A page's address is its path — header is the short tree and the only menu.

## Backend model (shared with desktop)

The Rust core is a library with two entry points:

- **Cloud**: long-running server process managed by this panel (volume for SQLite, env, domain, TLS, health check, logs).
- **Desktop**: same library linked into the Tauri binary or started as a sidecar; SQLite on the local disk.

The Svelte UI is identical. It talks to the backend over localhost or HTTP. The panel decides where a given app runs; the desktop shell can prefer local or open the remote instance.

## Panel features

- Instance overview
- App/service launcher with status and logs
- Storage, networking, identity
- Monitoring and simple alerts
- Backups / snapshots
- Deploy from Git for suite apps (env vars, persistent volume, domain, health check, one-click redeploy)
- Path-as-address throughout (`Apps / lessorg`, `Deploy / website-builder / Logs`, `Storage / Volumes`)

## What to avoid

- Generic SaaS dashboard aesthetics
- Heavy client frameworks beyond Svelte for the core UI
- Second menus that duplicate the path in the header
- Multi-process fleets when a single process + embedded DB will do
- Treating apps as independent products that merely share a logo

## Decision rule

When in doubt, ask: "Would this feel at home next to the lessweb reader, and does it make the overall Cloud OS more coherent?"

This is the place where the web is rebuilt on better terms — quieter, more precise, and owned.
