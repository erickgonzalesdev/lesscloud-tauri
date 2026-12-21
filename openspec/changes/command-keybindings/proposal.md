# Proposal

## Why

`o`, `s`, `x`, and `r` act on the selected service as soon as the key is pressed. A person cannot use those keys to start a command and then name a different service, the way qutebrowser's `o` enters `open` and waits for the rest of the command.

## What Changes

- **BREAKING** `o`, `s`, `x`, and `r` no longer start, stop, restart, or launch the selected service immediately.
- A key bound to a complete command runs that command immediately.
- A key bound to a prefix command opens the command line with that command and a space, shows the values that command can use, and waits for the person to finish the command.
- The default bindings are `o` for `launch`, `s` for `start`, `x` for `stop`, and `r` for `restart`. Each of those waits for a service.
- Enter with no service name keeps the command's current behavior, including using the selected service. Escape leaves the command unfinished.
- This change uses the default bindings. A person cannot change those bindings yet.
- These keys do nothing while the person is typing in a field.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `panel-shell`: A key bound to a complete command runs it. A key bound to a prefix command opens that command and waits.
- `service-host`: `o`, `s`, `x`, and `r` start the matching prefix command and wait for a service.

## Impact

- The panel command bar and the normal-mode service keys.
- The `panel-shell` and `service-host` requirements that name `o`, `s`, `x`, and `r`.
- `prefix-command-autocomplete` is implemented and not archived. This change uses its value suggestions after a prefix key.
- `separate-app-launch` is implemented and not archived. Launch still opens a new tab after the command is finished.
