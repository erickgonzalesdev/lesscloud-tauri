# Tasks

## 1. Current performance readings

- [ ] 1.1 Read current machine CPU use, and verify the overview reports a CPU percent after a second sample
- [ ] 1.2 Read a current receive rate and send rate for each machine link, and verify loopback, Docker bridges, and container links are left out of those rates
- [ ] 1.3 Keep the network page listing every interface, and verify `/network` still shows loopback

## 2. Homepage dashboard

- [ ] 2.1 Replace the homepage launcher with the fixed dashboard, and verify `/` shows host name, uptime, load, CPU count, service states, mount count, interface count, and engine, and does not show the launcher
- [ ] 2.2 Show CPU, memory, and disk percents with a text bar, and verify `/` shows those three bars
- [ ] 2.3 Show machine-link receive and send rates on the dashboard, and verify a container link has no rate on `/`
- [ ] 2.4 Keep dashboard service names as text, and verify activating a service name on `/` leaves the homepage in place
- [ ] 2.5 Open the homepage command bar with `:`, and verify the bar opens at the bottom and Escape closes it without running a command
- [ ] 2.6 Update the panel notes so the homepage is the dashboard and `:` opens the bottom command bar, and verify the notes match that behavior

## 3. Check the panel

- [ ] 3.1 Run `npm test` and verify the existing tests pass
- [ ] 3.2 On the local panel, open `/` and confirm the dashboard, the percent bars, and a machine-link rate, then press `:` and confirm the command bar opens at the bottom
- [ ] 3.3 On the current Railway panel, open `/` and confirm the dashboard shows that deploy's host readings, service states, percent bars, and machine-link rates
- [ ] 3.4 Run `openspec validate homepage-dashboard --strict` and confirm the change validates

## Workflow follow-up

- Archive `command-bar-arrow-selection`, `command-bar-enter-selection`, `separate-app-launch`, `prefix-command-autocomplete`, `command-keybindings`, `panel-launcher`, and `rofi-launcher` before archiving this change.
- Archive this change after review.
