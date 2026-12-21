# Spec Delta

## MODIFIED Requirements

### Requirement: The instance page summarizes the host
The system SHALL show how many services are running, how many are known, and how many mounts and interfaces exist. The status line SHALL include the hostname. The panel SHALL refresh host and service status while the person is outside an app. The instance page SHALL show the homepage dashboard, including current CPU use, memory, disk, and a receive rate and a send rate for each machine link.

#### Scenario: Overview loads
- **WHEN** a licensed person opens the instance page
- **THEN** the page shows the host name, uptime, load, CPU count, current CPU use, memory, disk, machine-link rates, running and known service counts, each service state, and mount, interface, and engine counts

## ADDED Requirements

### Requirement: The instance page reads current performance
The system SHALL read current CPU use for the machine. The system SHALL read a current receive rate and send rate for each machine link. Those rates SHALL leave out loopback, Docker bridges, and container links.

#### Scenario: CPU use is a current reading
- **WHEN** a licensed person opens the instance page and the panel has a current CPU reading
- **THEN** the page shows that CPU use as a percent

#### Scenario: Network rate skips container links
- **WHEN** the host has a machine link and a container link
- **THEN** the instance page shows the machine link rate and does not show a rate for the container link
