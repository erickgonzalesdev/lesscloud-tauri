# Tasks

## 1. Suggest values after a prefix command

- [x] 1.1 After `launch`, `start`, `stop`, `restart`, `logs`, `compose`, or `remove` and a space, show the services on this host, and verify `:launch ` lists grid-synth and a stopped service is listed for `:stop `
- [x] 1.2 After `install` and a space, show lessorg, website-builder, trainer, and grid-synth, and verify `:install ` lists grid-synth
- [x] 1.3 After `theme` and a space, show light, dark, and system, and verify `:theme ` lists those three choices
- [x] 1.4 Keep command-name matching while the command word is unfinished, and verify `:lau` still matches launch
- [x] 1.5 Filter suggestions by the typed start of the value, and verify `:launch gr` lists grid-synth and hides a service whose name does not start with `gr`
- [x] 1.6 Leave `deploy` and `pull` as typed text, and verify `:pull ` does not replace the image with a suggested value

## 2. Complete and run the highlighted value

- [x] 2.1 Make Tab, Up, and Down put the command and the highlighted value in the command line, and verify Tab on `:launch ` with grid-synth highlighted shows `launch grid-synth`
- [x] 2.2 Run the highlighted value after the person types part of it or moves the highlight, and verify `:launch gr` followed by Enter opens a running grid-synth in a new tab
- [x] 2.3 Keep a bare command on its current behavior, and verify `:launch` and `:launch ` followed by Enter still launch the selected running service, while `:theme` followed by Enter leaves the theme unchanged

## 3. Check the panel

- [x] 3.1 Run `npm test` and verify the existing tests pass
- [x] 3.2 On the local panel, type `:launch ` and confirm the list suggests the host services
- [x] 3.3 On the current Railway panel, type `:launch ` and confirm the list suggests the services on that deploy
- [x] 3.4 Run `openspec validate prefix-command-autocomplete --strict` and confirm the change validates

## Workflow follow-up

- Archive `command-bar-arrow-selection`, `command-bar-enter-selection`, and `separate-app-launch` before archiving this change.
- Archive this change after review.
