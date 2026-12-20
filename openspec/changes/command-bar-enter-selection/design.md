# Design

## Context

See proposal.md for motivation. The command bar keeps the typed text as the match query and highlights one match. Tab and the arrow keys move that highlight and write the command name into the line. Enter currently runs the line as typed, so a prefix such as `net` is reported as unknown even while `network` is highlighted.

`command-bar-arrow-selection` already changed arrow keys and is not archived. This change adds Enter behavior and leaves that arrow behavior in place.

## Goals / Non-Goals

**Goals:**
- Make Enter run the highlighted match when the person has typed something and the list has a match.
- Keep arguments that were typed after the command word.

**Non-Goals:**
- Running a command when the line is empty.
- Changing which commands exist, or how Tab and the arrow keys move the highlight.
- Changing the desktop suite in this repository.

## Decisions

- Enter uses the highlighted match, not the raw line. The highlight is what the person sees, and a prefix is often shorter than the command name. If the list is empty, Enter runs the typed text so an unknown command is still reported.
- The command word comes from the highlighted match. The argument tail comes from the typed query, because an arrow key replaces the line with the command name and would otherwise drop arguments the person already typed.
- An empty line runs nothing. The bar opens with the first command highlighted, and treating that highlight as a command would run `instance` on a bare Enter.
- A single match is already the highlighted match, so the same Enter path covers "only matching" and "highlighted".
- The new behavior is an added `panel-shell` requirement. Replacing the existing command-line requirement would also have to restate arrow-key behavior that `command-bar-arrow-selection` has not archived yet.

## Risks / Trade-offs

- [A bare Enter could launch the first highlighted command] → Empty input runs nothing.
- [Arrow completion replaces the line and drops typed arguments] → Enter rebuilds the command from the highlighted name and the typed argument tail.
- [The archived panel-shell spec still says arrows recall history] → This change does not edit that requirement. Archive `command-bar-arrow-selection` separately so the spec catches up with the arrow keys.
