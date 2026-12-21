# Spec Delta

## MODIFIED Requirements

### Requirement: A person can deploy and control a service
The system SHALL create a service from an id and an image, with optional ports, command, volume, and health path. On a Docker host it SHALL create the container, publish the port, mount the volume, and write a compose file. Without Docker it SHALL run the command as a supervised process. A person SHALL be able to start, stop, restart, inspect logs, read the compose file, and remove a non-catalog service. `s`, `x`, `r`, and `o` SHALL wait for a service.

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

### Requirement: Service keys wait for the command to be finished
`o`, `s`, `x`, and `r` SHALL open `launch`, `start`, `stop`, and `restart` and wait. Finishing one of those commands SHALL act on the named service. Enter with no service name SHALL use the selected service. Pressing the key alone SHALL NOT act on the selected service.

#### Scenario: o waits before launch
- **WHEN** a service is selected and the person presses `o`
- **THEN** the command line shows `launch` and a space, and the selected service does not open yet

#### Scenario: Finish stop for a named service
- **WHEN** notes is running, the person presses `x`, types `notes`, and presses Enter
- **THEN** notes stops

#### Scenario: Enter after o uses the selected service
- **WHEN** a running service is selected, the person presses `o`, and the person presses Enter without naming another service
- **THEN** that service opens in a new tab
