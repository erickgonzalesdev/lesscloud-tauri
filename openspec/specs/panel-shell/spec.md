# panel-shell Specification

## Purpose

Gives the panel one keyboard-first shell: a path is the page address, the bar is the only menu, and vim-style keys move, hint, and run commands.

## Requirements

### Requirement: A path is the page address
The system SHALL treat the URL path as the current page. The top bar SHALL show the brand, numbered destinations, host status, and the clock. The status line SHALL show the current path. Client paths SHALL serve the app shell. A path the panel does not know SHALL show that the page is not on this instance.

#### Scenario: Open a known path
- **WHEN** a person opens `/storage`
- **THEN** the panel shows the storage page and the status line shows that path

#### Scenario: Unknown path
- **WHEN** a person opens a path the panel does not define
- **THEN** the panel says that page is not on this instance

### Requirement: Normal-mode keys open shell modes
In normal mode, and while the person is not typing in a field, `:` SHALL open the command line, `f` SHALL show hints, `?` SHALL show key help, and `Escape` SHALL return to normal mode.

#### Scenario: Open the command line
- **WHEN** the person presses `:` in normal mode
- **THEN** the command line opens

#### Scenario: Hint a control
- **WHEN** the person presses `f` and then types a visible hint label
- **THEN** the matching control is activated and the shell returns to normal mode

### Requirement: Normal-mode keys move and open
In normal mode, `j` and `k` SHALL move the selection, `gg` and `G` SHALL jump to the first and last item, `Enter` or `l` SHALL follow the selection, `h` or `u` SHALL go up one path segment, `i` SHALL focus the first field, and `/` SHALL focus a filter when the page has one. `1` through `6` SHALL open instance, apps, deploy, storage, network, and containers.

#### Scenario: Move and open
- **WHEN** the person presses `j` and then `Enter` on a page with selectable rows
- **THEN** the selection moves down and the selected row opens

### Requirement: The command line runs panel commands
The command line SHALL match commands by name or alias, complete with Tab, and recall history with the arrow keys. It SHALL open pages, start, stop, and restart a service, show logs or compose, deploy, remove, pull an image, set the theme, and report an unknown command. Theme choice SHALL persist for the next visit.

#### Scenario: Open a page by command
- **WHEN** the person runs `:network`
- **THEN** the panel shows the network page

#### Scenario: Unknown command
- **WHEN** the person runs a command the panel does not know
- **THEN** the shell reports that the command is unknown

### Requirement: Typing does not trigger normal-mode keys
While focus is in an input, textarea, select, or editable field, the system SHALL treat typed characters as text. `Escape` SHALL leave the field.

#### Scenario: Type in a field
- **WHEN** a field is focused and the person types `j`
- **THEN** the letter is entered in the field and the selection does not move
