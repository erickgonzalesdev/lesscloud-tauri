# grid-synth Specification

## Purpose

Lets a person edit a pattern song, shape instruments, arrange order, play the song, and save songs for later.

## Requirements

### Requirement: The current song can be edited and saved
The system SHALL load the current song, including a seeded song on first start. A person SHALL be able to change pattern steps, instrument values, and order, then save. A saved song SHALL be listed and readable again. `:bpm` SHALL set the tempo when a number is given.

#### Scenario: Save the current song
- **WHEN** a person changes the song and runs `:w`
- **THEN** the song is stored and a later load returns the saved song

#### Scenario: Set tempo
- **WHEN** a person runs `:bpm 120`
- **THEN** the current song tempo is 120

### Requirement: Grid-synth keys edit and play
`1` through `4` SHALL open pattern, instrument, order, and songs. `j` and `k` SHALL move the row. On the pattern, `h` and `l` SHALL move across cells, `w` and `b` SHALL change track, `x` or delete SHALL clear the step, and `[` and `]` SHALL change octave. Space SHALL start or stop playback. `:play` and `:stop` SHALL do the same. `:pattern`, `:instrument`, `:order`, and `:songs` SHALL open those pages.

#### Scenario: Clear a step
- **WHEN** a pattern cell is selected and the person presses `x`
- **THEN** that step is cleared

#### Scenario: Play the song
- **WHEN** a person runs `:play`
- **THEN** the song starts playing
