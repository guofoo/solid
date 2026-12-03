# Notes of 2026-12-03

From the architect's session, which ran on from 2026-12-02 without a break: read
`../2026-12-02/README.md` first; the directives, the rules for engineers (two Codex at a
time and Claude for the rest, N-084), the architect's own review of every change under
`vendor/` (N-085) and the Codex sessions' ids are there. Paths in these notes that point
into the session's scratch folder may no longer exist after a reboot.

Last brought up to date at about 00:25 PST. Check `git tag`, `git branch -v`,
`git worktree list` and the top of `CHANGELOG.md` before acting on it.

## State at 00:25

- Tagged: `v0.32.2` (2026-12-02 23:44). On `main` after it: v0.33 "Command first"
  (`habits2`, Codex), whose release check is running on `6587126` (33 of 33 demo scripts
  passed, the tests in progress), and v0.33.1, the sketch findings of the fifth by-hand
  session (`sketch3`, Codex, merged at 00:16 as `197654d`; file version 35).
- Running: the sixth by-hand session (Claude; brief in `rulings/by-hand-6-brief.md`, work
  folder `tester6` in the session's scratch folder, the build in `.worktrees/tester` at
  `197654d`); `seam` (Codex, a new session in `.worktrees/fixhist`: modelling rules, the
  meaning of a picked face and typed replies moved behind the engine, with nothing a person
  can see changed; prompt in `../2026-12-02/rulings/seam-prompt.md`); `tourfix` (Claude,
  `.worktrees/v016`: what the README's reader found; brief in
  `../2026-12-02/rulings/tourfix-brief.md`; its first ruling, a Hole repeated when a
  feature follows it, waits for `seam` to land).
- The README was followed to the letter on v0.33 between 23:45 and 00:10
  (`../2026-12-02/readme-tour-on-v0.33.md`): 72 of 104 sentences as written, 3 differing,
  five product faults.
- The fourth grade, on v0.32, is 78 of 100. The fifth follows the sixth by-hand session.

## What is in this folder

- `reports/`: engineers' reports and hand-backs of this date.
- `rulings/`: briefs and follow-ups of this date.
