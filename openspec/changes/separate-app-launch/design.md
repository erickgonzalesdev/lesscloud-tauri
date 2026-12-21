# Design

## Context

See proposal.md for motivation. Today the panel shell renders lessorg, Northline, trainer, and grid-synth, and forwards only their API paths to a catalog process. That process answers `/up` and the API. Its root path returns 404, even though the panel image already contains the built interface. A Docker host publishes each catalog port. The current Railway test deploy has no Docker socket, runs the same apps as supervised processes, and publishes only the panel address.

`command-bar-arrow-selection` and `command-bar-enter-selection` are implemented and not archived. Archive those before this change, so the command-line requirement already includes arrow highlighting.

## Goals / Non-Goals

**Goals:**

- Keep app paths and bare app commands on the service page.
- Make launch open a separate tab with the app or service itself.
- Let each catalog app serve its own page and run without the other apps.
- Choose the published port when the browser can reach it, and the panel address on the current Railway test deploy.

**Non-Goals:**

- Giving each app its own public domain in this phase.
- A desktop compositor or shell.
- Changing how a song, outline, site, or drill is edited.

## Decisions

### The service page stays on the panel

`/grid-synth`, `/lessorg`, `/website-builder`, and `/trainer` show the same service page as `/apps/<id>`. The panel shell stops rendering the app components. The apps list already opens the service page, and the screenshot path stays valid.

Alternative: leave `/grid-synth` as the in-panel app. That keeps the app inside the panel, which this change removes.

### Each catalog process serves its own interface

A catalog process serves that app's page, assets, and API. Launch can then open the process directly. The same process is what a person runs to self-host one app.

Alternative: keep catalog processes as API-only and have the panel draw the app in the new tab. The new tab would still depend on the panel shell.

### Launch address

The panel returns a launch address for a running service. When the published port is reachable from the browser, that address is the published port. On the current Railway test deploy the app ports are private, so the address is on the panel's public origin and the panel returns the app page for that tab. The panel tab does not navigate away.

A deployed service uses the same rule. Launch opens what that service serves.

Alternative: always proxy through the panel. That hides a reachable app port, which is the address this phase can already use on a Docker host.

### Install scope

For now, a panel with no install choice starts the four catalog services, matching the current full install. An individual install records the chosen app and starts only that service. Installing another app later adds that service and leaves the existing data in place.

Alternative: stop seeding any catalog app until one is chosen. That would change the current full install before a separate installer exists.

## Risks / Trade-offs

- [A browser blocks the new tab] → Launch uses a normal new-tab open from the Open control and from the command line, and the service page stays visible if the tab does not open.
- [The Railway tab shares the panel origin] → That tab serves the app page only. The panel bar stays in the original tab. A later public app domain replaces this address.
- [Existing bookmarks to an app path] → Those paths show the service page. The app itself is reached by launch.

## Migration Plan

Keep existing service records, ports, and volumes. After deploy, replace the in-panel app routes with the service page and make each catalog process serve its interface. Roll back by restoring the previous panel build. Archive the arrow and Enter changes before this one.
