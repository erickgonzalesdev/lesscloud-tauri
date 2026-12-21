# Tasks

## 1. Service pages on the panel

- [ ] 1.1 Show the service page for `/grid-synth`, `/lessorg`, `/website-builder`, `/trainer`, and the matching bare commands, and verify those paths no longer render the app interface
- [ ] 1.2 Keep `/apps/<id>` as the same service page, and verify the apps list still opens it
- [ ] 1.3 Add a panel test that an app path serves the panel shell, and verify the test passes

## 2. Each app serves its own page

- [ ] 2.1 Make a catalog process serve that app's page, assets, and API, and verify the published port returns the app interface
- [ ] 2.2 Keep a stopped app reporting that it is stopped, and verify launch and a direct page request both say so
- [ ] 2.3 Document how to run one catalog app by itself, and verify the documented command serves that app's page
- [ ] 2.4 Add a test that a catalog process returns its app page, and verify the test passes

## 3. Launch

- [ ] 3.1 Make `:launch`, Open, and `o` open a running app or service in a new tab and leave the panel tab on the service page, and verify the panel bar stays in the original tab
- [ ] 3.2 Open the published port when the browser can reach it, and verify a local Docker launch of grid-synth opens that port
- [ ] 3.3 On the current Railway test deploy, open the app tab on the panel's public address, and verify that tab shows the app without the panel bar
- [ ] 3.4 Make `:launch` with no name use the selected service, and verify a stopped service stays on the panel and is reported as stopped
- [ ] 3.5 After `:deploy`, show the new service page, and verify launch is a separate step

## 4. Install scope

- [ ] 4.1 Keep a full panel install starting the four catalog services, and verify a fresh panel lists all four
- [ ] 4.2 Let an individual install start only the chosen app, and verify the other catalog apps are absent
- [ ] 4.3 Let a later install add another app without removing the first, and verify both service pages remain
- [ ] 4.4 Add a test for individual install and a later added app, and verify the test passes

## 5. Integration

- [ ] 5.1 Run the panel tests and verify they pass
- [ ] 5.2 On the local Docker panel, open `:grid-synth`, launch grid-synth, and verify the service page and the app tab
- [ ] 5.3 Check the current Railway panel address and verify launch opens an app tab on that address

## Workflow follow-up

- Archive `command-bar-arrow-selection` and `command-bar-enter-selection` before archiving this change.
- Archive this change after review.
