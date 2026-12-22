# `chamfersize1` round 10: what the node's whole run of the batch found. The engineer's hand-back (Opus), 2026-12-22

Saved by the architect on its arrival (about 09:42), verbatim: the hand-back is the only copy of an Opus engineer's report. Branch `chamfersize1`, head `4f313589`, worktree `.worktrees/new/agyC`. The message it answers is `chamfersize1-round10-message.md` (decision N-680).

---

chamfersize1 round 10: handed back. Head 4f313589 on `chamfersize1` in /Users/edwardtan/git/solid-new/.worktrees/new/agyC. Both red items are repaired, every owed run is green, and nothing of mine is still running.

## 1. The engine's lib tests on `main`: fixed
- **Merge:** `git merge main` (b202c4b2) made merge commit 412513f5 with no conflicts. That merge commit alone does not compile the engine's lib tests; d0d74fea makes them compile.
- **Judgement on shellwalls1's lines:** keeping both ends out of the chain is right, but its lines do not do it.
  - Its comment says the worker ends give up as time does, but `chamfer_chain_entry` and the test's `chain` still exclude only `given_up()` and MeshOnly.
  - So on its branch the chain is entered for WorkerStart and WorkerStopped, and its test expects that.
- **Why neither end should be taken:**
  - Both are raised only by the display worker (display_worker.rs:91, 378–379), never by the exact attempt.
  - Neither says anything about the shape, and Rebuild may still make the body exact.
  - workerfinal1's `exact_build_failure` already puts them with the time ends.
  - Panicked stays in the chain: it comes from the exact attempt on this geometry, and a retry gives the same result.
- **What d0d74fea does:**
  - The test's two ends are shellwalls1's lines, word for word (the ends list and the match arm), so those hunks are identical on both branches.
  - The entry now returns false for `MeshOnly | WorkerStart | WorkerStopped(_)`, besides `given_up()`.
  - The test writes its `chain` out: `!matches!(end, TimedOut | Watchdog | Stuck | MeshOnly | WorkerStart | WorkerStopped(_))`.
  - Those two places are untouched on shellwalls1, so the branches should merge cleanly; I did not try that merge.
- **Take-out W (the worker exclusion removed from the entry), 09:03:46, exit 101:** mesh_engine.rs:1649:9 "4 of 76 rows: WorkerStart passed_over=false build_within: … words Some("The exact body was not taken (the exact worker could not start), so the Chamfer is cut at its size in triangles…"), not "the exact worker could not start"". Restored: green (09:03:21, 1 passed).

## 2. `table_shaft_pattern_at_5`: the body and the words are right, and the record is moved
The document is by-hand-13-a-shaft.solid: a revolved shaft (r = 14 for x 0–35, r = 10 for x 35–60), Chamfer 1 of 1 mm, a 5 mm radial Hole at x = 15, and Linear Pattern 1 with its spacing typed down from 10 to 5. I probed it with a scratch test on the branch and on main b202c4b2; chamferM was moved to b202c4b2 for this and is clean.

- **The Pattern ends the exact attempt, not the Chamfer.**
  - Chamfer 1 is exact on both trees: 29405.307238 → 29374.938509, removing 30.368729.
  - That is a 1 mm bevel on the 90° end edge at x = 60, r = 10 (2π·(10−1/3)·0.5 = 30.3687), the same at Size under either law.
  - At spacing 5 the Pattern fails with General ("the exact kernel could not verify this shape") with or without the Chamfer; with the Chamfer suppressed it fails the same way on both trees.
- **What each tree builds:**

| Tree | Route | Raw volume | Shown |
|---|---|---|---|
| main | plain triangle preview | 28244.600992 | 28276.460347 ± 63.713002 |
| branch | chain, link 2: Chamfer 1 cut on the exact Revolve's triangles, then Hole and Pattern in triangles | 28233.213190 | 28279.142568 ± 50.290750 |

- **Hand figure:** V0 = π(14²·35 + 10²·25) = 29405.307238, less the bevel 30.368729, less two holes of 8∫₀^2.5 √(6.25−t²)·√(196−t²) dt = 547.578490 each. At spacing 5 the holes are tangent and do not overlap, so the truth is 28279.781528. The exact pieces give the same (28279.781529 at spacing 10).
  - Both trees hold the truth: main is 3.32 off inside ±63.71; the branch is 0.64 off inside ±50.29.
  - Bounds are 60 × 28 × 28 on both.
