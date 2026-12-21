# Proposal

## Why

The homepage dashboard is a single vertical list of readings. That does not read like a Conky or Glance status board. The same facts should sit in named blocks on a grid.

## What Changes

- The homepage dashboard is arranged as named blocks in a grid, not as one unbroken list.
- The fixed blocks are Host, Performance, Network, Services, and Inventory.
- Host shows name, uptime, load, and CPU count. Performance shows CPU, memory, and disk with text bars. Network shows machine-link rates. Services shows the running count and each service state as text. Inventory shows mount, interface, and engine counts.
- On a wide page the blocks sit beside each other. On a narrow page they stack.
- The dashboard stays read-only. Service names stay text. The bottom command bar, the top status bar, and the readings themselves stay as they are.
- The layout is fixed for now. A later change can make the blocks configurable.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `panel-shell`: The homepage dashboard is named blocks in a grid.

## Impact

- The homepage dashboard layout on the panel.
- The `panel-shell` homepage dashboard requirements from `homepage-dashboard`.
- `homepage-dashboard` is implemented and not archived. Archive it before this change, after the earlier changes named in that plan.
- No new host readings. The desktop suite is unchanged.
