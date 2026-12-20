# Proposal

## Why

The panel already runs, but `openspec/specs/` is empty, so later changes have no current-behavior contract to delta against. This change records what the instance does today and keeps the OpenSpec skills in the repo so Cursor can load them.

## What Changes

- Add baseline specs for the behavior the panel, host, and four catalog apps already provide.
- Keep OpenSpec skills in this repository with project scope, so `/openspec` and the other skill names are available to Cursor from the checkout.
- Record planning constraints in `openspec/config.yaml` that an agent cannot infer from the code alone.
- Leave product behavior unchanged. Aspirations in `CONTEXT.md` that the code does not implement, such as VMs, backups, and identity management, stay out of the specs until a later change builds them.

## Capabilities

### New Capabilities

- `license`: When the license check is required, bypassed, and what the instance does when it fails.
- `panel-shell`: Path navigation, the dwm bar, and the vim-style keys and command menu.
- `service-host`: Catalog services, deploy, start, stop, restart, remove, logs, and compose.
- `host-inventory`: Instance overview, mounts, network interfaces, containers, images, and volumes.
- `lessorg`: Outline reading, editing, tags, and the keys that move through it.
- `northline`: Site desk, content, source files, build, and preview.
- `trainer`: Editor and stack drills, key capture, and saved progress.
- `grid-synth`: Pattern editing, instruments, song order, playback, and saved songs.

### Modified Capabilities

- None. The project has no specs yet.

## Impact

- Planning files under `openspec/`.
- Project skill files under `.agents/skills/`, plus `skillsScope: project` in `openspec/config.yaml`.
- No change to the panel, the host, or the app interfaces. Existing `cargo test` and the client routes stay the check that behavior did not move.
