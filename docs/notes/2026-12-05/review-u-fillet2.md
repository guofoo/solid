# Review U: `fillet2` at 0c2cf9c6, before its merge (Claude reviewer, read-only)

Worktree `.worktrees/reviewA`, detached at `0c2cf9c6` (commits `264e026f`, `4d2155b5`, merges of
`main` 11321d96). Built 05:29 to 05:32 (`cargo build --release --offline -p solid -p
solid-remote-client`, exit 0). Compared with the frozen `main-bin/solid`. Private copies for
probes and for repairs taken out: `reviewU/copy` (the branch, `git archive 0c2cf9c6`) and
`reviewU/maincopy` (`git archive main`), each with its own target folder, `../mp` by a symlink in
`reviewU/`. No product file in the worktree edited, nothing committed.

## Verdict

**Not clean: the merge is held** by one sentence that is not true and by one file that the last
release reads wrongly. Neither loses work. No wrong volume was found.

## Findings, worst first

1. **CONFIRMED (test, both builds): the old sentence still gives a figure measured on the
   triangles, on the same flush small boss the branch says it repaired.** On the designer's
   lever as built, with only the small boss's junction picked:
   - R0.999 at the 1 mm step: "A 0.999 mm fillet does not fit. The distance to the next edge
     across the face is 0.012 mm." Nothing in the body is 0.012 mm across. The fillet is smaller
     than the step, so the step is not the obstacle either. The true reason is the kernel's, and
     the sentence hides it.
   - The small boss at a 3 mm step with its top rim rounded R1.5, then R3 at the foot: "...is
     0.011 mm". The true obstacle is the 1.5 mm of straight wall under the round.
   `main` says the same words and figures in both cases. The branch's own change in `finish.rs`
   moves the sentence only where the two chords share a vertex. One step to the side, the old
   class is still there. The branch says the refusal no longer gives these figures. That
   is true of the designer's two cases only.
   Probe: `probes/review_u.rs` (`p01`, `p05`), log `probes/review_u.log`; on `main`:
   `probes/review_u-main.log`.
2. **CONFIRMED (window): a file saved by the branch, opened by `main`'s build, loses both
   large-boss picks.** The file version stays 41. Opened by `main`, a lever that the branch saved
   at the original sizes (`probes/branch-saved-original-sizes.solid`) shows "Fillet 1: Extrude 1
   edge (Arc 1 / top) is gone" and Edges shows "3 edges, 2 lost". `main` built the same lever
   from its own file. The cause is not traced. Presumably `main` computes no end faces for these
   members, so a name that carries `"ends": [[], [side 4]]` matches nothing. The picks stay as saved, so no work is lost. After an edit and its Undo, `main`
   saved the file as the same bytes, with the names kept. But in the last release the fillet
   fails. The file's version does not say so, and no test opens a branch-saved file with
   the older code. The resized file (`probes/branch-saved-resized.solid`) does the same in `main`.
3. **CONFIRMED (window): with the sketches edited one at a time, the branch calls the picks gone
   where `main` still finds them.** After the web's Radius goes 15 to 18 while the boss is still
   Ø30 (the boss is no longer flush), the branch says "Fillet 1: Extrude 1 edge (Arc 1 / top) is
   gone ... 3 edges, 2 lost". `main` keeps 3 edges, because the stored point is still on the now
   closed junction. After the boss goes to Ø36 the branch finds both again. Nothing is lost and
   the gap closes. But a designer who believed it and pressed Take Away Lost would lose the picks.
   The same happens with Depth changed first (`b-depth`). Low.
4. **The kernel sentence is half true.** "The exact kernel reports that the 3 mm fillet cannot
   close a corner where the selected edges meet." With one edge picked (the smallest case, and
   the resized lever) no selected edges meet. The failing corner is where the junction ends
   tangent to the web's side face, and the sentence does not name it. It is the facade's generic
   text (`vendor/csg_brep_model/src/ops.rs:502`). Its prefix, "The boss stands 4 mm above the
   adjoining face.", is true, and it does not blame the height. Low to medium: no figure the
   designer can act on.
