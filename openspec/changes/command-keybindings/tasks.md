# Tasks

## 1. Bind keys to commands

- [ ] 1.1 Make a key bound to a complete command run that command immediately and leave the command line closed, and verify a complete bound command runs without opening the command line
- [ ] 1.2 Make a key bound to a prefix command open the command line with that command and a space, and verify the command does not run until it is finished
- [ ] 1.3 Leave a prefix command unfinished on Escape, and verify Escape closes the command line and runs nothing
- [ ] 1.4 Keep bound keys as text while a field is focused, and verify typing `o` in a field enters the letter and does not open launch

## 2. Default service keys

- [ ] 2.1 Make `o` open `launch` and a space and suggest host services, and verify pressing `o` shows grid-synth and opens no tab
- [ ] 2.2 Make `s`, `x`, and `r` open `start`, `stop`, and `restart` and wait, and verify pressing `s` shows `start` and a space and starts no service
- [ ] 2.3 Finish a prefix started by `o` with a service name, and verify `o`, then `grid-synth`, then Enter opens a running grid-synth in a new tab
- [ ] 2.4 Keep Enter with no service name on the selected service, and verify `o` then Enter launches the selected running service
- [ ] 2.5 Finish stop for a named service, and verify `x`, then a running service name, then Enter stops that service
- [ ] 2.6 Update the panel notes so `o`, `s`, `x`, and `r` are described as waiting for a service, and verify the notes match that behavior

## 3. Check the panel

- [ ] 3.1 Run `npm test` and verify the existing tests pass
- [ ] 3.2 On the local panel, press `o` and confirm the command line waits with service suggestions
- [ ] 3.3 On the current Railway panel, press `o` and confirm the command line waits with the services on that deploy
- [ ] 3.4 Run `openspec validate command-keybindings --strict` and confirm the change validates

## Workflow follow-up

- Archive `command-bar-arrow-selection`, `command-bar-enter-selection`, `separate-app-launch`, and `prefix-command-autocomplete` before archiving this change.
- Archive this change after review.
