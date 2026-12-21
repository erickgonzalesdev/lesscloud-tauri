# Tasks

## 1. Centered homepage launcher

- [ ] 1.1 Put the homepage launcher in a centered column narrower than the page, and verify opening `/` shows that column with space on both sides
- [ ] 1.2 Make the launcher command line and list text larger than the top bar text, and verify the launcher text is larger than the mode and name in the top bar
- [ ] 1.3 Remove the border and box from the launcher list and the launcher command line, and verify opening `/` shows neither a border nor a box around them
- [ ] 1.4 Extend the launcher list to the bottom edge of the screen, and verify the list reaches that edge while the status line stays visible over it and shows `/`

## 2. Other command bars

- [ ] 2.1 Leave the command bar on a panel page other than the homepage at the bottom, and verify `:` on `/storage` opens the command bar at the bottom
- [ ] 2.2 Leave an app command bar at the bottom when the app shows one, and verify `:` in that app opens the command bar at the bottom
- [ ] 2.3 Update the panel notes so the homepage launcher look matches this behavior, and verify the notes match what the panel does

## 3. Check the panel

- [ ] 3.1 Run `npm test` and verify the existing tests pass
- [ ] 3.2 On the local panel, open `/` and confirm the centered borderless launcher reaches the bottom, then open `/storage`, press `:`, and confirm the command bar stays at the bottom
- [ ] 3.3 On the current Railway panel, open `/` and confirm the centered launcher, the larger text, the list at the bottom, and no border around the list or the command line
- [ ] 3.4 Run `openspec validate rofi-launcher --strict` and confirm the change validates

## Workflow follow-up

- Archive `panel-launcher` before archiving this change, after the earlier changes named in `panel-launcher`.
- Archive this change after review.
