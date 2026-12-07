# `step3`: hand-back of round 3 (in hand by 15:26)

From the engineer of `step3` (worktree `.worktrees/v019`, branch `step3`), round 3 under
decision N-141.

**Can this be merged: No.** I have not run the app crate or tools/gate/demos.sh: the time
ran out at 15:25. Everything else in N-141 is done, and the figures follow.

**Commits:**
- af7d8e57: removes the stray Cargo.lock.
- 17d8a7da: the kernel switch. `SurfaceIntersector::fit_to_trace_tolerance` is set at one
  call only, `CalcFilletIntSideFace` (fillet_geom/p5.rs). That function is reached from
  calc_corner_edge_geom; I first had it at p3.rs:806, but the backtrace showed the seam
  comes through p5.rs.
- d53f19a4: fault 7, ignored, fails today.
- 370a831d: the table.
- 5f3ef583: volumes.
- 71bf1e14: changelog.

The merge of main had no conflicts.

**The gate (item 3):**
- On the seam as fitted, 1 of 9 sections solves (j=0, fits false); on the refined seam, 0
  of 9.
- A section it cannot solve is skipped: `if !ops.point_on_plane_solve(..)? { continue; }`.
- Fault 7's seam lies 1.975e-5 mm off its rounds. The test cannot reach the switch, so it
  records the figure.

**Distances (item 4), over the 664 cells:**
- Corner side-face cuts: largest 2.525e-5, the same on main.
- Edges over 1e-5: 18 (main 1206). All 18 are those cuts, in 9 cells: boss 10 on the
  slanted wall R1–R3, boss 10 on the round wall R1–R3, boss 15 on the round wall R1–R3.
- Every other edge: largest 4.511e-6 (main 4.351e-5).

**Nothing moved (item 5):**
- Kernel: 2589 passed, same names; ball_fit passes.
- Facade: 35 passed, 9 ignored; tangent_end passed against its main-recorded list
  (pass/fail only; cell figures not printed).
- Table: 661 built (as main), largest volume move +6.96e-9. Slanted boss 15 R1 and R2 are
  refused again, as on main; in round 2 they had built through the CalcFilletIntSideFace
  refinement.
- Engine and model: 1262 passed, 0 failed. designer_steps passes.

**Volumes (item 6):** 3 lines moved by -4.5e-11, with the same faces, edges and area, and
were re-recorded. The points went to boolean curves at 5e-6, not to fillet curves: 1 per
knob ridge and 2 in the hole's ring.

**Cost (item 7):**
- Table CPU: 892 s (main kernel 778 s).
- volumes.sh: 252.9 s (round 2: 303.2 s).
- The link: main writes no file ("Left out Part 1 ... face #1346"). The branch writes
  184632 bytes: 28 fitted edges, 468 spans, 4.255e-6 off. I have no spans figure on main,
  because main writes nothing.
- The lever: 77008 bytes, 4.510e-6 off.

**Changelog (item 9):**
- The v0.34.2 STEP known problem is narrowed, not removed: the 9 cells exceed 1e-5.
- Whether the read-back leaves out a part with such a corner, or the slanted-cylinder
  fillet (3.72e-5), was not tried; the changelog says so.

**Not run:** the app crate, demos.sh.

## Answered at 15:26

Go on and run the two that are owed (the app's whole crate on `71bf1e14`, then every
demo), one at a time, and hand back with their counts; nothing else changes on the branch.
Two lines asked beside them: what a designer meets at Export STEP for a part with one of
the 18 corner cuts, as far as the code says; the words with which slanted boss 15 at R1
and R2 is refused. Meanwhile I read the kernel's three commits myself (N-085).

## The architect's read of the kernel's commits (N-085; 15:27)

Read whole, by me: `af7d8e57` (the stray `vendor/csg_brep/Cargo.lock` removed, 430
lines, nothing else), `17d8a7da` (the switch; ten files, 77 lines in, 9 out, all under
`vendor/csg_brep`), `d53f19a4` (fault 7, an ignored test in the facade's
`kernel_faults.rs`). `git diff main step3 -- vendor` is thirteen files: the ten of the
switch (with the measuring step of rounds 1 and 2 in `surface_intersector/p2.rs`), the
fault, and the table with its recorded volumes.

- **The switch is as ruled (N-141).** `SurfaceIntersector::fit_to_trace_tolerance` is
  false where the intersector is made (`p1.rs:726`); it is carried by `SrfSrfOptions`,
  `two_pnts_intersection` and `point_based_surface_intersect`, each of which has one
  caller; of the five places that make the options four say false, and one says true:
  `fillet_geom/p5.rs:1137`, inside `calc_fillet_int_side_face_with_context_and_error_info`,
  which is called from `fillet_geom/p3.rs` (524 and 598) only. With the switch the
  measuring step holds its spans to 0.9 of the trace's own tolerance; without it, to 0.9
  of the smaller of that and the kernel's. Nothing else changes.