5. **The changelog's known problem is narrower than the fault.** It says the kernel "cannot close
   the end corner of an R3 fillet, even with 4 mm of step". On the resized lever R1, R2, R2.5,
   R3.5 and R4 all fail the same way (`p06`). The limit is the boss radius, not the fillet's
   (finding 7 below).
6. **The outward-facing test of `4d2155b5` is held by no test** (finding under N-103). See
   "Repairs taken out".
7. **The code: `boss_fillet.rs` is a patch for one shape.** It speaks only for a junction that is
   *not* closed (`!chain.info.closed` in `recipe.rs`): a round boss flush with an edge of the web.
   The common boss, standing inside a plate with a full circle of junction, never gets the
   sentence. Small boss Ø18 in the web's R10 end, step 1, R3: "...distance ... is 1.587 mm" on
   both builds. The true obstacles are 1 mm of wall and a 1 mm ledge. At a 3 mm step it says
   1.603, and for R1.5 it says 1.395, where the ledge is 1.000. A conical boss (draft 5°) gets
   1.931. These figures are distances along one ray, not the obstacle. The same is said on `main`
   (pre-existing), and it is the next shape that falls through. The height is the least over
   every picked root. With two bosses picked (2 mm and 2.5 mm) it says "The boss stands 2 mm"
   without saying which boss. That is true of one of them.

## Replay of the designer's steps (hidden window, copy of `lever-built.solid`, 3 picks)

| Step | branch | main |
| --- | --- | --- |
| opened | "The boss stands 1 mm above the adjoining face. A 3 mm fillet needs 3 mm."; 3 edges; 24131.42 | "...distance ... is 0.004 mm."; 3 edges |
| Distance 80 to 100 | boss 1 mm sentence; 3 edges, Picked 3; 29123.601 | "...is 1.000 mm"; 3 edges, Picked 3 |
| web Radius 15 to 18 | "Extrude 1 edge (Arc 1 / top) is gone"; "3 edges, 2 lost" | "...is 1.000 mm"; 3 edges, Picked 2 (127.265 mm) |
| boss Ø30 to Ø36 | boss 1 mm sentence; 3 edges, Picked 3 (86.683 mm); 35603.187 | "The edge is no longer at the stored point."; "3 edges, 2 lost" |
| web Depth 10 to 8 | "The boss stands 2 mm ... A 3 mm fillet needs 3 mm."; 3 edges; 31661.841 | "no longer at the stored point"; 2 lost; 31661.841 |
| Save, quit, reopen | same: boss 2 mm; 3 edges, Picked 3 | same: 2 lost |