- **The sentence is true of this body.** The kernel could not verify the shape, and Chamfer 1 is cut at its size in triangles on the exact body before it. The Chamfer is at its Size on both trees; on main it was not off Size.
- **One remark for you:** the words name the Chamfer although it was the Pattern the kernel could not verify. They are not false, but a person may read the Chamfer as the cause. It is yours to word differently if you wish; I changed no words.
- **Record moved:** I ran the module with APPROX1_TABLE set (09:08:35, exit 101 on this one test before the move). Of 92 cells only these 4 lines differ; I moved them in place (4f313589), and the record now equals the generated cells.
- **Changelog (4f313589):** "Only an exact build that runs out of time…" now adds "or whose worker could not start or stopped". I also added the shaft as the case where a later feature ends the build, with its figures. Word it as you like.

## The class: records and pinned sentences holding the words of an end the chain now takes
The chain's words appear only where link 2 or link 3 actually built, which needs a Chamfer whose stock the kernel builds exact. I grepped every reason the chain takes (General, CurvedRibContact, TriangleBudget, Triangles, Volume, Finish, Shell, Panicked, the acceptance and validation messages, "The exact kernel reports that", the Shell offset sentence) and every record file in the app, the crates, the demos, tools/gate and the README. docs/ is not counted.

**Moved: 1**
- `app/src/refresh/tests/approx1/cells.txt`, the shaft's 4 lines.

**Checked and left as they are: 16**

| File | Why it does not move |
|---|---|
| `crates/model/tests/volumes.rs:395` | hand-written comparison line for a Box, no Chamfer |
| `crates/engine/tests/rib.rs:169` | rib without a Chamfer |
| `crates/model/tests/exact_profiles.rs:299` | revolve only |
| `crates/model/tests/chamferend/cells.txt` | 24 "revolving a circle uses triangles" lines: the torus stock is not exact, so no link builds and the words stay |
| `crates/model/tests/refgone/cells.txt` | Fillet failures, not approximations |
| `app/src/visit/tests/body_timing.rs` | Fillet words |
| `app/src/mass_properties/about.rs:168` | the varying-angle refusal, which link 2 keeps as its words |
| `crates/model/tests/lever_fillet*` | prefix checks on Fillets |
| `app/src/export.rs:405` | neck Shell, no Chamfer; the module is green |
| `demos/v0.21.sh:309` | neck Shell, no Chamfer |
| shell tests in engine (shellexact1, finish, shell_offset) | the whole crate is green |
| `demos/v0.4.sh`, `demos/v0.26.sh` | approximate words read but not pinned to a reason |
| `crates/model/tests/shown-as-tag/words.tsv`, `tools/gate/volumes.txt` | no Chamfer in those bodies |
| README | holds none of the words |
| CHANGELOG:387 ("could not verify") | Loft not exact, so no link builds; as on main |

- Found that no test holds: only the changelog's "only time" sentence, now fixed.

## Runs
All with CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4, release, offline, one at a time. Before each app run I read the count of app test runs on the machine in a call of its own: 1, then 0.

| Run | Start (date) | Exit | Counts | Seconds |
|---|---|---|---|---|
| Engine whole crate, `--no-fail-fast`, on 4f313589 | 09:14:51 | 0 | 543 passed, 0 failed, 56 binaries | 766 |
| Model `--test chamfer_runs` | 09:27:37 | 0 | 17 passed, 0 failed | 42 |
| App `--bin solid -- refresh::tests::approx1:: mass_properties:: export::` plus the 25 filters of app-source-guards.txt | 09:28:31 | 0 | 232 passed, 0 failed, 1453 filtered out | 796 |
| Engine lib `every_end_of_a_chamfers` | 09:03:21 | 0 | 1 passed | — |
| Take-out W | 09:03:46 | 101 | as in item 1 | — |
| approx1 module with APPROX1_TABLE, before the move | 09:08:35 | 101 | 30 passed, 1 failed | 351 |
| Shaft probe, main b202c4b2 | 09:04:50 | 0 | — | — |
| Shaft probe, branch | 09:05:36 | 0 | — | — |

The probe file was copied in for each probe run and removed after.

## Not run
- The model's whole crate, the kernel's crate, the facade's crate (vendor is unchanged), volumes.sh, the demos and the tracked-parts comparison. None of them was owed this round.

## Git
`git log --oneline --first-parent 566c0563..HEAD`:
```
4f313589 approx1's record: the shaft's Pattern at 5 shows the chain's words (decision N-663), and the changelog says so
d0d74fea WorkerStart and WorkerStopped (main's workerfinal1) do not enter the Chamfer's chain, as time does not
412513f5 Merge main into chamfersize1 (workerfinal1's WorkerStart and WorkerStopped)
```
- `git status --short` in agyC: empty.
- chamferM is detached at b202c4b2 and clean.
- Logs are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/chamfersize1-r9/ (r10-*.log, approx1-table/, takeouts/W.log).
