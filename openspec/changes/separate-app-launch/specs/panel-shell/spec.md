# Spec Delta

## MODIFIED Requirements

### Requirement: A path is the page address
The system SHALL treat the URL path as the current page. The top bar SHALL show the brand, numbered destinations, host status, and the clock. The status line SHALL show the current path. Client paths SHALL serve the app shell. A path the panel does not know SHALL show that the page is not on this instance. An app path SHALL show that service's page on the panel.

#### Scenario: Open a known path
- **WHEN** a person opens `/storage`
- **THEN** the panel shows the storage page and the status line shows that path

#### Scenario: Unknown path
- **WHEN** a person opens a path the panel does not define
- **THEN** the panel says that page is not on this instance

#### Scenario: Open an app path
- **WHEN** a person opens `/grid-synth`
- **THEN** the panel shows the grid-synth service page

### Requirement: The command line runs panel commands
The command line SHALL match commands by name or alias, complete with Tab, and move the highlighted match with the up and down arrow keys. Moving the highlight SHALL put that command name in the command line. It SHALL open pages, start, stop, and restart a service, show logs or compose, deploy, remove, pull an image, set the theme, and report an unknown command. A bare app or service name SHALL show that service page. Theme choice SHALL persist for the next visit.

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

#### Scenario: Bare app command
- **WHEN** the person runs `:grid-synth`
- **THEN** the panel shows the grid-synth service page

## ADDED Requirements

### Requirement: Launch opens the app in a new tab
`:launch`, Open, and `o` SHALL open the running app or service in a new tab and leave the panel tab on the service page. The new tab SHALL show that app or service's own interface and keys, without the panel bar. `:launch` with no name SHALL launch the selected service. A stopped service SHALL stay on the panel and be reported as stopped.

#### Scenario: Launch grid-synth
- **WHEN** grid-synth is running and the person runs `:launch grid-synth`
- **THEN** a new tab shows the grid-synth interface and the panel tab stays on the service page

#### Scenario: Launch the selected service
- **WHEN** a service is selected and the person runs `:launch`
- **THEN** that running service opens in a new tab

#### Scenario: Launch a stopped service
- **WHEN** the selected service is stopped and the person presses `o`
- **THEN** the panel stays on the service page and reports that the service is stopped
