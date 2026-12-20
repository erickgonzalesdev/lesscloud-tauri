# Tasks

## 1. Run the highlighted command on Enter

- [x] 1.1 Confirm `openspec/specs/panel-shell/spec.md` exists and still contains the command-line requirement. Verify with `openspec show panel-shell --type spec`.
- [x] 1.2 Make Enter run the highlighted match when the typed text is only the start of that command. Verify by typing `:net`, pressing Enter, and seeing the network page.
- [x] 1.3 When more than one command matches, make Enter run the highlighted one. Verify by typing a shared prefix, moving the highlight with Down, pressing Enter, and seeing that highlighted command run.
- [x] 1.4 Keep words typed after the command as arguments. Verify by typing a prefix of a command that takes an argument, then the argument, pressing Enter, and seeing that command run with the argument.
- [x] 1.5 Leave an empty command line and an unmatched command as they are. Verify that Enter on an empty line runs nothing, and that Enter on a command with no match reports that the command is unknown.
- [x] 1.6 Leave Tab and the arrow keys as they are. Verify that Tab still cycles matches and that Up and Down still move the highlight and the command line together.

## 2. Check the change

- [x] 2.1 Run `cargo test` and confirm the existing tests pass.
- [x] 2.2 Run `openspec validate command-bar-enter-selection --strict` and confirm the change validates.

## Workflow follow-up

- Archive `command-bar-enter-selection` only after the tasks above are done.
- Archive `command-bar-arrow-selection` separately so the command-line requirement records the arrow keys.
