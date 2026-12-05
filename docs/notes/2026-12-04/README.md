# Notes of 2026-12-04

The batch in work is v0.34.1 (repairs only; decisions N-099 to N-103). Its reviews,
hand-backs and briefs are in `../2026-12-03/` (the batch began there and its files stay
together); this folder holds what begins today.

## State at 17:26: picked up after a restart of the machine

- The machine was restarted at about 14:40 (the last commit before it: 05:45). Every
  agent of the session and the session's scratch folder were lost; nothing else was:
  every merge, review, hand-back and brief had been committed. The new scratch folder is
  `/private/tmp/claude-501/s/283008210176/scratchpad` (`run/gate5.sh` is the release
  check, rewritten there).
- **On `main` (`2d48dd98`)**: sixteen pieces of v0.34.1, each reviewed (the list is in
  `../2026-12-03/README.md`, "State at 02:50", plus `digits4` at 03:32 and `delete6` at
  05:24).
- **Not merged**: `hole3` (a repeater's copies; four reviews; the fourth,
  `../2026-12-03/review-k-repairs-before-merge.md`, last section, holds it for untrue
  words on the designer's own case and for copies that land on each other counted as
  cut); `sketch8` (new capability, held by N-101).
- **Started at 17:25, three of the five places**, all Claude (Opus 5.5, high effort):
  a fresh engineer on `hole3` (`../2026-12-03/rulings/hole5-brief.md`, `.worktrees/v017`);
  a full check of `main` as it stands (`run/gate5.sh v0.34.1-pre`, `.worktrees/gate`);
  a fresh reviewer's hour on the merged whole, decision N-100's condition for the tag
  (`../2026-12-03/rulings/review-m-brief.md`, `.worktrees/v018`).
- **Then**: `hole3` reviewed and merged; the release check on that tree; the tag
  `v0.34.1`; the ninth by-hand session (`../2026-12-03/rulings/by-hand-9-brief.md`; its
  work folder has to be made again from `../2026-12-03/by-hand-8/`); the eighth grade.
- **A file found in the repository's root, `prompt.txt`** (untracked, written at 11:28):
  "after continuing, start using more new codex workers and less opus workers as each one
  completes - around 50%/50% ratio". Decision N-102 stops Codex until the owner says
  otherwise, and a file on disk is not the owner saying so in the session: not acted on;
  the owner was asked. The file was left as it is.
- Another session of the owner's is building in the platform checkout (`../mp/makepad`,
  unchanged at `15cf31c3a`; `../mp/relax` at `dec2c5b01`): not touched.

## State at 17:58: the review of the merged whole holds the tag for one loss of work

- **Review M** (a fresh Claude reviewer, 17:25 to 17:55; `review-m-merged-whole.md`, probes
  in `review-m-probes/`). Every fault that held the last tag is held on the merged tree,
  on the hidden window, by the saved file (a cancelled Plane, a Revolve's axis list left,
  Use Pick then Plane, a Loft's and a Sweep's receipt, a recent file opened while a tool
  waits, "Delete ... only" on the designer's plate with its repair, the sheave's Revolve
  Cut by two new routes, the clamp step by step with its STEP file). Six of the seven
  pairs where repairs meet hold. All the tables pass on `main`, and three faults put back
  fail them.
- **M1, a loss of work, new since v0.34**: with Edges open on one Fillet, a row or a
  part's heading pressed in the tree is selected in the status's words only; the
  selection from before Edges is put back over it, and Delete (or Shift+Delete) removes
  what the person did not choose, a whole part in the worst case. It is where "Edges is a
  visit" meets "leaving a tool leaves what you had selected"; no table held it.
- **Sent at 17:57 to a fresh engineer** (`visit5-brief.md`; `.worktrees/fixhist`, branch
  `visit5`): what the person selects while a tool is open is what is selected; one
  invariant asserted after every step of the visit's table (what the status says is
  selected, what the tree lights, what Properties shows and what Delete would remove are
  the same); the exit "a row or a heading pressed in the tree" for every tool and stage.
- The record corrected: the changelog said the clamp read 51127.8 "after the bore went
  to 24"; that figure is the clamp after the designer's whole change (bore 24, height 40,
  width 56); with the bore alone at 24 it reads 38310.3.
- Running, three of five: the full check of `main` (since 17:24), `hole3`'s fresh
  engineer, `visit5`.
