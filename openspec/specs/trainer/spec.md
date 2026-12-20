# trainer Specification

## Purpose

Drills editor and stack key sequences, scores each attempt, and remembers which drills have been cleared.

## Requirements

### Requirement: A drill accepts the expected keys
The system SHALL present a drill for the chosen editor and stack. It SHALL advance when the person enters the expected key or chord, and SHALL count a miss when the key is wrong. Clearing a drill SHALL be stored so a later visit still shows it cleared. The chosen editor and stack SHALL be remembered.

#### Scenario: Correct key advances
- **WHEN** the current step expects a key and the person presses that key
- **THEN** the drill moves to the next step

#### Scenario: Progress survives a reload
- **WHEN** a person clears a drill and later reopens trainer
- **THEN** that drill is still marked cleared

### Requirement: Trainer keeps shell commands available
While trainer is open, `:`, `?`, and `f` SHALL still reach the shell. Other keys SHALL go to the drill instead of moving the shell selection.

#### Scenario: Command line still opens
- **WHEN** trainer is focused and the person presses `:`
- **THEN** the shell command line opens
