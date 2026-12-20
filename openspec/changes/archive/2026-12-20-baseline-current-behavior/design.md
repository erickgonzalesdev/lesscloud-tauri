# Design

## Context

See proposal.md for motivation. `openspec/specs/` is empty. The panel, host, and four apps already behave as described in the delta specs. OpenSpec skills currently live only in the machine home folder, which this Cursor checkout does not load.

## Goals / Non-Goals

**Goals:**
- Land current behavior as main specs, without changing the running product.
- Make the skill files part of the repository so Cursor can invoke them from this checkout.
- Give later proposals a short set of constraints that the code does not state by itself.

**Non-Goals:**
- Implementing NAS, VMs, backups, identity, or other `CONTEXT.md` items the code does not do yet.
- Rewriting the panel or the apps.
- Recording every historical commit as its own archived change.

## Decisions

- Specify current behavior, not the longer product vision. A baseline that describes unbuilt features would make the next delta lie. Alternatives considered: copy `CONTEXT.md` into specs, or leave specs empty and let the next change document only its slice. The empty start is OpenSpec's usual brownfield path; this change backfills because the request asked for the existing system to be specified.
- Use one flat capability per user-facing area. The project has no existing spec folders, and these names can own later requirements.
- Install skills with project scope for Cursor. Global skills stay on the machine, but a checkout is what Cursor in the browser can see. Alternatives considered: leave skills global, or also install the Grok skill links. Cursor is the tool named for this setup.
- Keep `config.yaml` context short: plain shadcn preset `buFzo9A`, Geist type and colors, square corners, no icons unless a control cannot be named, vim-style interaction, and specs that describe behavior rather than file names.
- Apply does not edit product code. It checks each scenario against the current code and tests, installs the project skills, updates config, and stops. Archive then copies the deltas into `openspec/specs/`.

## Risks / Trade-offs

- [A baseline can freeze a bug as if it were intended] → Specs describe observed behavior. A later change modifies the requirement when the behavior should change.
- [A missed key or page makes the spec incomplete] → Apply re-reads the shell, host, and app code against each scenario and corrects the delta before archive.
- [Project skills drift from the installed CLI] → `openspec update` refreshes the committed skill files after a CLI upgrade.
