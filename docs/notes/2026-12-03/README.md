# Notes of 2026-12-03

From the architect's session, which ran on from 2026-12-02 without a break: read
`../2026-12-02/README.md` first; the directives, the rules for engineers (two Codex at a
time and Claude for the rest, N-084), the architect's own review of every change under
`vendor/` (N-085) and the Codex sessions' ids are there. Paths in these notes that point
into the session's scratch folder may no longer exist after a reboot.

Last brought up to date at about 02:25 PST. Check `git tag`, `git branch -v`,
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

## The sixth by-hand session and the fifth grade (01:20)

`by-hand-6-on-v0.33.1.md` (parts in `by-hand-6/`): "No, a SolidWorks user still needs a
guide"; the tester's marks 21 of 25, 21 of 25 and 15 of 20; 17 of the 20 earlier findings
repaired, 3 in part; all three parts (a flanged hub, a finned block, a clevis) finished,
every volume equal to the hand figure and every STEP round trip identical. The worst new
finding: Sketch on Face on a face that lost its lasting name after a cut or a Mirror lands
silently on the base plane. **The fifth grade: 85 of 100** (it does what it says 21, tells
the truth 21, needs no guide 15, the code can be kept 19, the record is honest 9); the
grades before it were 78, 72 and 66. Decision N-090 orders the next batch.

## State at 02:25

- Tagged today: `v0.33` (00:40), `v0.33.1` (01:21, on `a11f7af1`), `v0.33.2` (02:20; its
  release check ran on `54451ebb`, and the commits from there to the tag change documents
  only). 62 tags.
- On `main` after it: v0.33.3 (`words3`, Claude, merged at 02:24 as `3be2e767`): Up to Next
  from every side of a hub, and the window's words. Its release check is running in
  `.worktrees/gate`. The architect read its engine change itself
  (`reports/words3-handback.md`).
- Running:
  - `names2` (Codex, `gpt-6.2-astra`, session `01a232d7-a60e-7431-a5c3-856732af2d20` in
    `.worktrees/v015`, report folder `codex/v015` in the session's scratch folder): a face
    keeps a lasting name through a cut and a mirror. Its first hand-back said "Yes"
    (`reports/names2-report.md`); it went back for one change, because it had built what
    the architect ruled and the ruling was wrong: a face that cannot be named gets a sketch
    fixed at the face's own place that says so, not a refusal
    (`rulings/v015-followup-names2-fixed.md`). The engineer also showed that the designer
    and the architect had misread finding 1: the old sketch was at the face's place (x = 20)
    and only labelled "Right (YZ)".
  - `sketch4` (Codex, `gpt-6.2-sol`, session `01a238e5-b4cb-7bf2-b95e-802cf4cdbfbc` in
    `.worktrees/audit`, report folder `codex/sketchhabits`): a true count of degrees of
    freedom, a diameter across a centreline, Sketch Mirror of points, feature commands
    pressed in an open sketch (`rulings/sketchhabits-followup-sketch4.md`).
  - Review H (Claude, `.worktrees/reviewB` detached at `54451ebb`, work folder `reviewH`):
    v0.33 to v0.33.2 read and run by a reviewer who wrote none of it
    (`rulings/review-h-brief.md`).
- Changelog headings are numbered in landing order at the merge: `words3` asked for
  v0.33.5 and is v0.33.3; `names2` (asked v0.33.3) and `sketch4` (asked v0.33.4) take the
  next two as they land.
- Next: the release check of v0.33.3 and its tag; merge `names2` and `sketch4`; review H's
  findings assigned; then the seventh by-hand session for the sixth grade.

## What is in this folder

- `reports/`: engineers' reports and hand-backs of this date.
- `rulings/`: briefs and follow-ups of this date.
