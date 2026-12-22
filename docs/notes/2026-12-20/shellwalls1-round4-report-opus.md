# `shellwalls1`, round 4: the engineer's report (Opus), 2026-12-20

The engineer's hand-back of 2026-12-20 (its last run ended 19:13), verbatim. Saved by the
architect on 2026-12-22 at 02:05; the session stood idle between.

---

## Round 4 of `shellwalls1`: all three items done, committed as fc361e7e

Everything required is green: the engine's whole crate, `shell_flat`, the model's `shell_documents` and `shell_walls`, and the app's `mass_properties::` module. Each repair has a take-out that turns red, with one exception noted under item 1 (the floor). The tree is clean and nothing of mine is running.

Two things you should know first:
- **A new fault turned up and is repaired.** On the cells route an L 12 km out (12345.678, −2345.6, 777.7) lost a strip of its 0.057 mm wall (456 mm²), on main and on round 3 alike.
- **I removed code rather than keep it unheld.** No document makes a row that needs the Pattern or Boolean counting, so I took both out.

Worktree: /Users/edwardtan/git/solid-new/.worktrees/new/shellW, branch shellwalls1.

```
git log --oneline 1806f58e..HEAD
fc361e7e shellwalls1 round 4 (N-650): figures counted where the body stands, by whatever put it there
git status --short
(empty)
```

## Item 1: the f32 box far out (finding 1)

**Law as held:** a centre is written within its step wherever the body is built, and a coordinate is never written finer than the doubles at that place are apart.

**Class: every place that reads a size or bound from the f32 `Mesh::min`/`max`.**

