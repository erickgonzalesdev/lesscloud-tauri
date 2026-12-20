# Tasks

## 1. Check the baseline against the code

- [x] 1.1 Re-read the license, panel shell, host, and inventory code and tests, and correct any delta scenario that does not match current behavior. Verify with `openspec validate baseline-current-behavior`.
- [x] 1.2 Re-read lessorg, Northline, trainer, and grid-synth, and correct any delta scenario that does not match current behavior. Verify that each capability spec still has a purpose, SHALL requirements, and WHEN/THEN scenarios.
- [x] 1.3 Run `cargo test` and confirm the existing panel and core tests still pass, so the baseline did not require a product change.

## 2. Make the repository carry OpenSpec

- [x] 2.1 Run `openspec init --scope project --tools cursor` and verify `.agents/skills/openspec-propose/SKILL.md` and the other installed skill files exist in the repository.
- [x] 2.2 Update `openspec/config.yaml` with `skillsScope: project` and a short context covering the shadcn preset, Geist type and colors, square corners, vim-style interaction, and behavior-first specs. Verify `openspec instructions proposal --change baseline-current-behavior` includes that context.
- [x] 2.3 Run `openspec validate --all` and confirm the change and config validate.

## Workflow follow-up

- Archive `baseline-current-behavior` after the plan is accepted and the tasks above are done, so the deltas become `openspec/specs/`.
- Confirm `openspec list --specs` lists the eight capabilities.
