# Spec Delta

## ADDED Requirements

### Requirement: The homepage dashboard is a grid of named blocks
The homepage dashboard SHALL arrange its readings as named blocks in a grid. The blocks SHALL be Host, Performance, Network, Services, and Inventory. On a wide page the blocks SHALL sit in more than one column. On a narrow page the blocks SHALL stack in one column. The dashboard SHALL NOT be one unbroken vertical list of every reading.

#### Scenario: Homepage shows named blocks
- **WHEN** a person opens `/`
- **THEN** the homepage shows Host, Performance, Network, Services, and Inventory as named blocks, and those blocks are not one unbroken list

#### Scenario: Wide page keeps a grid
- **WHEN** a person opens `/` on a wide page
- **THEN** the dashboard blocks sit in more than one column

#### Scenario: Narrow page stacks the blocks
- **WHEN** a person opens `/` on a narrow page
- **THEN** the dashboard blocks stack in one column

### Requirement: Each dashboard block shows its readings
The Host block SHALL show the host name, uptime, load, and CPU count. The Performance block SHALL show CPU use, memory, and disk, each with a text bar. The Network block SHALL show a receive rate and a send rate for each machine link. The Services block SHALL show how many services are running and each service state as text. The Inventory block SHALL show mount, interface, and engine counts. A service name SHALL remain text and SHALL NOT open that service.

#### Scenario: Performance stays in its block
- **WHEN** a person opens `/`
- **THEN** the Performance block shows CPU, memory, and disk percents with text bars

#### Scenario: Services stay text in their block
- **WHEN** a person opens `/` and the Services block shows a service name
- **THEN** that name is text, and the homepage offers no control that opens the service
