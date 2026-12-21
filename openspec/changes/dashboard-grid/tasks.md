# Tasks

## 1. Grid of named blocks

- [ ] 1.1 Arrange the homepage dashboard as Host, Performance, Network, Services, and Inventory blocks, and verify `/` shows those five named blocks instead of one unbroken list
- [ ] 1.2 Put Host, Performance, Network, Services, and Inventory readings in their blocks, and verify Host shows name, uptime, load, and CPU count; Performance shows CPU, memory, and disk with text bars; Network shows machine-link rates; Services shows the running count and each service state as text; Inventory shows mount, interface, and engine counts
- [ ] 1.3 Keep the dashboard read-only, and verify activating a service name on `/` leaves the homepage in place
- [ ] 1.4 Place the blocks in more than one column on a wide page and stack them on a narrow page, and verify a wide viewport shows side-by-side blocks and a narrow viewport shows one column
- [ ] 1.5 Update the panel notes so the homepage is described as a grid of status blocks, and verify the notes match that layout

## 2. Check the panel

- [ ] 2.1 Run `npm test` and verify the existing tests pass
- [ ] 2.2 On the local panel, open `/` and confirm the five named blocks, the percent bars, and a machine-link rate, then resize to a narrow width and confirm the blocks stack
- [ ] 2.3 On the current Railway panel, open `/` and confirm the named-block dashboard shows that deploy's host readings and service states
- [ ] 2.4 Run `openspec validate dashboard-grid --strict` and confirm the change validates

## Workflow follow-up

- Archive `command-bar-arrow-selection`, `command-bar-enter-selection`, `separate-app-launch`, `prefix-command-autocomplete`, `command-keybindings`, `panel-launcher`, `rofi-launcher`, and `homepage-dashboard` before archiving this change.
- Archive this change after review.
