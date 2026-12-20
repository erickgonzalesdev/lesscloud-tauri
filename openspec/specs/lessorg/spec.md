# lessorg Specification

## Purpose

Lets a person read and edit an Org-style outline of headings, with zoom, tags, and keyboard movement through the tree.

## Requirements

### Requirement: The outline can be read and changed
The system SHALL show the outline as a tree of headings. A person SHALL be able to open a heading, zoom to it, create a heading, and save an edit. Saving SHALL persist the heading so a later read returns the new text. The first start SHALL seed an outline when one is provided.

#### Scenario: Read a heading
- **WHEN** a person selects a heading and presses Enter
- **THEN** the heading opens for reading

#### Scenario: Save an edit
- **WHEN** a person edits a heading and runs `:w`
- **THEN** the heading is stored and a later read shows the saved text

### Requirement: Outline keys stay inside lessorg
On the outline, `j` and `k` SHALL move the selection, `l` SHALL expand or enter a child, `h` SHALL collapse or move to the parent, Tab SHALL zoom, `o` SHALL start a new heading, `t` SHALL open tags, and `/` SHALL focus the outline filter. On a read or edit page, `e` SHALL edit and `u` or `h` SHALL return to the zoomed heading.

#### Scenario: Move down the outline
- **WHEN** the outline is open and the person presses `j`
- **THEN** the next visible heading is selected

#### Scenario: New heading
- **WHEN** the person presses `o` on the outline
- **THEN** the new-heading page opens
