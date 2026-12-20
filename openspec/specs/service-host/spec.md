# service-host Specification

## Purpose

Hosts the catalog apps and any service a person deploys, using Docker when the engine is available and a supervised process when it is not.

## Requirements

### Requirement: Catalog services start with the panel
The system SHALL provide lessorg, Northline, trainer, and grid-synth as catalog services. Each SHALL have a page path, a published port, a data volume, and a health path. The panel SHALL forward that app's requests to the running service. A stopped service SHALL answer that it is stopped. Catalog services SHALL NOT be removable.

#### Scenario: Catalog is present
- **WHEN** the panel starts with no existing service records
- **THEN** the four catalog services are listed and their page paths can be opened

#### Scenario: Stopped service
- **WHEN** a catalog service is stopped and a person requests its app data
- **THEN** the panel reports that the service is stopped

### Requirement: A person can deploy and control a service
The system SHALL create a service from an id and an image, with optional ports, command, volume, and health path. On a Docker host it SHALL create the container, publish the port, mount the volume, and write a compose file. Without Docker it SHALL run the command as a supervised process. A person SHALL be able to start, stop, restart, inspect logs, read the compose file, and remove a non-catalog service. `s`, `x`, `r`, and `o` SHALL start, stop, restart, and open the selected service.

#### Scenario: Deploy from the command line
- **WHEN** the person runs `:deploy notes nginx 9200 80`
- **THEN** a service named notes is created and its page opens

#### Scenario: Remove a catalog service
- **WHEN** the person tries to remove a catalog service
- **THEN** the service stays, and the service page offers no remove action

### Requirement: Engine choice is visible
The system SHALL report whether the host is using Docker or supervised processes. Container, image, and volume lists SHALL come from the Docker engine when it is available. Pulling an image SHALL require that engine.

#### Scenario: No Docker engine
- **WHEN** the Docker socket is not reachable
- **THEN** the panel reports the process engine and the images page says images appear when Docker is available
