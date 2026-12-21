# Proposal

## Why

The command bar matches only the first word. After a person types a command that takes a value, such as `launch`, the list still shows command names and does not suggest the services or other values that command can use.

## What Changes

- After a command that takes a value, and a space, the command list suggests the values that command can use.
- Typing more of the value filters those suggestions. Tab, Up, and Down move the highlight and put the command and the highlighted value in the command line.
- After the person types part of a value, or moves the highlight, Enter runs that command with the highlighted value. If the person has typed only the command, Enter keeps the current behavior: a command that can use the selected service still does, and a command that needs a value still asks for one.
- `launch`, `start`, `stop`, `restart`, `logs`, `compose`, and `remove` suggest the services on this host, including a stopped service.
- `install` suggests the catalog apps: lessorg, website-builder, trainer, and grid-synth.
- `theme` suggests `light`, `dark`, and `system`.
- `deploy` and `pull` keep free typing. Their values are a new service id, an image, and ports, which this panel does not have as a closed list.
- While the person is still typing the command word, the list keeps matching command names.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `panel-shell`: After a command that takes a value, the command list suggests the values that command can use.

## Impact

- The panel command bar.
- The `panel-shell` command-line behavior.
- `command-bar-arrow-selection`, `command-bar-enter-selection`, and `separate-app-launch` are implemented and not archived. This change keeps arrow highlighting, Enter on the highlighted match, and launch.
