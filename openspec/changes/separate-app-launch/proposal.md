# Proposal

## Why

The panel draws each catalog app inside its own shell, and a catalog process answers the API without serving the app page. A person who wants one app has to take the panel and the other apps with it.

## What Changes

- **BREAKING** An app path, and the bare app command, show that service's page on the panel. The panel no longer draws the app interface.
- `:launch`, Open, and `o` open the running app or service in a new tab. The panel tab stays on the service page.
- The new tab shows the app's own interface and keys, without the panel bar.
- On a Docker host, launch opens the published port when that port is reachable. On the current Railway test deploy, launch opens a tab on the panel's public address, and that tab shows the app.
- A stopped service stays on the panel and is reported as stopped.
- Each catalog app can run by itself, self-hosted or local, and serves its own page and data.
- For now, a full panel install starts lessorg, Northline, trainer, and grid-synth with the panel. An individual install starts only the chosen app. Another app can be installed later.
- After deploy, the panel shows the new service page. Launch is a separate step.
- `:launch` with no name launches the selected service.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `panel-shell`: App paths and bare app commands stay on the service page. Launch opens a new tab.
- `service-host`: Catalog apps serve their own pages. A panel install can start the full catalog or only the installed apps. Launch uses the published port when it is reachable, and the panel's public address on the current Railway test deploy.
- `grid-synth`: The app serves its own interface and data when it runs alone.
- `lessorg`: The app serves its own interface and data when it runs alone.
- `northline`: The app serves its own interface and data when it runs alone.
- `trainer`: The app serves its own interface and data when it runs alone.

## Impact

- Panel pages, commands, and the Open action.
- Catalog service processes, published ports, and the page each app serves.
- The current Railway test deploy, which has one public panel address and no public app ports.
- `command-bar-arrow-selection` and `command-bar-enter-selection` are implemented and not yet archived. This change keeps arrow highlighting and Enter on the highlighted match, and adds launch.
