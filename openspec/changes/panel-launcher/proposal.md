# Proposal

## Why

The panel still uses a numbered top menu and a homepage list of destinations. The main way to move around should be a command language and keybindings, with a status bar and a launcher, closer to dwm, dmenu, and qutebrowser.

## What Changes

- **BREAKING** The top bar no longer shows numbered destinations, and `1` through `6` no longer open those pages.
- The top bar becomes a status bar: mode, name, message, host status, and clock. The current path stays on the status line.
- The homepage no longer lists destination rows or service rows. It shows a launcher that stays open, filters as the person types, and shows a short note next to each command.
- The launcher lists the panel commands, including each service, with the same matching and prefix suggestions as the command line.
- Enter runs the highlighted launcher command. Escape on the homepage clears the typed text and leaves the launcher open.
- On every other panel page, Escape closes the command bar and runs nothing.
- Other panel pages still open the command bar with `:`. Those pages keep their own lists, and `j` and `k` still move those lists.
- Storage, network, deploy, and the other pages stay available by command.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `panel-shell`: The top bar is a status bar, the homepage is a command launcher, number keys no longer open pages, and Escape closes the command bar.

## Impact

- The panel shell, the homepage, and the top bar.
- The `panel-shell` requirements for the path, the top bar, and the number keys.
- `command-keybindings` is planned and not applied. This change leaves `o`, `s`, `x`, and `r` to that change.
- `prefix-command-autocomplete` is implemented and not archived. The launcher uses those value suggestions.
- `separate-app-launch` is implemented and not archived. A launched app tab still has no panel bar.