| Place | Writes a figure? | Can go wrong far out? | Done |
|---|---|---|---|
| `digits.rs` `size()` (volume, area and centre error) | yes | yes | repaired: reads the kernel's box, else the facets' f64 box |
| `digits.rs` `summed()` (the exact volume's rounding) | yes | yes | repaired the same way |
| `shown_size` | yes | no, already f64 | none |
| `display.rs:703` pick tolerance | no | – | none |
| `extrusion_end.rs:141/157/241` | no (geometry) | – | none |
| `sketch.rs:645` projection tolerance | no | – | none |
| `exact/acceptance.rs:18`, `exact.rs:275` | no (checks) | far out can only refuse the exact build | none |
| `planes.rs:137`, `replies.rs` | no | – | none |
| `repeat.rs:111`, app `patterns.rs:125` (default pattern spacing proposals) | no, a proposal | **yes** | **not repaired**; listed |

- **The floor:** `shown_centre` is never finer than the corners' rounding at the place, nor than ε·|centre|.
- **Take-out of the size, alone (red):** 190 rows on the mesh route at the refusal's edge. First row: `six open 3 wall 0.05 scale 1 ratio 0.98 place [574438727833.2274, …] after true: centre X written 574438727824.082 vs 574438727824.0847 step 0.001`.
- **Size and floor together (red):** 1032 rows. First row: `Block open 1 wall 5 scale 1 ratio 0.98 place [57443872798047.59;3] after true: centre X written to 0.001 where the doubles are 0.0078125 apart`.
- **The floor alone (green):** with the size read in doubles it changes no row. It is held only together with the size. I kept it because it states the law's second half directly; that is your call.
- Both restored afterwards and the files compared equal.

## Item 2: bodies put somewhere else (finding 2)

**Law as held:** a figure's doubt includes the rounding at the place where the body stands, by whichever construction put it there.

**Class, from `Solid`:** Placed (a Combine places each input), Mirror (kept or not), Pattern's copies, the Boolean's frame, and the exact route's Place and Mirror ops.

**What changed:**
- A body built from triangles counts one rounding of its corners at its final place: (√3/2)ε·reach + 4ε·size, applied to volume, area, size and centre.
- Placed and Mirror count where they found the body and where they put it (`FinishSpread::moved`), plus 6ε·reach for a turn.
- An exact body counts the places its recipe moved it through (`Fitted::standing`). Without this, a Shell taken to 4.6e10 and mirrored back was written 6238.888 vs 6238.8 at step 0.001, with a claimed error of 1e-7.
- The join/cut check now reads every volume about the stock, with noise 1e-12·Σ|terms| (N-602). Before, a Pattern of a Shell at 5.5e12 was refused: "holds 15,360 where … allow 7,678 to 15,359".
- The app adds the rounding of turning and moving a part to its centre. My first version also widened the body's doubt by the turn; that broke `oblique_support_planes` and I reverted it, because the doubt bounds a length, which a turn does not change.
- Pattern and Boolean counting were tried and removed, since no document makes a row that needs them. A Pattern's union always spans its copies, so the size term already carries the place; a Boolean works where its inputs were already placed and counted.

**Rows (new `crates/model/tests/shell_documents/moves.rs`):**
- Real documents, both engines, `build_within` 120 s, 400 rows, against hand figures.
- Plain Box and Shells (open 2, open 3; walls 0.05 and 0.5) at scale 10 and 1000.
- Places: 1e7, the reviewer's −334664010.6, 4.58e8 and 4.58e10, and 5.5e12.
- Constructions: moved and joined to a 1 mm Box beside it (your document; it was 7678.602 vs 7678.6), patterned, mirrored and kept, placed out and mirrored back, mirrored out and back.

**Take-outs (each restored and compared equal afterwards):**

| Taken out | Result |
|---|---|
| Exact route's term | 16 red: `Shell 0.05 open 3 scale 10 placed out and mirrored back at 45848969577.067345 (exact): volume written 6238.888 vs 6238.8 step 0.001` |
| Mirror counting | 19 red ("mirrored out and back") |
| Placed and Mirror | 38 red |
| Final place and all constructions | 66 red: `… moved and joined at -334664010.61363024 (exact): volume written 7678.602 vs 7678.599999999999 step 0.001` (your row) |
| Join noise | 4 red (the 5.5e12 Pattern refusals) |

Each single counting alone stays green, because the final place and the constructions overlap on purpose.

**Cost near the origin (finding 4), reviewer's files on the final code:**

| Document | Main | Round 3 | Now |
|---|---|---|---|
| Sketched 3 km out (`coarse.solid`) | 7677.600 | about 7677.6 (step 0.01) | **7677.600**, step 0.001, stated 4.6e-4 |
| Mirror at 3e6 (body at 6e6) | 7677.600 | about 7677.6 | about 7677.6, step 0.01, stated 1.05e-3 |
| Sketched at 1e7 | 7677.600 | about 7677.6 | about 7677.6, step 0.01, stated 1.28e-3 |

- At 1e7 a single count of one corner's rounding times the area (5.9e-4) already passes 5e-4, the edge of step 0.001. That digit cannot come back.
- At 6e6, three counts of about 3.5e-4 each (Mirror landing, the Shell's own corners, final place) would have to become one. Not cheap, so not done.

## Item 3: places.rs

- Every row asks with `build_within` 120 s (N-638).
- Centre and sides are asserted for every stock, draft and edge included. The draft's hand figures are worked by layers, so nothing cancels.
- The side check allows the size's stated doubt. A bevel's mesh blend grows the stock by 2e-11 of its size (±1000000000.02 at scale 5e7); this is on main too and the engine already counts it.
- PLACES went from 5 to 9: one axis (1e6 lengths along X), a negative place, the reviewer's non-multiple place, and the 12 km place (12345.678, −2345.6, 777.7).
- The reviewer's G3 rows are six tests: mesh and exact, at scales 1, 1e3 and 1e5.
- **The new fault (cells route):** the middle of a corner cell lies on a square side's diagonal, and rounding put it outside both triangles. `occupied()` now allows the rounding at the stock's place. Take-out: 35 rows red on the 12 km place; first `L open 1 wall 0.057 scale 100 place [12345.678, -2345.6, 777.7]: volume written 8207840 vs 8207857.044740772 step 10`.

**Counts, built/refused:**

| Test | Round 3 | Now |
|---|---|---|
| Mesh route | 2632/568 of 3200 | 4335/1425 of 5760 |
| Exact route | 1352/568 of 1920 | 2039/1417 of 3456 |
| Refusal edge, mesh route (each of the three scales) | – | 1028/124 |
| Refusal edge, exact route at 1 and 1e3 | – | 956/124 |
| Refusal edge, exact route at 1e5 | – | 1028/124 |

- Each refusal-edge test refuses 96 rows below the edge and 28 above it, in the cut's words, as the reviewer saw.
- On the exact route at scales 1 and 1e3, the bevelled stock's Shell-then-placed rows are skipped (72 per test). They take seconds each, and the mesh route asks the same rows.

**Near-origin written figures, before (1806f58e) against now:** probe set of 3440 rows at the origin, 3 km, 10 km and 12 km.
- 211 rows changed their written figure.
- 21 were wrong before and are right now: 6 mesh rows from the cells repair, and 15 exact rows of a placed L at scale 1000. Example: 5599959999.958 at step 0.001, 42 steps out, is now 5599960000 at step 100.
- 190 were right before and are right now at another step, mostly coarser at 3 km and 10 km, plain non-Shell bodies included. Example: a plain draft at 1e7 went from 141333333.33 (step 0.01) to 141333333.3 (step 0.1).
- Still wrong: 8 exact rows of an L at the origin, e.g. 559999599.947 vs 559999600. That is finding 5's class (`exactdoubt1`), not mine; there were 23 such rows before. My exact-route term reaches finding 5's rows only where the stock was placed.

## Runs

All with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time.

| Run | Start | Count read | Exit | Passed / failed / ignored | Seconds |
|---|---|---|---|---|---|
| Probes: round 3 before (16:52–17:10), near on round-3 sources (17:09), final (18:19) | – | – | 0 | probe | – |
| `shell_flat places` | 17:16:20 | – | 101 | 0/3/0 (placeholders) | 1071 |
| Model `shell_documents` + `shell_walls` | 17:37:32 | – | 101 | 10/1 (8 Pattern refusals) | 57 |
| Take-out series | 17:41–18:18 | – | as above | – | – |
| Split table | 18:06 | – | 101 | placeholders only | 650 |
| **Engine whole crate** | 18:21:42 | – | **0** | 527/0/0, 52 binaries | 997 |
| Engine lib `mesh_boolean` | 18:38:48 | – | 0 | 3/0/0 | – |
| **`shell_flat` whole** | 18:38:48 | – | **0** | 14/0/0 | 590 |
| Model `shell_documents` + `shell_walls` | 18:49:00 | – | 0 | 11 + 3/0/0, one warning | 61 |
| **Same, rerun** | 18:50:11 | – | **0** | 11 + 3/0/0 | 57 |
| App take-out (the new walls test alone) | 18:51:17 | 1 | 101 | red as intended | 21 |
| App `mass_properties::` | 18:51:45 | 1 | 101 | 39/1 (`oblique_support_planes`) | 620 |
| **App `mass_properties::`** | 19:03:01 | 1 | **0** | 40/0/0 | 608 |

- After the whole engine run, two edits were made: `check_volume` became `#[cfg(test)]`, and an unused import was removed. The `mesh_boolean` lib tests and `shell_flat` were run after them.

## Not run or not decided

- Not run, as the brief said they are not mine: the model's whole crate, the app's whole crate, the demos.
- Not run: exact-route take-outs on the refusal-edge tests, and separate take-outs of the area and size parts of the exact term.
- The floor in `shown_centre` is held only together with the size.
- The pattern-spacing proposals in `repeat.rs` and the app's `patterns.rs` still read the f32 box.
- Findings 3 and 5 and the changelog were left to others.
- No window was opened, nothing was killed, and nothing under `vendor/` or `docs/` changed.
- One monitor script I wrote ended in `kill` on its own `tail`. I stopped that monitor by its task id before the line could run, checked that no stray process was left, and re-armed one without it.
- The scratch probes were removed from the tree before the commit.

Scratch is at /private/tmp/claude-501/s/283008210176/scratchpad/opus/shellwalls1-r4/ (logs, takeout, out, py).
