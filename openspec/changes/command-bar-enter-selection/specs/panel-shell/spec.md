# Spec Delta

## ADDED Requirements

### Requirement: Enter runs the highlighted command
When the command list has a match, Enter SHALL run the highlighted command even if the typed text is only the start of that command. If exactly one command matches, Enter SHALL run that command. Words typed after the command SHALL stay as arguments. If the command line is empty, Enter SHALL run nothing. If nothing matches, Enter SHALL run the typed text.

#### Scenario: Enter runs a partial command
- **WHEN** the person types the start of a command, one match is highlighted, and the person presses Enter
- **THEN** the panel runs that highlighted command

#### Scenario: Enter runs the only match
- **WHEN** the typed text matches exactly one command and the person presses Enter
- **THEN** the panel runs that command

#### Scenario: Enter keeps command arguments
- **WHEN** the person types the start of a command, then an argument, and presses Enter
- **THEN** the panel runs the highlighted command with that argument

#### Scenario: Enter on an empty command line
- **WHEN** the command bar is open with an empty line and the person presses Enter
- **THEN** the panel runs no command

#### Scenario: Enter with no match
- **WHEN** the typed text matches no command and the person presses Enter
- **THEN** the shell reports that the command is unknown
