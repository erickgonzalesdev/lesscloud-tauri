# Design

## Context

See proposal.md for motivation. The homepage is an always-open command launcher. `:` on the homepage focuses that launcher, and Escape clears it. Other panel pages open a command bar at the bottom. The overview already reports hostname, uptime, one-minute load, CPU count, memory, and disk. It does not report CPU use or network rates. The panel refreshes host and service status every 8 seconds.

`panel-launcher` and `rofi-launcher` are implemented and not archived. `command-keybindings` is implemented and not archived.

## Goals / Non-Goals

**Goals:**

- Make the homepage a fixed read-only dashboard.
- Show current CPU use and machine-link rates, with text bars for CPU, memory, and disk percents.
- Put the homepage command bar back at the bottom, opened by `:`.

**Non-Goals:**

- A config file, or any dashboard layout a person can change.
- History, charts over time, or alerts.
- Making dashboard rows open pages or services.
- Changing the top status bar, other panel pages, or the desktop suite.

## Decisions

### The homepage is the dashboard

Opening `/` shows the dashboard in normal mode. The always-open launcher leaves the homepage. `:` opens the same bottom command bar used on other panel pages. Escape closes that bar and runs nothing. The top status bar stays the compact host summary.

Alternative: keep the launcher open at the bottom of the dashboard. The chosen homepage uses the bottom command bar only after `:`, the way the panel worked before the homepage launcher.

### The first dashboard is a fixed set of readings

The page shows host name, uptime, load, CPU count, current CPU use, memory, disk, machine-link rates, running and known service counts, each service state, and mount, interface, and engine counts. Service names are text. They are not controls.

Alternative: restore the old destination rows and service links. The chosen page stays read-only, and commands still open pages and services.

### Performance stays current

CPU use is one machine-wide percent. A network rate is the current receive rate and send rate for each machine link. Loopback, Docker bridges, and container links stay off the dashboard rates. The network page still lists every interface. The panel keeps no history for this change. A rate or CPU percent can be blank until a second sample exists, and then the page shows the current value.

Alternative: show history on this first dashboard. The chosen page shows the current reading only.

### Percents also use a text bar

CPU, memory, and disk each show the percent and a text bar. Network rates and service states stay text. The bars use text, with no icons and no chart library.

### Archive order

Archive `command-bar-arrow-selection`, `command-bar-enter-selection`, `separate-app-launch`, `prefix-command-autocomplete`, `command-keybindings`, `panel-launcher`, and `rofi-launcher` before this change. The homepage launcher requirements from those changes leave the homepage when this change is archived.

## Risks / Trade-offs

- [People use the homepage launcher to find commands] → `:` still opens the command bar, and the launcher list is the same command list.
- [The first CPU or network reading is empty] → The page shows the current value after the next sample, and the other host facts still show.
- [Container links inflate the network rate] → Dashboard rates include machine links only.

## Migration Plan

Deploy the panel with the homepage dashboard. Roll back by restoring the previous panel build. No service data changes.
