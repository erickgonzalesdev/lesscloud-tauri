# Spec Delta

## ADDED Requirements

### Requirement: The homepage shows a fixed dashboard
The homepage SHALL show a fixed read-only dashboard and SHALL NOT show the command launcher. The dashboard SHALL show the host name, uptime, load, and CPU count. It SHALL show how many services are running, each service state as text, how many mounts and interfaces exist, and the engine. A service name on the dashboard SHALL NOT open that service.

#### Scenario: Homepage shows the dashboard
- **WHEN** a person opens `/`
- **THEN** the homepage shows the host name, uptime, load, CPU count, service states, mount count, interface count, and engine, and it does not show the command launcher

#### Scenario: A dashboard service name does not open the service
- **WHEN** a person opens `/` and the dashboard shows a service name
- **THEN** that name is text, and the homepage offers no control that opens the service

### Requirement: The dashboard shows current performance
The dashboard SHALL show current CPU use, memory, and disk. Each of those percents SHALL also show a text bar. The dashboard SHALL show a receive rate and a send rate for each machine link. Loopback, Docker bridges, and container links SHALL NOT appear in those rates.

#### Scenario: Performance percents show bars
- **WHEN** a person opens `/`
- **THEN** the dashboard shows CPU use, memory, and disk percents, and each of those percents has a text bar

#### Scenario: Machine link rates stay on the dashboard
- **WHEN** a person opens `/` on a host with a machine link, loopback, and a container link
- **THEN** the dashboard shows a receive rate and a send rate for the machine link, and it does not show those rates for loopback or the container link

### Requirement: The homepage uses the bottom command bar
On the homepage, the panel SHALL start in normal mode. `:` SHALL open the command bar at the bottom of the screen. Escape SHALL close that bar and run nothing.

#### Scenario: Colon opens the homepage command bar
- **WHEN** a person opens `/` and presses `:`
- **THEN** the command bar opens at the bottom of the screen

#### Scenario: Escape closes the homepage command bar
- **WHEN** the homepage command bar is open and the person presses Escape
- **THEN** the command bar closes and no command runs
