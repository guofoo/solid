# loftmatch1 round 7: the engineer's report (Opus), 2026-12-20

The hand-back as it came (its only copy), saved by the architect on receipt.

---

loftmatch1 round 7 (N-628), Opus. Worktree: /Users/edwardtan/git/solid-new/.worktrees/new/agyB. Head: 1c630be3. Round 7 work ran from about 10:55 to 13:40 PST on 2026-12-20. Every run on the final head is green.

## My own finding first

My first repair (18956b99) turned main's three named app tests red. They were not run until after that commit, so I am telling you.

- What went wrong: the stack and the measured tag were applied to every Loft, including the about Loft (main's "26-triangle stock"). That Loft is a Loft built as before under law J (g).
- What the tests saw:
  - `wall_sweep`: wall1/11, wall1/16, wall2/11 and wall2/16 built where main refuses ("expected refusal").
  - `review_bq_saved_files`: "BShell accepted open result".
  - `refused_shell_names…`: the measure read "about 5012.095 mm3" where the test asks for 10906.667.
- The fix (1c630be3): the Shell repair is gated on `sections::joined_anew`. That means some pair of sections is joined corner to corner AND the mesh is not the old rule's. On a Loft built as before, the Shell is built as on main, as N-603 asks.
- What the commit message of 18956b99 overstates: it says "1,000 saved documents". The class test has 798. I did not rewrite the commit.

## What the batch alone changes

Measured on b7178ecf (ready5 merged, nothing else changed): 374 rows, by the display worker's final answer, 11:05–11:07.

| Outcome | Count |
| --- | --- |
| Built and inside its step | 121 |
| Refused | 21 |
| Built and outside its step | 232 |
| Built as its stock | 0 |

Where those rows fall:
- `changes.tsv` (360 rows): 120 inside, 230 outside, 10 refused.
- Finding 1, both files: refused, "The shell did not leave the requested walls and cavity. Try another thickness."
- Finding 2, both files: outside its step, 3410.267 (miss −0.482) and 3197.144 (miss −0.886).
- The 10 limit walls: 9 refused with "The shell walls do not close…"; B-width-1e-6@0.3 built inside.
- The straight Lofts were inside; every leaning family was outside.

On the final head (1c630be3) all 374 rows are built and inside their step, with 0 refused, 0 outside and 0 stock. That run was 12:06; the 11:54 run, before the gate, gave the same outcomes on every row. The four findings now write their hand figures to a step of 0.001: 5037.533239, 5634.168414, 3410.749530 and 3198.029934.

## The conflict as resolved (b7178ecf)

In `crates/engine/src/mesh_engine.rs`, the Fillet/Chamfer arm now runs in this order:
1. `crate::finish::carried_picks(graph, source, &mesh, body, edges, stop)`;
2. `finish::blend(…)` on the carried edges;
3. the evaluator;
4. `check_blend_body`;
5. chamferabout1's per-step `check_volume_with_noise`, unchanged;
6. `check_blend_bounds`;
7. `spread.blend` when the blend is uncertain.

Both sides are kept: the carried picks go into chamferabout1's blend, and every one of its checks runs on what is built.

## The repairs, their locations and their take-outs

Each take-out was made alone with `r7/takeout.sh`, then the file was restored with `git checkout`; `git status` was empty after each one. The ones marked "redone" were run again after 1c630be3.

1. **Stack builder for flat-sided Lofts on convex sections.**
   - Location: `crates/engine/src/shell/direct/stack.rs` (new). Called from `exact_shell`'s `stacked(…)` in `crates/engine/src/shell.rs`.
   - Each side is moved in by the wall. Where two inset planes cross, the next band's plane takes over. Slabs are built between those heights and subtracted once.
   - The result is kept only if it is closed and its volume equals stock less cavity to 1e-9.
   - Take-out (redone at 12:08): exit 101. The four family tests panicked at `loft_shells.rs:225:5` (54, 54, 108 and 54 of 180 cells), and the turned squares at `loft_shells.rs:343:5` (15 of 24). Example cell: "the reviewer's with an extra point, 3 sections, lean 0, Top open, at the origin, scale 0.1, wall 0.17: refused: The shell did not leave the requested walls and cavity."
2. **Convex direct builder for flat Lofts** (`if supported || loft == Some(true)` in `shell.rs`).
   - Take-out (redone): exit 101. The four family tests panicked at `:225:5`, 18 of 180 cells each, all Right-open. Example: "narrowing, deepening, 2 sections, lean 0, Right open, at the origin, scale 0.1, wall 0.26: written 9 to a step of 1 … (hand 8.916847)".
3. **Measured tag on the erosion's cavity for Lofts joined anew** (`!measured` in the `wall_layers` branch of `shell.rs`).
   - Take-out (redone): exit 101. The L test panicked at `loft_shells.rs:300:5`, 30 of 54 cells. Example: "Ls [40,30,15,12] to [30,24,10,10], lean 0, at the origin, scale 1, wall 2.2: written 7959.624762 (step 0.001), hand 7959.798147".
4. **Near-flat Lofts in the stack with the measured tag** (`let tag = if flat {PLANAR} else {offset_wall_tag(t)}`).
   - Take-out (redone): exit 101. The turned squares panicked at `:343:5`, 18 of 24 cells. Example: "turned 0.0000001 degrees, wall 0.3: 1150.308006 within 0.00000038, hand 1150.308".
5. **Area-weighted mean planes in `stack.rs`** (`*plane = (n, moment / area)`).
   - Take-out (redone): exit 101. Turned squares at `:343:5`, 4 of 24 cells. Example: 1150.308045 within 0.000038, hand 1150.308.
6. **Law J (g) by the triangles** (`same_triangles` in `crates/engine/src/sections.rs`).
   - Take-out (redone at 12:13): exit 101.
   - Panic at `sections.rs:953:13`: "width 1e-13: the old rule's triangles in order, but not its mesh".
   - Panic at `sections.rs:904:17`: "similar rectangles, 2 sections, lean 0: point 7 is [-11.5, 5.7499999999999964, 25.0], the old rule's [-11.5, 5.75, 25.0]".
7. **The gate `sections::joined_anew`** (1c630be3).
   - Take-out: its body made `true`. Exit 101 on the app's three tests: `about.rs:331:5` ("4 bad cells: wall1/11, wall1/16, wall2/11, wall2/16 expected refusal" and "BShell accepted open result") and `bar_answers.rs:297:9` ("about 30 x 40 x 15 mm, about 5012.095 mm3").
   - Restored, the three ran green.

**Class test:** `crates/model/tests/loft_shells.rs`, 7 tests and 798 saved and reopened documents, judged against the reviewer's hand figure.
- The hand figure is a Rust port of `walls.py` `rect`. It reproduces 8 `trial_hand` figures and the 4 finding files to 1e-9.
- Four families × 180 cells: 2–4 sections, lean 0/10, Top/Bottom/Both open (and Right open for 2 sections), at the origin, away, or turned and away, at scales 0.1, 1 and 10.
- 54 L-to-L cells against an L hand figure; 24 squares turned 1e-7° and 1e-6°.
- A cell fails if it is refused, written outside its step, equal to the stock, or written coarser than max(0.001, 1e-8·figure) where the body should be built from its walls' planes.
- 8b3a1daf only rewords that last message to "not built from its walls' planes".

**The 109 tracked Shells:** every Shell row of `r5/tracked.txt`, by the display worker, on b7178ecf and on the final head. All 109 are identical: exact flag, volume to 1e-9, error, written value and step. Rows after the Shells were not compared separately. The model's whole crate, including `every_tracked_part_round_trips`, is green.

## (g)'s rule and the sweep

The rule: a corner-joined Loft whose triangles are the old rule's index triples, in order, with every point within 1e-9 mm of the old one, is the old rule's mesh, points and tags. Otherwise it is the new joining.

The test is `a_loft_at_the_edge_of_the_old_rules_triangles_is_main_s_mesh_or_other_triangles`: 48 cases. It covers the reviewer's five widths (4e-10, 4.9e-10, 6e-10, 8e-10 and one more) plus decades from 1e-13 to 1e-3 on width, angle, one corner's lean and the whole section moved.

| Probe | Main's mesh | New joining |
| --- | --- | --- |
| Whole section moved | every decade | – |
| Width | up to 1e-9, including all five reviewer widths | from 1e-8 (same 16 triangles, points 2.5e-9 and more apart) |
| Angle | up to 1e-11 | from 1e-10 (26 or more triangles against 16) |
| One corner's lean | up to 1e-11 | from 1e-10 |

The round-6 test still gives (52, 24).

## The changelog sentences as they now read (CHANGELOG.md, the loftmatch1 entry)

**The chord sentence:**
> "…on a square part up to about 1.7 m across. A square turned 44 degrees over 1 mm stood 0.049 mm off before; it now stands 0.005 mm off. A side is cut into at most 64 pieces each way between two of its seams, so a larger part, or a long thin one, stands further off: a square turned 44 degrees stands 0.021 mm off at 1.8 m, 0.034 mm at 3 m and 0.34 mm at 30 m, and a 1300 × 130 rectangle turned 76 degrees over 700 mm stands 0.024 mm off (1200 × 120 turned 75 degrees over 600 mm, 0.022 mm)."

**(g):**
> "Where joining corner to corner gives a Loft the same triangles as the old joining, in the same order and each corner within a nanometre of the old one (similar rectangles, a prism, an L to a smaller L, each side flat), the Loft is built as before, point for point, and everything built on it is as before (decisions N-603, N-621). A 30 mm square lofted to one widened by up to a nanometre is built as before; widened by 1e-8 mm, its corners stand 2.5e-9 mm from the old joining's, and it is built as joined. Turned, or with one corner moved, by 1e-10 or more, its sides twist and are cut finer than before."

**The Shell paragraph:**
> "A Shell of a Loft joined corner to corner whose sides are flat, on outlines with no corner turned inwards, opened at either end or both, is built from its walls' planes: each side moved in by the wall across its slope, the next band's side taking over where the two meet (decision N-628). A Loft built as before keeps the Shell it had. Properties writes the volume you would work out by hand. A Loft from 40 × 20 to 30 × 20 over 25 mm, its top moved 10 mm along the long side, with a 1 mm wall and the top open, reads 3410.750 mm³. An earlier build of this change read 3410.267: its walls were thinner than 1 mm at the top of the side that leans most. A Loft of 40 × 20, 30 × 20, 20 × 20 and 20 × 30 with a 1.7 mm wall and the top open reads 5037.533 mm³. That build filled the opening and gave the whole Loft, 14166.667, as the Shell. Main wrote 3000 and 5000 for these two, to steps of 1000 that held."

**Still open, first bullet (the 1e-4° example):**
> "A 1 mm Shell of a 40 × 20 to 20 × 20 Loft turned 1e-5 degrees reads "about 3143.36 mm3": 3143.357 with a doubt of 0.001, and the part is 3143.356. Its sides twist too little to tell from planes, and are taken for their mean planes, with the doubt measured. Turned 1e-4 degrees or more, the same Shell is hollowed from the Loft's triangles. Its walls are thin where the sides twist at the opening: it reads "about 3000 mm3", 3134.124 with a doubt of 89.124, nine below the part. That Shell is changed by `shellmesh1`."

**Still open, second bullet:**
> "A Shell of a Loft whose outlines have a corner turned inwards (an L) is hollowed from the Loft's triangles too, and its walls are thin where the sides lean unevenly at the opening. Properties writes it to the step its doubt allows. An L of 40 × 30 less a 15 × 12 notch, lofted 25 mm to an L of 30 × 24 less 10 × 10 moved 10 mm, with a 1.3 mm wall and the top open, reads "about 5000 mm3"; the part is 5115.334, and the body built is 5114.266."

**My judgment call on N-628's wording:** for the L Lofts, and for Lofts turned 1e-4° or more, the body is thin but is written honestly to a coarse step. These cells build and fall inside their step; they are not refused. I read that as "a right figure, honestly written", which the rule ranks above a refusal. If you want those refused instead, tell me.

**N-595 search** (the whole repository except `docs/notes`):
- 3410.267 appears only where it is named as the old build's figure: the changelog, a comment in `shell.rs`, the doc comment of `loft_shells.rs`.
- 3197.144, 37.889 and "about 3100" appear nowhere.
- 3134.124 and 3143.357 appear only in the changelog bullets above. 3143.357 also appears in `docs/DECISIONS.md` N-549, which is history.

## The 14 and the 10

Each line is "batch alone → final head"; hand is the reviewer's hand figure.

**The 14 round-6 refusals** (all are in `changes.tsv`):

| Row | Batch alone | Final head (step 0.001) |
| --- | --- | --- |
| E-2-3-10@0.6 | refused ("do not close") | 1976.194 = hand |
| E-2-3-10@0.7 | refused | 2288.712 = hand |
| E-2-3-10@1.1 | refused | 3491.831 = hand |
| E-2-4-0@1.1 | inside, 3418.093 | 3418.093 = hand |
| E-2-4-10@0.3 | outside, 1010.825 (hand 1010.832) | 1010.832 |
| E-2-4-10@0.4 | outside, 1337.279 (hand 1337.292) | 1337.292 |
| E-2-4-10@1.2 | outside, 3765.652 (hand 3765.759) | 3765.759 |
| E-2-4-10@1.5 | outside, 4594.818 (hand 4594.980) | 4594.980 |
| E-2-4-10@1.7 | outside, 5123.734 (hand 5123.938) | 5123.938 |
| E-7-3-0@1.1 | refused | 3100.821 = hand |
| E-7-4-0@0.3 | outside, 848.995 (hand 848.998) | 848.998 |
| E-7-4-0@1.5 | outside, 3743.983 (hand 3744.050) | 3744.050 |
| E-7-4-0@1.8 | outside, 4349.968 (hand 4350.058) | 4350.058 |
| E-7-4-0@3.0 | outside, 6347.772 (hand 6347.950) | 6347.950 |

**The 10 limit walls:**

| Row | Batch alone | Final head (step 0.001) |
| --- | --- | --- |
| B-angle-1e-6@0.3 | refused ("do not close") | 1150.308 = hand |
| B-angle-1e-6@0.5 | refused | 1895.500 = hand |
| B-angle-1e-6@1.0 | refused | 3684.000 = hand |
| B-angle-1e-6@2.0 | refused | 6952.000 = hand |
| B-angle-1e-6@2.2 | refused | 7557.792 = hand |
| B-angle-1e-6@2.6 | refused | 8723.104 = hand |
| B-width-1e-6@0.3 | inside, exact 1150.308 | inside, exact 1150.308 |
| B-shear-1e-6@0.4 | refused | 1525.056 = hand |
| B-shear-1e-6@0.6 | refused | 2261.664 = hand |
| B-shear-1e-6@1.7 | refused | 6013.852 = hand |

## Runs on the final head (1c630be3)

All release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time. Load is `vm.loadavg` 1/5/15; idle is the CPU idle share; the app count is the `ps` count read before the run.

| Run | Started | Load / idle / app count | Exit | Result lines | Passed | Failed | Ignored | Seconds |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Engine's whole crate | 12:15:59 | 7.32/5.53/5.27, 85% | 0 | 54 | 533 | 0 | 0 | 377 |
| Model's whole crate | 12:23:14 | 8.21/6.14/5.51, 77% | 0 | 112 | 989 | 0 | 4 | 4610 |
| App's three tests by exact name | 12:14:23 | 7.06/4.63/4.95, 59%, app count 1 | 0 | – | 3 | 0 | – | 11 |
| Their take-out (the gate) | 12:13:59 | app count 0 | 101 | – | 0 | 3 | – | 11 |
| Seven guards | 12:22:29 | 6.30/5.41/5.23, 85%, app count 1 | 0 | 4 | 49 | 0 | 0 | 33 |
| `tools/gate/volumes.sh` | 12:14:34 | – | 0 | – | – | – | – | 71 |
| `loft_shells` (class test, after the gate) | 12:05 | – | 0 | – | 7 | 0 | – | 56 |
| 374-row replay | 12:06 | – | – | – | 374 inside | – | – | – |
| 109 tracked Shells, before and after | 11:52, 11:53, 12:07 | – | – | – | 109 identical | – | – | – |

Notes on the runs:
- On 1c630be3, before the gate's take-out, the app's three tests also ran green at 12:04 (app count 0). At 12:02, on 8b3a1daf before the gate, they were red, as described at the top.
- An earlier engine whole run at 11:55 on 8b3a1daf also passed: 533 passed, 385 s.
- The volume gate: "39 bodies compared, 0 not compared, all as recorded", 238.8 s of CPU.

## Not run

- The chord figures (1.8 m, 3 m, 30 m, 1300 × 130, 1200 × 120) are the reviewer's `large.tsv` runs. I did not re-measure them.
- Two changelog examples were measured before the gate and not re-measured after it: the 1e-5° and 1e-4° Shell figures, and the L example at 1.3 mm. The gate does not touch them by construction: the turned Loft has 26+ triangles against 16, and the class test's L cells of the same pair failed under the measured-tag take-out after the gate.
- No window and no demos (this round has no window).
- The app crate's whole run was not done; only the three named tests and the seven guards.
- The rows after each tracked Shell were not compared separately; the model's whole crate covers them.
- One background probe (`zz_r7_tracked` on an intermediate build) finished on its own. Its log `r7/tracked_after.log` is superseded by the Shell-rows comparison above.

## git log --oneline --first-parent a3df0020..HEAD

```
1c630be3 The Shell takes the walls' planes, and measures the erosion's cavity, only on a Loft joined anew: on a Loft built as before what is built is what was (law J (g), N-603; main's three app tests on the about Loft)
8b3a1daf loft_shells: a coarse step says the Shell was not built from its walls' planes
18956b99 A Shell on a Loft writes no figure outside its step and is never its stock (N-628): …
0f201e0d Law J (g) decided by the triangles (N-621, N-628): …
b7178ecf Merge ready5 (d3ad3090) into loftmatch1: …
```

The full `git log --oneline a3df0020..HEAD` has 130 lines; the other 125 are ready5's history, brought in by the merge.

Files changed since b7178ecf:
- `CHANGELOG.md`
- `crates/engine/src/sections.rs`
- `crates/engine/src/shell.rs`
- `crates/engine/src/shell/direct/convex.rs` (shellwalls1's file: four items made `pub(super)`)
- `crates/engine/src/shell/direct/mod.rs`
- `crates/engine/src/shell/direct/stack.rs` (new)
- `crates/model/tests/loft_shells.rs` (new)

## git status --short

Empty, read at 13:40:08.

Logs and probes are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/r7/`:
- `step2_table.tsv`, `final2_table.tsv`
- `shellrows_before.log`, `shellrows_after2.log`
- `takeout_*.log`
- `final2_engine.log`, `final_model.log`, `final_app3c.log`, `final_guards.log`, `final_volumes.log`
