# `step3`: after review AH, the merge of `main` and a finding of its own (in hand by 18:08; head `8db2deb3`)

From the engineer of `step3` (`a16659858ed7c886b`, `.worktrees/v019`), sent at 17:56 the
review's result, the merge of `main` and review AH's three items
(`review-ah-step3.md`).

**Can this be merged: No.** I stopped partway through the round, as you asked, because of
a finding of my own; it is below.

**Merge:** `8db2deb3`, main merged into step3. Only tools/gate/volumes.txt conflicted. I
kept main's seven lines and my three, as each side recorded them, with nothing
re-recorded. CHANGELOG.md merged on its own and keeps every section. Nothing under
vendor/ changed.

**Volumes on the merged tree:** "39 bodies compared, 0 not compared, all as recorded"
(log r5-volumes.log).

**Finding, item 2(b):** the table's cell and the document are the same geometry; the only
difference is where the part is placed, and the kernel's answer changes with placement.
- I checked this with a test in my private copy, not committed; it is kept as
  r5-routes-test.diff.
- I built boss 15 on the 10 degree slanted wall by both routes: the table's construction,
  and the document's (primitives, Y up).
- Moving or turning the table's own body before the fillet changes the outcome:

| Body | R1 | R2 | R3 |
| --- | --- | --- | --- |
| Table, as built | refused | refused | refused |
| Table, moved by (7, -5, 11) | refused | refused | builds |
| Table, turned 90 degrees about z | builds | refused | refused |
| Table, turned -90 degrees about x | builds | refused | builds |
| Document's route | builds | refused | builds |

- Every refusal is the same "Fillet Merge Failure: Result Is Not A Closed Manifold Solid".
- Boss 10 R1 builds in all 5.
- The figures are identical with main's kernel (5309ecaf), so step3 did not cause this.
- Logs: r5-routes2.log (branch) and r5-routes-main.log (main).

**Not done yet, waiting on your ruling:** the changelog lines (a) and (b), and the known
item for C5R3; the narrower allowance in the table; the six runs on the merged head.

Head: `8db2deb3`, tree clean. Logs in `step3/` in the scratchpad.

## The architect's ruling (18:08; decision N-152)

- The volumes table on the merged tree is as recorded with both sides' lines: accepted
  (N-085: seven lines of `exact2a`'s, three of `step3`'s, none touched by both).
- The finding is the kernel's and older than this branch: **fault 8**, an ignored test
  beside the others (the one body in five placements, one answer asserted at each
  radius), as a commit of its own that I read; the changelog says it as a designer meets
  it; not repaired in this batch. Then the three items and the six runs as asked.

## The last hand-back (in hand by 20:54; head `981de059`)

**Can this be merged: Yes.** Head `981de059`; the tree is clean. Logs in `step3/` in the
scratchpad (r7-*.log; the fault 8 and key-off runs in r6-*.log).

**Merge:** `8db2deb3`. I kept both sides' lines in the volumes table and re-recorded
nothing; volumes.sh said "39 bodies compared, 0 not compared, all as recorded".

**Fault 8, in a commit of its own:** `b4cfaf99`. It touches
vendor/csg_brep_model/tests/kernel_faults.rs only.
- The ignored test fails today, naming the placements. R1 builds when turned about z and
  when turned about x. R3 builds when moved and when turned about x. R2 builds in no
  placement.
- The control (boss 10 R1 in every placement) runs and passes.
- No kernel source changed. I did not look for where the placement enters the kernel.

**The three items:**
- Changelog, `981de059`: the slanted cylinder is left out of STEP (face #285); fault 8 is
  described as you worded it; the corner over a chamfer and a round is listed as its own
  kind (face #256); the table's sentence now says each junction is in one placement.
- C5R3: in the changelog, with the export's words.
- The allowance, `309657f7`: only a torus edge whose middle lies on the wall is allowed
  4e-5. The table now reads 4.511e-6 overall, 2.525e-5 for the corner cuts (18 edges),
  and 18 edges over 1e-5.
  - With the key off in a private copy, 9 cells fail on those 18 edges.
  - I could not put a rail's tolerance wrong to show the test catches it: these cells'
    rails are circles, not fitted curves. A rail that went wrong would show up as a
    fitted edge held to 5e-6.

**Runs on `981de059`:**

| Run | Result |
| --- | --- |
| Facade crate | 36 passed, 0 failed, 10 ignored (9 plus fault 8) |
| Model crate | 821 passed, 0 failed, 4 ignored |
| Engine crate | 451 passed, 0 failed |
| App crate | 952 passed, 0 failed, 4 ignored |
| volumes.sh | all as recorded |
| demos.sh | 34 passed, 0 did not |

## The architect's read before the merge (20:55; N-085, not delegated)

- **The kernel's source** (`vendor/csg_brep`: the measuring step after the trace's fit,
  the switch that reaches the corner's side-face cut): read by me at `594bfe5a`
  (`step3-handback-3.md`), reviewed Clean by review AH at that head with each repair put
  out. Nothing under `vendor/csg_brep` changed since: `git diff 594bfe5a 981de059 --
  vendor` is two test files of the facade.
- **`b4cfaf99`**, fault 8: 80 lines in `kernel_faults.rs`. One body (the table's cell: a
  plate, a boss of radius 15 on its edge, cut by the wall leaning 10 degrees) placed four
  ways by `ops::place`, the foot's edge found by its middle moved the same way, the
  fillet's answer taken at R1, R2, R3; the ignored test asserts that no radius is both
  built and refused; the control (boss 10, R1) is not ignored and passes. No source of
  the kernel in it.
- **`309657f7`**, the allowance: `corner_cut` allows 4e-5 only to an edge of the
  fillet's torus whose middle lies within 1e-3 mm of the wall (the leaning plane, or the
  cylinder of radius 50); every other fitted edge of those cells is held to 5e-6. The
  count of such cuts is printed (18).
- **The kernel's tests**: its library 2589, the same names as `main`'s, by the engineer
  and again by review AH at `594bfe5a`; the facade's crate 36 passed, 10 ignored at
  `981de059`.
- **The table of volumes, `main` against the branch**: three lines differ, each in the
  sixth decimal of a volume of about 22000 mm3 (knob-hole-timeout 21954.234547 to
  ...546; the two knob2 22036.265483 to ...482), the areas, faces and edges the same;
  `exact2a`'s seven lines stand as `main` has them; 39 bodies as recorded on the merged
  head by the engineer's run.
- **The merge into `main`**: `main` gained `sketch9` and `sketch9d` after the branch's
  merge of `main`; the two share one file with `step3`, `CHANGELOG.md`, where both added
  a section at the top of v0.34.2. Resolved by me: both kept, `sketch9`'s then `step3`'s.
  No other file is touched by both, so the merged tree is the tested head plus the
  sketch work's files. On it, before the merge is committed: the model's
  `designer_steps` (the link and the lever to STEP and back) and the two file tests
  (below).

## Merged (20:56)

On the merged tree (`main` with `sketch9` and `sketch9d`, and `step3` `981de059`), before
the merge was committed: the model's `designer_steps` 1 passed (the link and the lever
written to STEP and read back), `opens_as_main` 3, `sketch_file_roundtrip` 7, 0 failed
(log `premerge-step3.out` in the scratchpad). The merged tree differs from the tested
head only by the sketch work's files and the changelog. Merged with `git merge --no-ff`.
The whole suite and every demo on the merged tree are the release check's.
