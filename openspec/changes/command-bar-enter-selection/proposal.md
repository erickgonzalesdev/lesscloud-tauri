# Proposal

## Why

The command bar lists matching commands and highlights one of them, but Enter runs only the text already typed. A person who types part of a command and presses Enter gets an unknown-command report, even when one match is highlighted.

## What Changes

- Enter runs the highlighted match when the command bar has one, including when the typed text is only the start of that command.
- If exactly one command matches, Enter runs that command.
- Words typed after the command stay as arguments.
- If nothing matches, Enter still runs the typed text, and the shell still reports an unknown command.
- An empty command line still runs nothing. The bar opens with the first command highlighted, and a bare Enter should not launch that command.
- Tab completion and arrow-key movement stay as they are.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `panel-shell`: Enter on the command line runs the highlighted match, or the only match, without requiring the full command name to be typed. This adds a requirement beside the existing command-line requirement.

## Impact

- The command bar in `src/lib/Shell.svelte`.
- The `panel-shell` requirement for the command line.
- `command-bar-arrow-selection` is implemented and not yet archived. This change adds Enter behavior without replacing that command-line requirement.
