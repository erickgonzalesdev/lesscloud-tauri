# Spec Delta

## MODIFIED Requirements

### Requirement: Catalog services start with the panel
The system SHALL provide lessorg, Northline, trainer, and grid-synth as catalog services when they are installed. Each installed catalog service SHALL have a service page, a published port, a data volume, and a health path. A running catalog service SHALL serve its own page. A stopped service SHALL answer that it is stopped. Catalog services SHALL NOT be removable.

#### Scenario: Catalog is present
- **WHEN** a full panel install starts with no existing service records
- **THEN** the four catalog services are listed and each service page can be opened

#### Scenario: Stopped service
- **WHEN** a catalog service is stopped and a person requests its page
- **THEN** the service reports that it is stopped

### Requirement: A person can deploy and control a service
The system SHALL create a service from an id and an image, with optional ports, command, volume, and health path. On a Docker host it SHALL create the container, publish the port, mount the volume, and write a compose file. Without Docker it SHALL run the command as a supervised process. A person SHALL be able to start, stop, restart, inspect logs, read the compose file, and remove a non-catalog service. `s`, `x`, `r`, and `o` SHALL start, stop, restart, and launch the selected service.

#### Scenario: Deploy from the command line
- **WHEN** the person runs `:deploy notes nginx 9200 80`
- **THEN** a service named notes is created and its service page opens

#### Scenario: Remove a catalog service
- **WHEN** the person tries to remove a catalog service
- **THEN** the service stays, and the service page offers no remove action

#### Scenario: Launch a deployed service
- **WHEN** notes is running and the person launches notes
- **THEN** a new tab shows what notes serves

## ADDED Requirements

### Requirement: Launch uses a reachable app address
When the published port is reachable, launch SHALL open that port. On the current Railway test deploy, launch SHALL open a new tab on the panel's public address, and that tab SHALL show the app or service.

#### Scenario: Launch on a reachable port
- **WHEN** a Docker host can reach the grid-synth port and the person launches grid-synth
- **THEN** the new tab opens that published port

#### Scenario: Launch on the Railway test deploy
- **WHEN** the panel is on the current Railway test deploy and the person launches grid-synth
- **THEN** the new tab uses the panel's public address and shows grid-synth

### Requirement: A panel install can include one app or the catalog
For now, a full panel install SHALL start the installed catalog services with the panel. An individual install SHALL start only the chosen app. A person SHALL be able to install another app later.

#### Scenario: Individual panel install
- **WHEN** a person installs only grid-synth with the panel
- **THEN** the panel starts and only grid-synth starts with it

#### Scenario: Install another app later
- **WHEN** grid-synth is already installed and the person installs lessorg
- **THEN** lessorg is available and grid-synth stays installed
