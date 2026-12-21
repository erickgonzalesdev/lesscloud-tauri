# Tasks

## 1. Hugo build and preview

- [x] 1.1 Scaffold each site from a Hugo master template (config + content layouts) instead of the hand-rolled HTML renderer, and verify a new site has Hugo source that `hugo` can read
- [x] 1.2 Implement `:build` / build so it runs Hugo into the site `dist/`, reports failure clearly, and verify a successful build updates `dist/` while a failed build leaves the previous `dist/` in place
- [x] 1.3 Serve preview from that `dist/` (inline and separate-tab), and verify `/preview/{id}/` shows the Hugo output after a successful build
- [x] 1.4 Ensure Hugo is available for local panel runs and the Railway panel image, and verify `:build` works in both environments
- [x] 1.5 Add unit or integration coverage for build success and failure paths, and verify `npm test` covers those cases

## 2. Inline preview and site layout

- [x] 2.1 Add an inline preview pane on an open site (side-by-side on a wide page, stacked on a narrow page), and verify a successful build appears there without leaving Northline
- [x] 2.2 When there is no successful build, show that a build is needed in the preview area, and verify that empty state
- [x] 2.3 Make `:preview` and the preview key reload or toggle the inline pane (separate-tab open still available), and verify both behaviors

## 3. Command catalog and key dispatch

- [x] 3.1 Register Northline commands into the shell catalog while the app is open (write, build, preview, desk, new, edit, set, get, fields, view switches and aliases), and verify `:bu` suggests `build`
- [x] 3.2 Route Northline keys through those named commands (`b` → build, preview key → preview, `1`/`2`/`3` → view commands), and verify pressing `b` runs the same path as `:build`
- [x] 3.3 Keep desk `j`/`k`/Enter/`n` as navigation/focus, and verify desk selection still opens a site
- [x] 3.4 Update panel notes / help so Northline is described as command-first with real build and preview, and verify the notes match

## 4. Field vocabulary

- [x] 4.1 Implement `:set`, `:get`, and `:fields` for a small initial content/theme field set that feeds Hugo config, and verify `:set tagline …` then `:get tagline` round-trips
- [x] 4.2 Persist `:set` so a later `:build` uses the new values, and verify the preview reflects the change after build
- [x] 4.3 Keep content forms for insert-mode editing of the same fields, and verify a form save still writes and rebuilds cleanly

## 5. Check the panel

- [x] 5.1 Run `npm test` and verify the existing and new tests pass
- [x] 5.2 On the local panel, create or open a site, `:set` a field, `:build`, confirm inline preview, and confirm command suggestions list Northline verbs
- [x] 5.3 On the current Railway panel, open Northline, run a build, and confirm preview shows that deploy's Hugo output
- [x] 5.4 Run `openspec validate northline-builder-core --strict` and confirm the change validates

## Workflow follow-up

- Archive completed panel changes that are still open (`dashboard-grid` and predecessors as appropriate) before or with review of this change.
- Archive this change after review.
- Capture/inbox/deploy/shell/pages follow in later changes once this builder core lands.
