# Proposal

## Why

The homepage launcher still sits in a bordered box, with small text and empty space below the list. The homepage should read more like rofi: a centered column, larger text, and a list that runs to the bottom of the screen.

## What Changes

- The homepage launcher sits in a narrower column, centered on the page.
- Launcher text is larger than the current command list.
- The launcher list extends to the bottom edge of the screen.
- The status line stays visible over the bottom of that list, and still shows the current path.
- The launcher list and the launcher command line have no border or box.
- The top status bar stays as it is.
- On other panel pages, the command bar stays at the bottom. An app that shows a command bar keeps that bar at the bottom.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `panel-shell`: The homepage launcher is a centered column with larger text, a list that reaches the bottom of the screen, and no border around the list or the command line.

## Impact

- The homepage launcher on the panel.
- The `panel-shell` homepage requirement, once `panel-launcher` is archived.
- Other panel pages keep the bottom command bar. An app that shows a command bar keeps that bar at the bottom.
- `panel-launcher` is implemented and not archived. Archive it before this change.
- `command-keybindings` is planned and not applied. This change does not alter those keys.
