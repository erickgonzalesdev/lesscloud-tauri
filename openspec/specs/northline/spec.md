# northline Specification

## Purpose

Lets a person keep client sites, edit their content and source files, rebuild them, and preview the result.

## Requirements

### Requirement: Sites can be listed, created, and edited
The system SHALL list sites on the desk. A person SHALL be able to create a site with a name, open it, and save its content. Each site SHALL expose its source files, and a saved file SHALL be readable again. A missing site SHALL say it is not on this desk.

#### Scenario: Create and open a site
- **WHEN** a person names a new site and adds it
- **THEN** the site appears on the desk and can be opened

#### Scenario: Save a source file
- **WHEN** a person edits a source file and runs `:w`
- **THEN** the file is stored and opening it again shows the saved text

### Requirement: Northline keys cover desk, content, source, and preview
On the desk, `j` and `k` SHALL move the selection, Enter SHALL open the selected site, and `n` SHALL focus the new-site name. Inside a site, `1` SHALL open source, `2` content, and `3` ops. `p` SHALL open the preview, `b` SHALL save and mark the site built, and `i` SHALL focus the editor. Commands SHALL also write, build, preview, switch those views, open a named source file, return to the desk, and start a new site.

#### Scenario: Preview a site
- **WHEN** a site is open and the person presses `p`
- **THEN** the site preview opens

#### Scenario: Return to the desk
- **WHEN** a person runs `:desk`
- **THEN** Northline shows the site list