- **What the switch does not cover, by my reading of `srf_srf_intersection`
  (`fillet_geom/p2.rs`):** that function tries three ways in turn (a plane's own
  intersection when the first surface is a plane; the two-point intersection; the
  general intersector), and the switch reaches only the second. A corner's cut that goes
  the first or the third way is still refined to the kernel's tolerance. No test moves
  (the ball-fit tests pass; the table builds 661 cells as on `main`), so I accept it; it
  is the first probe of the review (a ball that does not fit before a corner whose cut
  goes one of the other two ways: the same refusal as on `main`?).
- **The kernel's tests by name:** `r3-kernel-lib.log` (commit `17d8a7da`): 2589 passed, 0
  failed; its sorted list of names with results is the same file as the list taken before
  the branch (`kernel-lib-before.names`); round 2's list differed from it in one line,
  the ball-fit test that failed then.
- **The volumes table, `main` against the branch:** three lines, each in the last digit
  of the volume (21954.234547 to 21954.234546; 22036.265483 to 22036.265482, twice), the
  same area, faces and edges, in a commit of their own (`5f3ef583`). The run that
  compared (39 compared, 3 differ) is at `370a831d`, before the table was written; **a
  compare on the final head is owed** and asked for.
- The facade's crate at `ee213f8c`: 35 passed, 0 failed, 9 ignored. Engine and model at
  `ee213f8c`: 1262 passed, 0 failed, 4 ignored (totals of the logs' result lines).
- Owed before a review can start: the app's whole crate, every demo, the volumes compared
  on the head. Then a fresh reviewer for the rest (review AH).

## The engineer's second word (in hand by 15:43): the app's crate is red on one test

**Can this be merged: No.** The app crate fails one test, so I stopped and did not run
demos.sh or volumes.sh. Head: `71bf1e14`, nothing changed on the branch.

**App crate:** 944 passed, 1 failed, 2 ignored, exit 101. Log: `step3/r3-app.log` in the
scratchpad.
- The failing test is `export::tests::a_step_export_names_what_it_left_out_and_why_one_part_or_two`
  (app/src/export.rs:430): "2 of 16 cells differ".
- The cells "a designer's part that does not read back" use the changed lever as a part
  that cannot be written. The repair now writes it: "Exported 1 body" and "Exported 2
  bodies", where the test expects "Left out Part 1 ... face #831: a boundary edge lies off
  its surface".
- The cell needs another part that does not read back.

**The 18 edges, by the code:** the read-back (crates/engine/src/exact/import/flux.rs:337)
refuses an edge more than the file's 1e-5 off its face. Not tried, but by the code such a
part is left out: "Left out Part 1: it would not read back from STEP (... a boundary edge
lies off its surface). Nothing of it was written".

**Slanted boss 15, R1 and R2:** "the 1 mm [2 mm] fillet runs into a neighbouring face it
cannot trim against (often too large for the material beside the edge: try a smaller
size) (Fillet Merge Failure: Result Is Not A Closed Manifold Solid)".

## Answered at 15:43

The red test is the repair showing in the app (the case N-130 names: the whole crate of
what a change reaches). On the same branch, one commit of the app's tests: the lever's two
cells stay, asserting what is now true (exported whole), and fail with the measuring step
out; "a part that does not read back" becomes one of the nine cells whose corner cut is
still over 1e-5 mm, as a real document, with the designer's sentence word for word, which
also tries what was only read from the code. Then the app's crate again, every demo, and
the volumes compared on the new head.

## The engineer's last word (in hand by 16:34; head `594bfe5a`)

**Can this be merged: Yes.** Head: `594bfe5a`. The tree is clean and no app I started is
still running. All logs are in `step3/` in the scratchpad.

**Commits:**
- `205d3bd5`: the app's tests, app/src/export.rs and app/src/export/step.rs only.
- `594bfe5a`: the changelog's corner-cut item now quotes the words below.

**Lever cells:** row "the changed lever, which reads back since step3" asserts "Exported 1
body" / "Exported 2 bodies". With vendor/csg_brep/src back to main's, 2 of 18 cells differ
(the lever's, "face #831"), so the test fails as asked.

**The new part:** made in the test through the document's commands, so there is no fixture
file.
- It is the facade's cell "a boss 10 flush against a 10 degree wall R1", with Y up. The
  wall's normal (0, 0.1736, 0.9848) is checked in an exported STEP of the part without
  the fillet.
- Its words, asserted: "No exact bodies to export. Left out Part 1: it would not read back
  from STEP (Solid 1 'way7-1' was left out: face #424: a boundary edge lies off its
  surface). Nothing of it was written". No file is written.
- With a ball beside it, the file holds one solid, the ball.

**Runs:**
- App crate: 952 passed, 0 failed.
- demos.sh: 34 passed, 0 did not. No demo uses the lever or the link.
- volumes.sh: 39 bodies compared, all as recorded.

**Changed expectations:** only these 2 rows.

To a fresh reviewer, AH, from `review-ah-brief.md` (worktree `.worktrees/reviewA` at
`594bfe5a`). The two commits since my read touch `app/src/export.rs`,
`app/src/export/step.rs` and the changelog: nothing under `vendor/`.
