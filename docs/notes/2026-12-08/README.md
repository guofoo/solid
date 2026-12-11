# Notes of 2026-12-08

Yesterday's notes: `../2026-12-07/README.md` (its last sections: the owner's pause at
15:12, the change of every worker to Fable 5.2, the release check passed at 17:50).
Nothing ran between 17:52 on the 7th and 23:00 on the 8th: every agent was paused and the
tag waited for the owner.

## State at 23:06 by the clock: v0.34.2 is tagged; the pause is lifted; three fresh engineers on Fable 5.2

- **The owner, at about 23:00, to the two questions of the 7th (tag v0.34.2 now? resume
  the agents on Fable 5.2?): "1. ok. 2. yes".** Decision N-185.
- **`v0.34.2` is tagged** (`2ce1868c`, an annotated tag, local). The program is
  `bd3727bd`'s, which passed the release check alone on the 7th
  (`../2026-12-07/release-check-v0.34.2.txt`: 34 demos, 2500 tests, the comparison 828,
  39 volumes). The changelog's entry says first what is not in it (the edge called
  gone) and ends with the release's known problems; the README's status line and the
  roadmap's rows are changed. The checked build is kept in the scratchpad's
  `main-bin-v0.34.2/`; `.worktrees/gate` stands at the tag.
- **`main`** then opened v0.34.3's entry in the changelog (`73e070da`). A trial
  merge shows `refgone2` and `close2` merge with it without a conflict, **which
  puts their changelog sections inside v0.34.2's entry**: each engineer is told to move
  its section under v0.34.3.
- **Started at 23:05, each a fresh agent on Fable 5.2, high effort, from its hand-over
  note** (`../2026-12-07/handover/`); the three Opus engineers stopped on the 7th are
  not resumed (N-184):
  | branch | worktree | from | agent |
  | --- | --- | --- | --- |
  | `refgone2` (first: the edge called gone) | `.worktrees/refgone2` | `4aff3031` + one uncommitted file | `a22d327920148f5c3` |
  | `close2` (N-182) | `.worktrees/v015` | `3543fbbe` + a draft of two files | `ab1c06eb93b47644e` |
  | `smalls1` (N-178) | `.worktrees/v019` | `89b7fb4c` | `a20c73aabce83f6f7` |
- **To come:** the thirteenth by-hand session on the tagged build (a tester on Fable
  5.2), for the grade of v0.34.2; a reviewer on Fable 5.2 for each branch when its
  engineer sends a head (`refgone2`: a fresh one with review AG's reports 5 and 6;
  `close2`: review AK, already on Fable 5.2, may be resumed; `smalls1`: a fresh one
  with review AJ's two reports).
- **Places, of five:** three engineers; the by-hand tester next; one kept for the
  first review.

## State at 23:07 by the clock: the thirteenth by-hand session started; four of five places in use

- **The thirteenth by-hand session** (a tester on Fable 5.2, agent `a5d8265e14fa87e4a`)
  started at 23:08 on the tagged build (`main-bin-v0.34.2/` in the scratchpad; work
  folder `tester13` there; `by-hand-13-brief.md`): three parts new to it, changed
  hard; the close of a chain; failures and the status bar; the twelfth visit's
  findings; the changelog's claims; its three marks, on which v0.34.2 is graded.
- **At work, four:** the engineers of `refgone2`, `close2`, `smalls1`; the tester.
  **One place is kept** for the first review (a reviewer on Fable 5.2 as soon as an
  engineer sends a head; `refgone2`'s goes first).
