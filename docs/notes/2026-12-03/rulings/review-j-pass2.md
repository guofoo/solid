Your review this morning changed the day: decision N-095 withheld the tag of v0.34 on
your first and third findings, all nine went to the engineers who wrote that code, and
every repair is merged. v0.34 is now tagged. This is the second pass I owe the work: the
repairs of your findings were written by the same engineers of the other kind, and
nobody but their authors has read them. A reviewer of the other kind is doing the same
for the Claude-written repairs at this moment, and a designer is using the build by hand.

**You are in another folder this time**: work only in
/Users/edwardtan/git/solid-new/.worktrees/reviewA , detached at the commit tagged `v0.34`
(everything below is committed there). Your scratch folder is the one you had; write
this pass to `review-j2.md` in it as you go, and keep its throw-away tests under
`probes2/` there. Your probes of the first pass are still in `probes/`.

## What to review

Three pieces, merged since your tree (`fb7b373e`), all written by Codex engineers:

- **v0.33.13, the centreline stays for every typed value** (`sketch7`, merge `e1b51975`;
  your findings 1 and 7b). A held solve that converged is finished from its own pose
  and no longer thrown away; a reference that must move is named with how far; a
  mirrored point keeps its line. `crates/model/src/document/sketch.rs`,
  `crates/engine/src/sketch/solver.rs`. Hand-back:
  docs/notes/2026-12-03/reports/sketch7-report.md .
- **v0.33.14, what you typed is what is saved** (`draft1`, merge `5e9a346d`; the other
  review's first finding, loss of work). A field a person is typing in is left alone by
  every refresh, through one function, `publish_panel_text`, with thirteen call sites;
  an answer for an older revision changes nothing. `app/src/refresh.rs`,
  `app/src/fields.rs`, `app/src/replacement.rs`, `app/src/replies.rs`. Hand-back:
  docs/notes/2026-12-03/reports/draft1-report.md .
- **v0.33.15, a Hole opposite a hole** (`hole2`, merge `59d3f1e6`; your findings 2, 4b,
  5 and 8, and two of the other review's). Up to Next looks at the whole drill; From
  end is measured from a named shoulder or from the rim's exact extreme (file version
  42); the obround's round end is exact again, by a change in the kernel's facade
  (`vendor/csg_brep_model/src/tess.rs`, commit `7c6f2e6c`, which the architect has
  read: probe what follows from it in the engine, do not review the kernel); Other end
  pressed while the input rebuilds; a radial Hole through a cone; the straightness test
  at 1e-8 mm. Hand-back: docs/notes/2026-12-03/reports/hole2-report.md .

Not in this pass: the Claude-written work (Delete, Edges, Revolve Cut, the ties, the
digits, the status, Replace Reference, the guards: the other reviewer has them), your
findings 3, 4, 6 and 7 (repaired by Claude engineers, in the other reviewer's pass), and
the known problems the changelog lists under v0.34 and v0.33.13 to v0.33.15.

## Probes I want run at least (add your own)

- **Your nine, again.** For findings 1, 2, 4b, 5, 7b and 8, run the probe as you left it
  and say: repaired, not repaired, or repaired but. A line each. (For 3, 4, 6 and 7 one
  line each if the old probe runs as it is; no more.)
- **The centreline, one step to the side.** Your scan found a band of typed values where
  the hold was dropped. Scan again, wider: every 0.1 from a quarter of the value to
  three times it, on the seventh session's two shaft files
  (`docs/notes/2026-12-03/by-hand-7/`), on a fresh profile beside a centreline that is
  horizontal, vertical, at 30 degrees, and not through the origin; with a diameter, a
  radius, two diameters at once, a diameter and a length that share a corner; with the
  centreline fixed, free, and tied to the origin by one end. Count: the centreline
  moved and nothing said (the worst), moved and said, held. Then the case the repair
  names: a reference that MUST move. Is the notice true to the micron, said once, and
  the same after Undo and Redo? Is any edit refused that v0.33.5 accepted (your
  baseline of 2,384 edits)? CPU time of the solve against your baseline, in counts.
- **What you typed.** The repair's claim is a class: no refresh writes over a field a
  person is typing in. Find a fourteenth call site: a field refreshed by something that
  is not `publish_panel_text` (a list, a checkbox beside the field, the sketch's
  dimension box in the view, the Hole's From end and Angle, a pattern's count, a
  rename in the tree, a part's placement, the Delete bar opening, Edges opening, Undo
  from the keyboard while the field has focus, a file reloaded by recovery). For each:
  type, let a late answer arrive, press Return, save, reopen: which value is in the
  file? And the other side: is a field ever left showing a stale value after focus
  moves away without Return? Ten runs of each, by counts.
- **Opposite holes and Up to Next.** Three and four radial holes at one height meeting
  in the middle of a solid shaft (no bore): where does each stop and what volume, by
  hand figure (state the closed form, check it twice)? A second hole crossing the first
  at 90 degrees but 3 mm higher, so the drills overlap by part of a diameter; a hole
  into a keyway from the far side; into a bore that an earlier Revolve Cut groove
  widens; Up to Next when the next void is a blind hole's bottom. Is any body called
  exact that is not, or a stop put in the wrong place?
- **From end.** On a cylinder whose end is a fillet, a chamfer, a slanted cut, a dome, a
  stepped shoulder: what does the panel name as the datum, is the number the true
  distance to it, and does a file of version 38 keep the seat it had? Other end pressed
  once and twice while the input rebuilds, then a typed coordinate before the answer.
- **The facade's change.** Bodies whose faces have interior refinement samples close
  together: a long thin obround, a 0.01 mm fillet, a cylinder of radius 1000 with a
  0.5 mm hole, a cone near its apex. Exact or approximate, and is the volume the hand
  figure? Run `tools/gate/volumes.sh` and say what it printed.

## Rules

Those of your first brief, unchanged: read-only for the product code; throw-away tests
kept under `probes2/` and removed from the worktree, which ends clean
(`git status --short` empty); edit files only in the worktree named above and in your
scratch folder; no network, no installs, no external crates; offline builds with
`CARGO_BUILD_JOBS=6`; the app only with its window hidden and folders of your own
(`SOLID_DATA_DIR`, `SOLID_LOCK_DIR`), stopped with the remote client's `quit`, never
kill or pkill; never Open, Import STEP, Save As or an Export button; never Save a
document with no path; a test waits for a fact and takes its temporary folder from
`TempPlace`. The machine runs at most five engineers at once; you are one of them. Do
not touch `.worktrees/tester` or `.worktrees/reviewB`.

## What I want back

`review-j2.md`, in the form of your first review (a verdict in its first line; the
table of your nine; new findings worst first with file, line and a scenario, each
CONFIRMED or SUSPECTED, with its severity: loss of work, wrong geometry or numbers,
wrong behaviour, cosmetic; a line per probe, also for a probe not run; is each repair
the class or still the instance; at most eight tests to keep), and as your final
message a digest of at most 400 words, leading with the verdict, with the two clock
times read from `date` and the path of the report. Timebox: about a hundred minutes by
the clock. Order: your nine again; the centreline; what you typed; the Holes; the rest.
