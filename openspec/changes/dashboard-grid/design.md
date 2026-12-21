# Design

## Context

See proposal.md for motivation. The homepage is already a fixed read-only dashboard. Its readings sit in one vertical label/value list. Host facts, performance bars, machine-link rates, service states, and inventory counts are already available. The command bar stays at the bottom after `:`.

`homepage-dashboard` is implemented and not archived. The main `panel-shell` and `host-inventory` specs still describe the older instance page until that change and its predecessors are archived.

## Goals / Non-Goals

**Goals:**

- Arrange the same homepage readings as named blocks in a grid.
- Keep the Glance-like grouping: Host, Performance, Network, Services, Inventory.
- Stack those blocks on a narrow page.

**Non-Goals:**

- Adding or removing readings.
- A config file, history, charts, or alerts.
- Making any dashboard text a control.
- Changing the top status bar, the bottom command bar, or the desktop suite.

## Decisions

### Named blocks in a CSS grid

The homepage uses five fixed blocks: Host, Performance, Network, Services, and Inventory. On a wide page the grid places those blocks in two or more columns. On a narrow page it uses one column. Each block has a short heading and the readings that belong to it.

Alternative: one dense multi-column table without block names. The chosen layout keeps Glance-like named groups.

### Block contents stay fixed

Host holds name, uptime, load, and CPU count. Performance holds CPU, memory, and disk with the existing text bars. Network holds machine-link rates. Services holds the running count and each service state as text. Inventory holds mount, interface, and engine counts. The readings do not move between blocks in this change.

### Keep the panel's quiet chrome

Blocks use square corners and the existing type. A block is marked by its heading and light spacing or a thin border that matches the panel border color. The layout avoids heavy card chrome, icons, and a second menu. The page stays read-only.

Alternative: bordered cards with backgrounds for each block. The chosen look stays text-first and close to the rest of the shell.

### Archive order

Archive `command-bar-arrow-selection`, `command-bar-enter-selection`, `separate-app-launch`, `prefix-command-autocomplete`, `command-keybindings`, `panel-launcher`, `rofi-launcher`, and `homepage-dashboard` before this change. This change only rearranges the homepage dashboard those changes introduce.

## Risks / Trade-offs

- [A two-column grid can look sparse with few services] → The Services and Inventory blocks still fill their cells, and a narrow page stacks everything.
- [People expect denser Conky columns] → This change tries Glance-like blocks first. A denser layout can follow if the blocks feel wrong.
- [Block borders can feel like a SaaS card wall] → Headings and light edges stay quiet; no icons and no colored panels.

## Migration Plan

Deploy the panel with the grid dashboard. Roll back by restoring the previous panel build. No service data changes.
