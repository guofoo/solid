# A pattern of cuts does not run out of time (N-081): first hand-back of branch `exacttime`, and the architect's review of its facade changes (2026-12-02, about 16:04)

By a Claude engineer (Opus). The first part is the architect's record of the engineer's
report, which was delivered as a message; then the architect's review (decision N-085); the
engineer's own note on the facade changes is copied at the end.

**Can this be merged: Yes**, by the engineer; sent back at about 16:04 for a merge round with
`main`, onto which three branches had landed.

## CPU time, before and after (performance cores, load about 4, a fresh engine)

| Case | Before | After |
| --- | --- | --- |
| The knob, 12 flutes | 20.2 s, ran out of time | 9.5 s, exact, 22,036.2655 |
| The cover, 6 x 4 | 8.7 s | 6.5 s, exact, 90,936.6812 |
| 24 holes through a plate | 4.3 s | 2.2 s |
| 100 holes | approximate (refused above 32) | 12.3 s, exact |
| 5 x 5 square pockets | 0.63 s | 0.34 s |
| 16 and 24 flutes | not measured | 13 s and 17 s, exact (busy machine) |

## Where the time went

- The check that each copy changes the part ran one boolean per copy and integrated the
  whole knob each time: 12.3 s.
- The 24 holes were joined by a chain of unions, so each check integrated an ever larger
  body: 1,084 faces.
- What is left is mostly the kernel integrating the fillet's curved faces, about 0.3 s per
  pass over the knob.

## What "timed out" meant, and what happens now

- Before: the build was tried with 5, then 10, then 15 s of CPU, with a limit by the clock
  of three times each. Every retry started cold on a new worker, so the session that made
  the edit and a file opened again could end differently.
- Now: one build with up to 120 s of CPU. After the first 5 s the row says "checking exact
  geometry: the exact body is still being built", and the exact body takes the preview's
  place when it is done. At 120 s it says that it did not finish and asks to suppress or
  simplify the last feature.

## The changes

- Each copy is checked on its own small piece: by set algebra the same test, with the old
  way as the fall-back when a piece fails.
- Side-by-side sketch outlines are joined as a balanced tree; up to 256 now build exact.
- The facade no longer rebuilds steps it has let go when only the final body is read.
- Every existing test passes, and every body recorded exact in the table of volumes keeps
  its line to the last digit.

Still slow: the knob (9.5 s) and 100 holes (12 s) are over 5 s, from the integrals over
curved faces and the naming of unions. **A fault found, older than the branch:** two holes of
one sketch that touch each other make the part approximate with a wrong "about" volume
(8,972 mm3 for 13,457.5).

Checks: all thirty demo scripts; the whole suite, 1,563 passed, 0 failed; on the hidden
window the knob and the cover both read exact (the cover showed the still-building row
first) and both export to STEP. Not done: closed-form integrals; sharing the boolean check's
integral with the display.

## The architect's review of the facade changes (N-085)

`vendor/csg_brep` is not touched on the branch. Three commits touch
`vendor/csg_brep_model`, each alone (213 lines added, 5 changed).

- **`1766824`, cost stages** (`cost.rs` new; hooks in `engine.rs`, `ops.rs`, `query.rs`).
  Read in full. A guard that adds thread CPU time and counts to a table while a host has
  turned it on; off, one atomic load. The hooks wrap code that already ran
  (`checked_boolean`'s kernel call and its check, the input check, the volume, bounds and
  area queries, each read, the faces' names) and change no statement of it. Accepted.
- **`c153b1a`, `WorkTime::spent`**. Read in full. `expired()` now calls a function that
  holds the sum it computed before. The same meaning. Accepted.
- **`9b747da`, a read of a kept body does not rebuild the steps the worker let go.** Read
  in full, with the whole of `Worker::run`. When the request is not Entities or At and the
  recipe's last body is kept, the loop over the steps is skipped. Every arm that then
  answers (Read, FinishEdges, Display, Mesh, Bounds, Centroid, Volume, Measure) uses only
  the last step's kept body and the steps' own data; Entities and At, which read every
  step's names, are excluded. A kept body was built and checked by the build that kept it,
  so no acceptance check is passed over. Accepted, with one remark sent back: on that path
  the answer's body is no longer stamped as used, so `evict` can let it go sooner than it
  should (a cost in time, not in truth).
- **The table of volumes.** The branch against its base: nine lines, each explained (the
  header; three by-hand parts copied as fixtures; the four bodies that ran out of time, now
  exact at 90,936.681205, 50,774.977578 and 22,036.265483, which are the tester's hand
  figures to the digits the tester gave). No line of a body that was exact differs. The
  architect ran `tools/gate/volumes.sh` on the branch itself: "32 bodies, all as
  recorded". The branch's change to the table's own test (one build of 120 s in place of
  three attempts; a body is left out of the comparison only when it runs out of the 120 s)
  was read and makes the comparison stricter. Accepted.
