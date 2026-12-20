# Proposal

## Why

The command bar already shows a list of matching commands, but the up and down arrow keys walk command history instead of that list. A person who opens `:` cannot move the highlight with the arrow keys.

## What Changes

- While the command bar is open, Up and Down move the highlighted match in the command list.
- The highlighted command name is written into the command line, the same way Tab already completes a match.
- Enter still runs the text in the command line.
- Arrow keys no longer recall history while the command bar is open. Tab still cycles the list.
- This change applies after `baseline-current-behavior` is archived, because that change is what creates the `panel-shell` spec this delta modifies.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `panel-shell`: The command line moves through its match list with the up and down arrow keys.

## Impact

- The shared shell command bar in `src/lib/Shell.svelte`.
- The `panel-shell` requirement for the command line.
- The desktop suite has the same command bar and is planned in its own repository.
