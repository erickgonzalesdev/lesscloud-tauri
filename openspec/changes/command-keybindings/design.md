# Design

## Context

See proposal.md for motivation. In normal mode, `o`, `s`, `x`, and `r` currently launch, start, stop, and restart the selected service as soon as the key is pressed. `:` opens an empty command line. After a prefix command and a space, that line already suggests the values the command can use.

`prefix-command-autocomplete`, `separate-app-launch`, `command-bar-arrow-selection`, and `command-bar-enter-selection` are implemented and not archived. The archived specs still say `o` opens the selected service and that arrow keys recall history.

## Goals / Non-Goals

**Goals:**

- Let a normal-mode key stand for a complete command or a prefix command.
- Make `o`, `s`, `x`, and `r` open `launch`, `start`, `stop`, and `restart` and wait, with the existing service suggestions.
- Keep Enter with no service name on the command's current behavior.

**Non-Goals:**

- Letting a person change the bindings in this change.
- Changing which commands exist, or how launch opens a tab.
- Changing the desktop suite in its own repository.

## Decisions

### A binding is either complete or a prefix

Each binding names a command and whether that command is complete. A complete binding runs the command immediately and leaves the command line closed. A prefix binding opens the command line, fills in the command and a space, and uses the same suggestion list as typing that command by hand.

This change ships no default key for a complete command. The numbered page keys already open pages directly, and they stay as they are. The binding rule still treats a complete command as an immediate run, so a later binding can use it.

Alternative: make every bound key wait, including a command that needs no value. The chosen behavior runs a complete command immediately and waits only for a prefix.

### The four service keys become prefix bindings

`o`, `s`, `x`, and `r` stop calling the selected service. They open `launch `, `start `, `stop `, and `restart `. The person can type a service, complete one from the list, or press Enter with no name to use the selected service, which is what those commands already do.

Alternative: keep the immediate action and add other keys that wait. The chosen defaults replace the immediate keys.

### Bindings stay fixed

The keys and commands are the defaults above. This change does not add a command or a file for changing them.

### Archive order

Archive `command-bar-arrow-selection`, `command-bar-enter-selection`, `separate-app-launch`, and `prefix-command-autocomplete` before this change. The service-host delta keeps launch opening a new tab and the service page, which `separate-app-launch` has not archived yet.

## Risks / Trade-offs

- [People who press `o` expect the selected service to open at once] → `o` now waits. Enter with no service name still launches the selected service.
- [A prefix key could run before the person types] → The command runs only when the person finishes the command line.
- [Archiving this change before launch] → Archive `separate-app-launch` first so the service-host requirement already describes launch.

## Migration Plan

Deploy the panel with the new keys. Roll back by restoring the previous panel build. No service data changes.