Large boss alone, resized (the designer's re-pick), branch: "The boss stands 4 mm above the
adjoining face. The exact kernel reports that the 3 mm fillet cannot close a corner where the
selected edges meet."; 2 edges, Picked 2 (53.666 mm). `main`: "is gone", 2 lost.

## The names

- Unedited, the branch opens and saves `lever-built.solid` and `lever-changed.solid` as the same
  bytes (`cmp`), and builds them as `main` does.
- Branch-saved files opened by `main`: finding 2.
- On the branch, large picks only at the original sizes: Distance 80 to 100 builds (29199);
  Undo gives 24207, Redo 29199; Roll Back before Union 1 marks every later row "rolled back", and
  Roll Forward gives 29199 with 2 edges. The hand figure for 100/15/10 with the fillet is
  29199.4759.
- Depth changed first (21564 shown; hand 21564.2880), then Distance with Radius, then Ø36: the
  same transient "gone" as finding 3, then the kernel refusal with 2 edges kept.
- Not run: Suppress and Unsuppress of the boss (Extrude 2 is "inside a tool", and Union 1 and
  Extrude 2 show no Suppress); Mirror of the part; the bottom junction by Select Other on the
  window (the branch's 48-cell table covers both sides, and it passed in the whole run).

## Repairs taken out (private copy, `lever_fillet` tests; logs `probes/out-*.log`)

- Names (`names::qualify_shared_edges` call removed): 2 of 4 fail. "32 of 48 cells failed" (all
  the large-boss cells), and the saved-lever test fails at the capture count (line 133). Matches
  the engineer.
- Measured height (`selected_height` returns None): 2 of 4 fail (the saved lever at line 113;
  the kernel-case test at line 206).
- Outward-facing test (`4d2155b5`): **0 of 4 fail.** A pocket is the case it guards, but a pocket
  floor's rim is closed and is excluded before the height is measured. I could not build a case
  that reaches it in the time.
- Shared-vertex test in `finish.rs` (`MeshFinishEnd`): 2 of 4 fail (the saved lever at line 140,
  and the kernel-case test at line 206).
- The copy's three files were compared afterwards: they are the branch's again (`cmp`).

## Hand figures (`probes/hand.py`, `hand3.py`; web area by the tangent-hull formula, fill by a
polar integral with a point-in-web test, worked two ways)

- Built lever with the large boss's R3: stock 24,131.419894 + fill 75.116894 = **24,206.536788**
  (a coarse second method gives 75.1110). Agrees with 24,206.536787. The branch builds 24,206.536562
  (the engineer's figure; I did not rebuild it alone).
- Resized lever without the fillet: **31,661.841319**. The window shows 31661.841.
- Builds I checked: small boss at a 3 mm step with R3 is 25,127.789220 (hand 25,127.789161);
  boss R16, R17 and R15 smallest cases are within 0.0011, 0.0005 and 0.0002. **Boss R16.5 is
  32,847.967657 against a hand 32,847.973092 (0.0054 apart).** My two methods for that fill
  differ by 0.0035, so this is not decided. `main` builds the same figure. Not this branch.
- The window shows a filleted body to the unit ("volume 24207 mm3", "29199", "21564") where it
  shows others to 0.001. The designer saw the same on `main`.

## The kernel's case (for the engineer who will repair it)

`reviewU/kernel/boss-r18.solid`: Sketch 1 (web, centres 100, R18 and R10), Extrude 1 Mid Plane 8,
Sketch 2 (Ø36 at the origin), Extrude 2 Mid Plane 16, Union 1, Fillet 1 R3 with one positional
pick on one half of the junction. On the branch's window it reads "The boss stands 4 mm ...
cannot close a corner ...". Union 1 is 35,942.868, and the hand figure is 35,942.8676. Bisection
(distance 100, depth 8, R3): **R17.09 builds, R17.125 fails** (R15, 16, 16.5, 17, 17.03, 17.06
and 17.09 build; R17.125, 17.25, 17.375, 17.5 and 18 fail). Files for each radius are beside it.
With R18 every fillet radius from 1 to 4 fails.

## Runs

- `cargo test --release --offline` (the whole workspace, the app crate included): exit 0: 2,180 passed, 0 failed, 8 ignored over 118 test binaries, 05:33 to 07:16. The app crate (`solid`, `src/main.rs`) ran 873 passed, 2 ignored; `lever_fillet` ran 4 of 4 (`tests-all.log`).
- `tools/gate/volumes.sh`: "39 bodies compared, 0 not compared, all as recorded", exit 0 (`volumes.log`).
- `tools/gate/demos.sh`: "demos: 34 passed, 0 did not", exit 0, 07:21 to 07:37 (`demos.log`).
- `git diff main...0c2cf9c6`: no existing test or demo expectation changed; only new tests were
  added (`crates/model/tests/lever_fillet.rs`, `lever_fillet/flush.rs`). The kernel-case test
  asserts only that words are present ("boss stands 4 mm", "exact kernel", "corner").

## Probes not run, and why

- A boss on a sloping face, a square boss, a boss made by Extrude from a sketch on the face (no
  Union), a domed or drilled-through-top boss, a pocket floor: not built in the time. By reading:
  a sloping base, a non-cylindrical wall or a square root returns None, so no boss sentence.
- Suppress and Unsuppress of the boss, Mirror, Select Other on the window: see "The names".
- The exact kernel's own reason behind the R0.999 and rim-rounded refusals: hidden by the mesh
  sentence, not traced.
- A boss flush on one side only: not built.
