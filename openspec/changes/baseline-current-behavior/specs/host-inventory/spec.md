# Spec Delta

## Purpose

Shows the machine the panel is running on: overview counts, mounts, network interfaces, containers, images, and volumes.

## ADDED Requirements

### Requirement: The instance page summarizes the host
The system SHALL show how many services are running, how many are known, how many mounts and interfaces exist, and a short host status. The overview SHALL include the hostname. The panel SHALL refresh host and service status while the person is outside an app.

#### Scenario: Overview loads
- **WHEN** a licensed person opens the instance page
- **THEN** the page shows running and known service counts and links to apps, deploy, storage, network, and containers

### Requirement: Storage and network are read from this machine
The storage page SHALL list mounts with filesystem type and used space, including the root mount. The network page SHALL list interfaces with state and addresses, including the loopback interface.

#### Scenario: Root mount
- **WHEN** a person opens storage
- **THEN** the list includes the root mount and its size

#### Scenario: Loopback
- **WHEN** a person opens network
- **THEN** the list includes the loopback interface

### Requirement: Containers, images, and volumes are listed
The containers page SHALL list container name, state, image, and ports. The images page SHALL list tags, id, and size, and SHALL accept an image name to pull. The volumes page SHALL list name, driver, and mount.

#### Scenario: Open images
- **WHEN** a person opens the images page on a Docker host
- **THEN** the page lists images or says there are none, and offers a pull field
