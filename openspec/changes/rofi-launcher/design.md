# Design

## Context

See proposal.md for motivation. The homepage launcher sits in the page column, inside a border. The command line and the list use the same small text as the rest of the shell. The list stops above the status line, and the bordered box does not reach the bottom of the screen. On other panel pages, and in an app, `:` opens a command bar at the bottom.

`panel-launcher` is implemented and not archived. The main `panel-shell` spec does not yet contain the homepage launcher requirement. `command-keybindings` is planned and not applied.

## Goals / Non-Goals

**Goals:**

- Make the homepage launcher a narrower centered column with larger text.
- Let the launcher list run to the bottom edge of the screen, with the status line still visible over it.
- Remove the border around the launcher list and the launcher command line.
- Leave the bottom command bar on other panel pages, and on an app that shows a command bar.

**Non-Goals:**

- Changing which commands the launcher lists, or how Enter and Escape work.
- Restyling the top status bar.
- Moving the command bar on other panel pages or in an app.
- Changing `command-keybindings`.

## Decisions

### The homepage launcher is a centered column

On the homepage, the launcher uses a column about 40rem wide, centered on the page. The rest of the panel keeps the current page width. The launcher command line and each list row use larger text than the top bar, about 1.125rem.

Alternative: keep the current page width and only enlarge the text. The chosen layout is the narrower centered column.

### The list runs to the bottom edge

The homepage launcher fills the space from under the top bar to the bottom edge of the screen. The list grows into that space and scrolls when the commands do not fit. The status line stays fixed at the bottom, over the list, and keeps showing the path. The status line keeps its own background so the path stays readable.

Alternative: stop the list above the status line. The chosen list reaches the bottom edge of the screen.

### The launcher list and command line have no box

The homepage launcher drops the border around the command line and the list, and drops the line between them. The highlight on the current row stays, because that mark shows which command Enter runs. The top bar and the status line keep their current edges.

### Other command bars stay at the bottom

The command bar on a panel page other than the homepage stays at the bottom. An app that shows a command bar keeps that bar at the bottom. This change does not give that bar the homepage column, the larger text, or the borderless list. A launched app tab that shows no panel bar stays without that bar.

### Archive order

Archive `panel-launcher` before this change, after the earlier command-bar, launch, and autocomplete changes named in that change. This change adds the launcher look. It does not rewrite the launcher commands.

## Risks / Trade-offs

- [A narrower column clips long notes] → The note stays on the same row, and a long note can wrap or shorten rather than widen the column.
- [The status line covers the last launcher rows] → The list can scroll, and the status line keeps a background so the path stays readable.
- [People look for the old bordered box] → The centered column, the larger text, and the highlight still show the launcher and the current command.

## Migration Plan

Deploy the panel with the new homepage launcher. Roll back by restoring the previous panel build. No service data changes.
