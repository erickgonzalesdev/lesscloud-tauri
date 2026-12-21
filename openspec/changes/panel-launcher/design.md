# Design

## Context

See proposal.md for motivation. The top bar shows the brand and numbered destinations, and `1` through `6` open those pages. The homepage lists destination rows and service rows. `:` opens a command bar over the current page. Escape closes that bar when the command input has focus. The command list already shows a short note next to each command, and a prefix command already suggests the values it can use.

`command-keybindings` is planned and not applied. `prefix-command-autocomplete`, `separate-app-launch`, `command-bar-arrow-selection`, and `command-bar-enter-selection` are implemented and not archived.

## Goals / Non-Goals

**Goals:**

- Make the top bar a status bar with no numbered destinations.
- Replace the homepage lists with a launcher that stays open.
- Make Escape close the command bar on every page other than the homepage.
- Keep the other panel pages, reached by command.

**Non-Goals:**

- Changing `o`, `s`, `x`, and `r`. That belongs to `command-keybindings`.
- Putting the always-open launcher on every panel page.
- Changing a launched app tab, which still has no panel bar.
- Changing the desktop suite in its own repository.

## Decisions

### The top bar only reports status

The top bar keeps the mode, the name, the message, the host status, and the clock. The numbered destinations leave the bar, and the number keys stop opening those pages. The `?` key still opens key help. The help button can leave the bar with the numbered destinations, because the bar is status rather than a menu.

Alternative: hide the numbers and keep `1` through `6` as shortcuts. The chosen behavior removes both.

### The homepage is the launcher

The homepage drops the destination rows and the service rows. The launcher stays open there, focused, and filters as the person types. Each row shows the command and the short note the command list already uses. Services stay in that list, because a bare service name already opens the service page.

`:` on the homepage focuses the launcher. On other panel pages, `:` still opens the command bar over the page.

Alternative: keep the homepage lists and add the launcher beside them. The chosen homepage is the launcher alone.

### Escape depends on the page

On a page other than the homepage, Escape closes the command bar even if focus has left the command input. On the homepage, the launcher stays open, and Escape clears the typed text.

### Archive order

Archive `command-bar-arrow-selection`, `command-bar-enter-selection`, `separate-app-launch`, `prefix-command-autocomplete`, and `command-keybindings` before this change, if `command-keybindings` has been applied. This change does not rewrite the service-key behavior.

## Risks / Trade-offs

- [People use the numbered bar to open pages] → Those pages stay available by command, and the homepage launcher lists them.
- [Escape on the homepage could close the only way to type a command] → Escape clears the launcher and leaves it open.
- [The homepage no longer shows service state in a list] → Each service command keeps its short note, including the service state.

## Migration Plan

Deploy the panel with the status bar and the homepage launcher. Roll back by restoring the previous panel build. No service data changes.
