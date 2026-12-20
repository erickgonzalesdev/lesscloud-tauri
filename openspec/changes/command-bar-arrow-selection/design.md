# Design

## Context

See proposal.md for motivation. The command bar lists matches and highlights one of them. Tab moves that highlight and copies the name into the line. Up and Down currently replace the line with an earlier or later history entry. `openspec/specs/panel-shell` does not exist until `baseline-current-behavior` is archived.

## Goals / Non-Goals

**Goals:**
- Let Up and Down move through the visible command list.
- Keep Enter running whatever is in the command line.

**Non-Goals:**
- Changing which commands exist.
- Adding mouse selection of a match.
- Changing the desktop suite in this repository.

## Decisions

- Up and Down move the same highlight Tab already moves. Down selects the next match, Up the previous match. The list stops at the first and last match rather than wrapping, so holding a key does not cycle past the end. Tab can keep wrapping.
- Moving the highlight writes the command name into the line, matching Tab. Enter then runs that name. If the arrows only moved the highlight and left the typed text alone, Enter would run a different command from the one highlighted.
- History recall leaves the arrow keys. The request asks those keys to move the list, and the bar has one pair of arrow keys. History can return later on another key if it is still wanted.
- Archive this change only after `panel-shell` exists in `openspec/specs/`. Until then the delta stays MODIFIED, because the baseline change is what adds that requirement.

## Risks / Trade-offs

- [People who used arrows for history lose that shortcut] → The proposal states the replacement. A later change can bind history to another key.
- [Archiving before the baseline spec exists fails] → Apply checks that `openspec/specs/panel-shell/spec.md` exists before archive.
- [The first match is already highlighted when the bar opens] → Down moves from that first match to the next one.
