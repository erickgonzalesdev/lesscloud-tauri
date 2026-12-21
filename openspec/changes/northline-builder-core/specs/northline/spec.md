# Spec Delta

## ADDED Requirements

### Requirement: Hugo build writes a previewable dist
When a person builds an open site, the system SHALL run Hugo against that site's source and write the result into the site's build output. A successful build SHALL make that output available as the site preview. A failed build SHALL leave the previous preview in place and report that the build failed.

#### Scenario: Build succeeds
- **WHEN** a site is open and the person runs `:build` or the bound build key
- **THEN** Hugo runs for that site and the preview shows the new build

#### Scenario: Build fails
- **WHEN** a site is open, the person runs a build, and Hugo fails
- **THEN** the person sees that the build failed and the previous preview remains

### Requirement: Inline preview for the last build
While a site is open, the system SHALL show an inline preview of the last successful build when one exists. `:preview` and the bound preview key SHALL reload or toggle that preview. Opening the preview in a separate tab remains available.

#### Scenario: Preview after build
- **WHEN** a site has a successful build and the person is on that site
- **THEN** an inline preview of that build is available without leaving Northline

#### Scenario: Preview before any build
- **WHEN** a site has never built successfully
- **THEN** the preview area says a build is needed

### Requirement: Northline commands appear in the catalog
While Northline is open, the command bar SHALL list Northline's verbs in its suggestions, including write, build, preview, desk, new, edit, set, get, fields, and the view switches. Those verbs SHALL run through the same command runner as other panel commands.

#### Scenario: Complete a Northline verb
- **WHEN** Northline is open and the person types `:bu` in the command bar
- **THEN** `build` appears among the suggestions

### Requirement: Site fields via set, get, and fields
On an open site, `:set` SHALL write a named content or theme field, `:get` SHALL show the current value of a named field, and `:fields` SHALL list the supported fields. A successful `:set` SHALL persist so a later build uses the new value. Forms MAY still edit the same fields in insert mode.

#### Scenario: Set then get a field
- **WHEN** a site is open and the person runs `:set tagline Harbor Cafe`
- **THEN** `:get tagline` shows `Harbor Cafe`

#### Scenario: List fields
- **WHEN** a site is open and the person runs `:fields`
- **THEN** the supported field names are listed

## MODIFIED Requirements

### Requirement: Northline keys cover desk, content, source, and preview
On the desk, `j` and `k` SHALL move the selection, Enter SHALL open the selected site, and `n` SHALL focus the new-site name. Inside a site, view, build, and preview keys SHALL run the same named commands as `:source`, `:content`, `:ops`, `:build`, and `:preview`. `i` SHALL focus the editor. Commands SHALL also write, switch views, open a named source file, return to the desk, start a new site, and set or get site fields.

#### Scenario: Preview a site
- **WHEN** a site is open and the person presses the preview key
- **THEN** the site preview reloads or toggles through the preview command

#### Scenario: Build key runs build
- **WHEN** a site is open and the person presses the build key
- **THEN** the build command runs for that site

#### Scenario: Return to the desk
- **WHEN** a person runs `:desk`
- **THEN** Northline shows the site list
