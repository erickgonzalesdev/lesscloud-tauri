# Spec Delta

## MODIFIED Requirements

### Requirement: The command line runs panel commands
The command line SHALL match commands by name or alias, complete with Tab, and move the highlighted match with the up and down arrow keys. Moving the highlight SHALL put that command name in the command line. It SHALL open pages, start, stop, and restart a service, show logs or compose, deploy, remove, pull an image, set the theme, and report an unknown command. Theme choice SHALL persist for the next visit.

#### Scenario: Open a page by command
- **WHEN** the person runs `:network`
- **THEN** the panel shows the network page

#### Scenario: Unknown command
- **WHEN** the person runs a command the panel does not know
- **THEN** the shell reports that the command is unknown

#### Scenario: Move down the command list
- **WHEN** the command bar is open with more than one match and the person presses Down
- **THEN** the next match is highlighted and its name is in the command line

#### Scenario: Move up the command list
- **WHEN** a match below the first is highlighted and the person presses Up
- **THEN** the previous match is highlighted and its name is in the command line