- **Verdict:** accepted; to be merged after the merge round.

## The engineer's note on the facade changes

# Kernel and facade changes on `exacttime` (N-085)

`vendor/csg_brep` (the kernel) is not touched. Three commits touch `vendor/csg_brep_model`
(the facade), each on its own; no commit mixes facade and other files. No closed form was
added: every integral is the kernel's sampled one, unchanged.

Facade tests, `CARGO_BUILD_JOBS=6 cargo test --release --offline -p makepad-csg-brep-model -- --test-threads=1`:
- before (main at 397d81e): 6 unit + 12 corpus = 18 passed, 0 failed.
- after (9b747da): 8 unit + 12 corpus + 1 kept_answer = 21 passed, 0 failed.
The kernel crate's own tests were not run: no kernel module was touched.

## 1766824 Facade: count where an exact build spends its CPU (cost stages)
- Files: `src/cost.rs` (new), `src/lib.rs`, `src/engine.rs`, `src/ops.rs`, `src/query.rs`.
- Before: nothing counted. Now: while a host turns it on (`cost::enable`, done by the
  engine under `SOLID_ENGINE_TRACE` or by `solid_engine::exact_cost` in tests), each stage
  adds its calls, thread CPU and items (faces integrated) to a process-wide table. Stages
  wrap code that already ran: each step's build by kind, the boolean's kernel call, its
  check, the input check, the bounds / volume / volume-and-centre / volume-and-area
  queries, each read the worker answers, the faces' names. Off, a stage is one relaxed load.
- Acceptance checks: none changed; the stages only time them.
- Test: `cost::tests::a_stage_counts_its_calls_items_and_cpu_only_while_enabled`.

## c153b1a Facade: WorkTime::spent, the CPU a recipe has used so far
- Files: `src/work_time.rs`.
- Before: `expired()` computed coordinator CPU + kernel-worker CPU and compared it with the
  allowance. Now the same sum is `spent()`, and `expired()` calls it. Same meaning.
- Used by the engine to tell a person, after the first 5 s of CPU, that the exact body is
  still being built, while the build goes on (up to 120 s of CPU).
- Acceptance checks: none.
- Test: `work_time::tests::spent_counts_the_coordinator_and_the_kernel_worker`.

## 9b747da Facade: a read of a kept body does not rebuild the steps the worker let go
- Files: `src/engine.rs` (Worker::run), `tests/kept_answer.rs` (new).
- Before: every request walked the recipe's steps and built each one whose body was not
  kept. The worker keeps 64 bodies; a recipe of 200 steps (a plate of a hundred holes) had
  its early bodies let go after the build, and the display-properties read and the mesh
  read each rebuilt about 65 unions, with their boolean checks: about 10 of 20 s of CPU.
- Now: when the recipe's last body is kept and the request is not Entities or At (which
  read every step's face names), the loop over the steps is skipped. The answer is read
  from the same kept body as before.
- Why not outside the facade: the rebuild happens inside the worker's request loop; the
  engine cannot see or avoid it except by making recipes shorter.
- Acceptance checks: none removed. A step that is built is built and checked exactly as
  before; a skipped step was already built and checked in the build that kept the answer.
- Test: `tests/kept_answer.rs` builds 70 cubes joined (139 steps), then reads bounds and a
  mesh and asserts no `step.*` cost stage ran. Without the change it fails (94 booleans
  rebuilt).

## The merge round (about 16:34), from the engineer's last message, and the fourth facade commit

`exacttime` at `9febf57`, with `main` merged in. **Can this be merged: Yes.**

- The hole groups of v0.31 and the balanced union now build one way: each group of 32 holes
  is joined by `recipe::unite` (through `cut_tools`), as the separate outlines of a sketch
  are, and every build has one allowance of 120 s of CPU.
- A hundred blind holes: exact in 20 s of CPU, 28 to 29 s under load; now part of the
  `many_holes` test.
- `many_holes` under load (load 9 to 25, a full run of the model's tests beside it), three
  of three passed: a hundred through 14.2, 21.3, 15.6 s; a hundred blind 20.1, 29.0, 28.4 s;
  forty blind 5.8, 8.8, 8.3 s.
- By the engineer's estimate 120 s on an efficiency core fits about 280 blind or 380
  through holes. A sketch still takes at most 256 separate outlines.
- The table of volumes against `main`: the branch's nine lines and nothing else; on the
  merged build, "32 bodies, all as recorded".
- All 31 demo scripts; the whole suite, 1,584 passed, 0 failed, 6 ignored (one is a timing
  printout); the facade's tests, 23 passed.

**The architect's review of `65b2865`** (the stamp asked for in the first review): eight
lines in `Worker::run`; on the path that skips the steps, the clock is advanced and the
answer's body is stamped as used, as the loop did. Its test (`tests/kept_used.rs`) fails
without it. Read in full. Accepted. Merged into `main` as `fb5618c`, after `upto`
(`f094521`); the merged tree builds, and the release check runs on it.
