# Spec Delta

## MODIFIED Requirements

### Requirement: A path is the page address
The system SHALL treat the URL path as the current page. The top bar SHALL show the mode, the name, the message, the host status, and the clock. The top bar SHALL NOT show numbered destinations. The status line SHALL show the current path. Client paths SHALL serve the app shell. A path the panel does not know SHALL show that the page is not on this instance.

#### Scenario: Open a known path
- **WHEN** a person opens `/storage`
- **THEN** the panel shows the storage page and the status line shows that path

#### Scenario: Unknown path
- **WHEN** a person opens a path the panel does not define
- **THEN** the panel says that page is not on this instance

#### Scenario: Top bar has no numbered destinations
- **WHEN** a person opens the panel
- **THEN** the top bar shows the mode, the name, the host status, and the clock, and it does not show numbered destinations

### Requirement: Normal-mode keys open shell modes
In normal mode, and while the person is not typing in a field, `:` SHALL open the command line, `f` SHALL show hints, `?` SHALL show key help, and `Escape` SHALL return to normal mode. While the command bar is open, `Escape` SHALL close it and run nothing.

#### Scenario: Open the command line
- **WHEN** the person presses `:` in normal mode
- **THEN** the command line opens

#### Scenario: Hint a control
- **WHEN** the person presses `f` and then types a visible hint label
- **THEN** the matching control is activated and the shell returns to normal mode

#### Scenario: Escape closes the command bar
- **WHEN** the command bar is open on a page other than the homepage and the person presses Escape
- **THEN** the command bar closes and no command runs

### Requirement: Normal-mode keys move and open
In normal mode, `j` and `k` SHALL move the selection, `gg` and `G` SHALL jump to the first and last item, `Enter` or `l` SHALL follow the selection, `h` or `u` SHALL go up one path segment, `i` SHALL focus the first field, and `/` SHALL focus a filter when the page has one. `1` through `6` SHALL NOT open instance, apps, deploy, storage, network, or containers.

#### Scenario: Move and open
- **WHEN** the person presses `j` and then `Enter` on a page with selectable rows
- **THEN** the selection moves down and the selected row opens

#### Scenario: Number keys do not open pages
- **WHEN** the person presses `5` in normal mode
- **THEN** the panel stays on the current page

## ADDED Requirements

### Requirement: The homepage is a command launcher
The homepage SHALL show a launcher that stays open. The launcher SHALL list panel commands, including each service on this host, and SHALL show a short note next to each command. Typing SHALL filter that list. The launcher SHALL use the same command matching and prefix suggestions as the command line. Enter SHALL run the highlighted command. Escape SHALL clear the typed text and leave the launcher open. The homepage SHALL NOT show the destination rows or the service rows.

#### Scenario: Homepage shows the launcher
- **WHEN** a person opens `/`
- **THEN** the homepage shows the command launcher and does not show the destination rows or the service rows

#### Scenario: Typing filters the launcher
- **WHEN** the homepage launcher is open and the person types `net`
- **THEN** the list shows the network command and its short note

#### Scenario: Enter runs the highlighted launcher command
- **WHEN** the homepage launcher has the network command highlighted and the person presses Enter
- **THEN** the panel shows the network page

#### Scenario: Escape clears the homepage launcher
- **WHEN** the homepage launcher has typed text and the person presses Escape
- **THEN** the typed text clears, the launcher stays open, and no command runs

#### Scenario: A prefix on the homepage suggests values
- **WHEN** grid-synth is on this host and the person types `launch` and a space in the homepage launcher
- **THEN** the launcher suggests grid-synth
