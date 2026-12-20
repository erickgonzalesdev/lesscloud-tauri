# Tasks

## 1. Move the command list with the arrow keys

- [ ] 1.1 Confirm `openspec/specs/panel-shell/spec.md` exists and still contains the command-line requirement this change modifies. Verify with `openspec show panel-shell --type spec`.
- [ ] 1.2 In the command bar, make Up and Down move the highlighted match, stop at the ends, and put the highlighted name in the command line. Verify by opening `:`, pressing Down and Up, and seeing the highlight and the command line change together.
- [ ] 1.3 Leave Tab completion and Enter execution as they are. Verify that Tab still cycles matches and Enter runs the command line.
- [ ] 1.4 Update the key help so it says the arrow keys move the command list. Verify the help overlay shows that line.

## 2. Check the change

- [ ] 2.1 Run `cargo test` and confirm the existing tests pass.
- [ ] 2.2 Run `openspec validate command-bar-arrow-selection --strict` and confirm the change validates.

## Workflow follow-up

- Archive `command-bar-arrow-selection` only after `panel-shell` is in `openspec/specs/` and the tasks above are done.
