# Proposal

## Why

Northline in the panel kept a thin desk and CMS shell after the migration, but lost the builder core: a real Hugo build, a useful preview, and a command vocabulary for site fields. Keys and `:commands` also diverge — app keys take ad-hoc paths, and Northline verbs are missing from the command catalog. Restore the freelancer IDE generally, and make commands the real API with keys as aliases.

## What Changes

- **BREAKING** `:build` / `b` run a real Hugo build into the site `dist/` instead of rewriting a hand-rolled HTML preview and calling that "built".
- A site view shows an inline preview of the last successful build (reload / toggle via command), not only an external tab.
- Northline registers its commands in the shell catalog while the app is open (`:w`, `:build`, `:preview`, `:set`, `:get`, `:fields`, `:e`, `:desk`, `:new`, tab/view switches, and related aliases).
- **BREAKING** Northline keys dispatch those named commands (same runner as `:…`), matching the panel binding model. They no longer use a separate ad-hoc key path for the same actions.
- A thin field vocabulary returns: `:set`, `:get`, and `:fields` for content and theme params that feed Hugo config; forms remain for insert-mode editing.
- Desk, source, content, and ops views stay. Source stays file-list + editor.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `northline`: Real Hugo build and inline preview; command catalog and key→command dispatch; `:set` / `:get` / `:fields` for site fields.

## Impact

- Northline UI, site store / build path, preview serving, and the panel command catalog when Northline is open.
- Hugo must be available on the panel host (local and Railway image).
- Out of scope for this change: capture site, inbox (leads/orders/bookings), Stripe, auth accounts, Cloudflare deploy, health checks, pages/assets helpers, and the allowlisted site shell. Those can follow once the builder core is solid.
- The desktop suite is unchanged except where it shares Northline through the same app surface later.
