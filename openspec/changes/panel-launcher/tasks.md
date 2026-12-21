# Tasks

## 1. Status bar and number keys

- [x] 1.1 Remove the numbered destinations from the top bar, and verify the bar shows the mode, the name, the host status, and the clock, and does not show `1` through `6`
- [x] 1.2 Stop `1` through `6` from opening pages, and verify pressing `5` leaves the current page in place
- [x] 1.3 Keep the current path on the status line, and verify opening `/storage` by command shows the storage page and that path

## 2. Homepage launcher

- [x] 2.1 Replace the homepage destination rows and service rows with a launcher that stays open, and verify `/` shows the launcher and neither list
- [x] 2.2 Show each command with its short note, and verify the launcher lists `network` with its note and lists grid-synth
- [x] 2.3 Filter the launcher as the person types, and verify typing `net` shows the network command
- [x] 2.4 Run the highlighted launcher command with Enter, and verify Enter on the network command opens the network page
- [x] 2.5 Suggest prefix values in the homepage launcher, and verify `launch` and a space suggests grid-synth
- [x] 2.6 Clear the homepage launcher on Escape, and verify Escape clears typed text, leaves the launcher open, and runs nothing

## 3. Escape on other pages

- [x] 3.1 Close the command bar with Escape on a page other than the homepage, and verify the bar closes and no command runs
- [x] 3.2 Close the command bar with Escape even when the command input is not focused, and verify the bar still closes
- [x] 3.3 Update the panel notes so the top bar, the homepage launcher, and Escape match this behavior, and verify the notes match what the panel does

## 4. Check the panel

- [x] 4.1 Run `npm test` and verify the existing tests pass
- [x] 4.2 On the local panel, open `/` and confirm the launcher, then press Escape on `/storage` with the command bar open and confirm the bar closes
- [ ] 4.3 On the current Railway panel, open `/` and confirm the launcher lists the services on that deploy
- [x] 4.4 Run `openspec validate panel-launcher --strict` and confirm the change validates

## Workflow follow-up

- Archive `command-bar-arrow-selection`, `command-bar-enter-selection`, `separate-app-launch`, and `prefix-command-autocomplete` before archiving this change.
- If `command-keybindings` has been applied, archive it before archiving this change.
- Archive this change after review.
