# Spec Delta

## ADDED Requirements

### Requirement: A bound key runs a command or waits for the rest
In normal mode, and while the person is not typing in a field, a key bound to a complete command SHALL run that command immediately. A key bound to a prefix command SHALL open the command line with that command and a space, show the values that command can use, and wait. Escape SHALL leave that command unfinished. While focus is in a field, those keys SHALL be typed as text.

#### Scenario: A complete command runs immediately
- **WHEN** a key is bound to a complete command and the person presses that key in normal mode
- **THEN** the panel runs that command and the command line stays closed

#### Scenario: A prefix key waits
- **WHEN** the person presses a key bound to a prefix command
- **THEN** the command line opens with that command and a space, and the command does not run yet

#### Scenario: Escape leaves a prefix command unfinished
- **WHEN** a prefix key has opened the command line and the person presses Escape
- **THEN** the command line closes and the command does not run

#### Scenario: A field keeps the key as text
- **WHEN** a field is focused and the person types a bound key
- **THEN** the letter is entered in the field and the command does not start

### Requirement: The default service keys wait for a service
`o` SHALL open the command line with `launch` and a space. `s` SHALL open it with `start` and a space. `x` SHALL open it with `stop` and a space. `r` SHALL open it with `restart` and a space. Each SHALL suggest the services on this host. The person SHALL be able to finish the command with a service name. Enter with no service name SHALL keep that command's current behavior.

#### Scenario: o waits to launch
- **WHEN** grid-synth is on this host and the person presses `o` in normal mode
- **THEN** the command line shows `launch` and a space, the list suggests grid-synth, and no tab opens yet

#### Scenario: o then a service launches that service
- **WHEN** grid-synth is running, the person presses `o`, types `grid-synth`, and presses Enter
- **THEN** a new tab shows the grid-synth interface

#### Scenario: Enter after o still uses the selected service
- **WHEN** a service is selected, the person presses `o`, and the person presses Enter without naming another service
- **THEN** that running service opens in a new tab

#### Scenario: s waits to start
- **WHEN** the person presses `s` in normal mode
- **THEN** the command line shows `start` and a space, and no service starts yet
