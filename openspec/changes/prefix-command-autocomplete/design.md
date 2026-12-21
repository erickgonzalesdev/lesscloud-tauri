# Design

## Context

See proposal.md for motivation. The command bar matches the first word of the line against command names and aliases. After a space, that first word is still the only match, so `launch ` keeps showing the launch command. Tab, Up, and Down write that command name into the line. Enter runs the highlighted command and keeps any words typed after it.

`command-bar-arrow-selection`, `command-bar-enter-selection`, and `separate-app-launch` are implemented and not archived. The archived `panel-shell` spec still describes arrow keys as history. This change adds argument suggestions and leaves those earlier behaviors in place.

## Goals / Non-Goals

**Goals:**

- Switch the command list from command names to argument values once the command word is complete and a space follows.
- Keep the command word in the line when Tab, Up, or Down complete a value.
- Leave `:launch`, `:start`, `:stop`, `:restart`, `:logs`, and `:compose` able to use the selected service when no value has been chosen.

**Non-Goals:**

- Suggesting values for `deploy` or `pull`.
- Changing which commands exist, or how launch opens a tab.
- Changing the desktop suite in its own repository.

## Decisions

### Suggestions start after the command and a space

The list keeps matching command names until the line contains a finished command that takes a value, followed by a space. `lau` still matches `launch`. `launch ` shows the services launch can use. A command that takes no value keeps the current command-name list.

Alternative: show argument suggestions as soon as the command name is complete, before the space. That would hide the command match while the person is still confirming the command word.

### Each command owns the values it can use

The panel already knows the services on the host, the four catalog apps, and the theme choices. Service commands suggest every service on the host, including a stopped one, because launch, start, and the other service commands accept that name and report the result. Install suggests the catalog ids the install command accepts: lessorg, website-builder, trainer, and grid-synth. Theme suggests `light`, `dark`, and `system`.

`deploy` takes a new id, an image, and ports. `pull` takes an image name. Those values are typed. The list does not invent suggestions for them.

Alternative: suggest only running services for launch. A stopped service can still be named, and the panel already reports that it is stopped.

### Completing a value keeps the command word

Today Tab and the arrow keys replace the whole line with the highlighted command name. After a prefix command, those keys write `command` and the highlighted value, so `launch` stays in the line.

Enter uses the highlighted value only after the person has typed part of the value or moved the highlight. A bare `:launch`, and `:launch` followed only by a space, still launch the selected service. `:theme` with no value still leaves the theme unchanged.

Alternative: Enter always runs the first suggested value. That would change a bare launch, which currently uses the selected service.

### Archive order

Archive `command-bar-arrow-selection`, `command-bar-enter-selection`, and `separate-app-launch` before this change. Those deltas are what bring the command-line requirement up to the behavior this change extends. This change adds requirements and does not rewrite that older requirement.

## Risks / Trade-offs

- [A space after launch could make Enter launch the first service in the list] → Enter uses a suggested value only after the person types part of it or moves the highlight.
- [Tab could drop the command word] → Completion writes the command and the highlighted value together.
- [Northline's service id is website-builder] → Install suggestions use the catalog ids the install command accepts.

## Migration Plan

Deploy the panel with the updated command bar. Roll back by restoring the previous panel build. No service data changes.
