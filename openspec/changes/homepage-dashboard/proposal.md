# Proposal

## Why

The homepage is an always-open command launcher, so opening the panel does not show the machine. The homepage should be a fixed status dashboard, and the command bar should return to the bottom.

## What Changes

- **BREAKING** The homepage is no longer an always-open command launcher.
- The homepage shows a fixed, read-only dashboard: host name, uptime, load, CPU count, current CPU use, memory, disk, network rates, service states, and mount, interface, and engine counts.
- Memory, disk, and CPU percents also show a text bar. Network rates stay text.
- Network rates cover each machine link. Loopback, Docker bridges, and container links stay off that rate.
- Service names on the dashboard are status text. They do not open a service.
- `:` on the homepage opens the same bottom command bar used on other panel pages. Escape closes that bar and runs nothing.
- Pages and services still open by command. The top status bar stays as it is.
- The dashboard is fixed for now. A later change can make it configurable, and history can come later.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `panel-shell`: The homepage is a status dashboard, and `:` opens the bottom command bar there.
- `host-inventory`: The instance page shows current host, performance, and service readings, including CPU use and network rates.

## Impact

- The panel homepage, the homepage command bar, and the host readings behind CPU use and network rate.
- The `panel-shell` and `host-inventory` requirements for the homepage and the instance page.
- `panel-launcher` and `rofi-launcher` are implemented and not archived. This change replaces the homepage launcher those changes added.
- `command-keybindings` is implemented and not archived. On the homepage, those keys act in normal mode once the launcher is no longer a focused field.
- The desktop suite is unchanged.
