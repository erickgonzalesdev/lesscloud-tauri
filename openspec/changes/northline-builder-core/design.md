# Design

## Context

See proposal.md for motivation. Northline today lists sites, edits a flat content form, edits a few source files, and serves a hand-rolled HTML string as "preview". `:build` / `b` only rewrite that string. App keys handle those actions outside the command catalog; when Northline is the open host app, completions are mostly `theme` and `help`.

The pre-migration builder (`website-builder`) already had Hugo → `dist/`, a three-pane IDE with inline preview, and a qutebrowser/vimiv command table where keys dispatch named commands. This change brings that builder core into the panel's Normie + command-bar shell without restoring capture, inbox, or Cloudflare deploy.

## Goals / Non-Goals

**Goals:**

- Make Hugo the source of truth for preview output.
- Put an inline preview beside the site work.
- Register Northline verbs in the shell catalog and route keys through those verbs.
- Restore a thin `:set` / `:get` / `:fields` layer over content and theme params.

**Non-Goals:**

- Capture, inbox, Stripe, accounts, CF deploy, health checks, pages/assets helpers, site shell.
- Pixel-matching lessweb chrome; keep the panel's shadcn/Geist shell.
- Full original STYLE_CMDS surface in one change — ship a small durable field set first.
- Changing the desktop suite repository in this change.

## Decisions

### Commands first; keys are aliases

Northline exposes a command table (name, aliases, description, optional value hints). The panel merges that table into completions while Northline is open. Keys such as `b`, `p`, and `1`/`2`/`3` dispatch the matching command name through the same runner as `:build`, `:preview`, and `:source` / `:content` / `:ops`. Desk `j`/`k`/Enter/`n` stay navigation/focus, matching the existing desk behavior.

Alternative: keep ad-hoc `onKey` handlers next to `onCommand`. Rejected — that is how the hollow migration diverged from the panel model.

### Real Hugo build on the panel host

Build invokes Hugo against the site's source tree (scaffolded from a Hugo master template, not the hand-rolled HTML renderer). Output lands in that site's `dist/`. Preview HTTP serves files from `dist/`. The panel image and local/dev path must include a Hugo binary (same constraint the original Railway image had).

Alternative: keep the HTML stub and call it preview. Rejected — that is the hollow core we are replacing.

Alternative: build in a sidecar container per site. Deferred — more moving parts than this wedge needs; a host Hugo binary matches the original.

### Inline preview pane

On source/content/ops, show a side (or stacked-on-narrow) preview of the last successful build. `:preview` / `p` reloads or toggles that pane; a separate-tab open remains. If there is no successful build, the pane says to build.

Alternative: preview only in a new tab. Rejected — the original IDE's value was seeing the site while editing.

### Thin field vocabulary first

Ship `:set`, `:get`, and `:fields` for a small set of content and theme fields that already map into Hugo config (title, tagline, intro/about, contact, a few color/type/layout params, presets if cheap). Forms remain for insert-mode bulk edit of the same data. Expand the field list in a follow-up rather than cloning every original STYLE_CMD now.

Alternative: port the full original command vocabulary in one change. Deferred — too wide for the first wedge; the contract matters more than completeness.

### Keep desk / source / content / ops paths

Path-as-address stays. Do not restore pages/assets tabs or the allowlisted terminal in this change. Source remains file list + editor; create/delete file and shell can follow.

## Risks / Trade-offs

- [Hugo missing on the host breaks build] → Install Hugo in the panel image and document the local/dev requirement; failed builds surface a clear message.
- [Master template + site data model drift from the original] → Start from the original hugo-master ideas, keep fields small, and grow the vocabulary later.
- [Inline preview layout fights the current single-column forms] → Use a two-pane layout on wide viewports; stack on narrow.
- [People expect deploy after build] → Ops can say deploy is not in this change; build + preview are the wedge.
- [Catalog merge when Northline is open could hide panel verbs] → Merge Northline commands with host/panel commands; do not replace the whole catalog.

## Migration Plan

Ship behind the usual panel deploy on Railway. Existing sites keep their `site.json` / content; first successful `:build` writes real Hugo `dist/`. Roll back by restoring the previous panel build. No capture or commerce data is involved.

## Open Questions

- Exact initial field list for `:fields` (can trim or extend during apply without changing the requirement shape).
- Whether suite-desktop Northline shares this build path in the same change or only after the panel path is proven (panel is the test host for now).
