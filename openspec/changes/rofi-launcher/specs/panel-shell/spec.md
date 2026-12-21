# Spec Delta

## ADDED Requirements

### Requirement: The homepage launcher looks like a centered menu
The homepage launcher SHALL sit in a column centered on the page and narrower than the page. Launcher text SHALL be larger than the text in the top bar. The launcher list SHALL extend to the bottom edge of the screen. The status line SHALL stay visible over the bottom of that list and SHALL show the current path. The launcher list and the launcher command line SHALL have no border or box.

#### Scenario: Homepage launcher is centered
- **WHEN** a person opens `/`
- **THEN** the launcher sits in a centered column that is narrower than the page, and the launcher text is larger than the top bar text

#### Scenario: Launcher list reaches the bottom
- **WHEN** a person opens `/`
- **THEN** the launcher list extends to the bottom edge of the screen, and the status line stays visible over that list and shows `/`

#### Scenario: Launcher has no border
- **WHEN** a person opens `/`
- **THEN** the launcher list and the launcher command line have no border or box

### Requirement: Other command bars stay at the bottom
On a panel page other than the homepage, the command bar SHALL stay at the bottom of the screen. An app that shows a command bar SHALL keep that command bar at the bottom. A launched app tab that shows no panel bar SHALL stay without that bar.

#### Scenario: Panel page keeps the bottom command bar
- **WHEN** a person opens `/storage` and presses `:`
- **THEN** the command bar opens at the bottom of the screen

#### Scenario: App command bar stays at the bottom
- **WHEN** an app that shows a command bar is open and the person presses `:`
- **THEN** the command bar opens at the bottom of the screen
