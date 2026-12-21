# Spec Delta

## ADDED Requirements

### Requirement: A command that takes a value suggests those values
After a person types a command that takes a value, and a space, the command list SHALL suggest the values that command can use. Typing more of the value SHALL keep only the suggestions that start with that text. While the person is still typing the command word, the list SHALL keep matching command names.

#### Scenario: Launch suggests services
- **WHEN** grid-synth is on this host and the person types `:launch` and a space
- **THEN** the command list suggests grid-synth

#### Scenario: A typed start filters the suggestions
- **WHEN** the person types `:launch gr`
- **THEN** the command list suggests grid-synth and does not suggest a service whose name does not start with `gr`

#### Scenario: The command word still matches commands
- **WHEN** the person types `:lau`
- **THEN** the command list matches the launch command

### Requirement: The highlighted value completes the command
When the command list is suggesting values, Tab, Up, and Down SHALL move the highlight and put the command and the highlighted value in the command line. After the person types part of a value, or moves the highlight, Enter SHALL run that command with the highlighted value. If the person has typed only the command, Enter SHALL keep the command's current behavior.

#### Scenario: Tab completes a launch value
- **WHEN** the person types `:launch` and a space, grid-synth is highlighted, and the person presses Tab
- **THEN** the command line shows `launch grid-synth`

#### Scenario: Enter runs launch with the highlighted service
- **WHEN** grid-synth is running, the person types `:launch` and a space, moves the highlight to grid-synth, and presses Enter
- **THEN** a new tab shows the grid-synth interface

#### Scenario: Enter on launch alone still uses the selected service
- **WHEN** a service is selected, the person types `:launch`, and the person presses Enter
- **THEN** that running service opens in a new tab

#### Scenario: Enter after only a space still uses the selected service
- **WHEN** a service is selected, the person types `:launch` and a space, and the person presses Enter without moving the highlight
- **THEN** that running service opens in a new tab

#### Scenario: Enter runs a partly typed launch value
- **WHEN** grid-synth is running, the person types `:launch gr`, grid-synth is highlighted, and the person presses Enter
- **THEN** a new tab shows the grid-synth interface

#### Scenario: Enter on theme alone still needs a value
- **WHEN** the person types `:theme` and presses Enter
- **THEN** the theme does not change

### Requirement: Each prefix command suggests the values it accepts
`launch`, `start`, `stop`, `restart`, `logs`, `compose`, and `remove` SHALL suggest the services on this host, including a stopped service. `install` SHALL suggest lessorg, website-builder, trainer, and grid-synth. `theme` SHALL suggest `light`, `dark`, and `system`. `deploy` and `pull` SHALL leave the value as typed text.

#### Scenario: Stop suggests a stopped service
- **WHEN** notes is stopped and the person types `:stop` and a space
- **THEN** the command list suggests notes

#### Scenario: Install suggests a catalog app
- **WHEN** the person types `:install` and a space
- **THEN** the command list suggests grid-synth

#### Scenario: Theme suggests its choices
- **WHEN** the person types `:theme` and a space
- **THEN** the command list suggests light, dark, and system

#### Scenario: Pull keeps a typed image
- **WHEN** the person types `:pull` and a space
- **THEN** the command list does not replace that image with a suggested value
