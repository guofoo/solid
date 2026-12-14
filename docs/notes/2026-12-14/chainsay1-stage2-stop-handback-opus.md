# chainsay1, stage 2: the engineer's stop at law 3 (Opus 5.5), 2026-12-14, head `0d367599`

Saved by the architect from the engineer's hand-back message, unchanged.

---

chainsay1, stage 2. I stopped at law 3: on the branch part, tangent_run and finish_runs differ.

**The part:** a box 60×10×40 joined to a cylinder r10, h10 placed at (0, 10, 10). The cylinder's foot circle touches the box's front top edge at (0, 5, 20). That splits the edge into two 30 mm halves, and four edge ends meet at that point, all tangent. The input is exact, volume 27141.593.
- Picking one 30 mm half, the window says: "Picked: 1 edge, 30 mm. Fillet 1 runs on from it round the edges tangent to it: 4 edges, 122.832 mm in all" (30 + 30 + 47.124 + 15.708).
- The exact kernel refuses the finish: "cannot close the corner at (0, 5, 20)". The window then builds a body of triangles with no failure shown: Fillet r2 gives 27095.478, Chamfer 1 gives 27119.699.
- finish_runs is absent. Yet the receipt and the row both say "4 edges, 122.832 mm". The figure cannot be confirmed, which breaks law 4.
- **Ruling needed:** should the receipt and row drop the run when the finish's body is not exact? The line before cannot know this without asking the kernel, which law 6 forbids.
- The probe is in `/private/tmp/claude-501/s/283008210176/scratchpad/chainsay1/tools/zz_branch_window_probe.rs`. It is not committed.

**Commit:** `0d367599` on `chainsay1`.

**The laws as built:**
1. `State::finish_reach` builds the line before, from `finish_picks_for` and `reach_of_picks`. It covers the tool, Edges, and Use Pick (including picks on an off finish that shows its input). The "Selected:" line is unchanged.
2. `PendingModifier.reach` feeds `insert_modifier`'s receipt.
3. `FinishReach::on`, in the model, reads `Mesh::tangent_run`. One sentence comes from `FinishReach::words`.
   - The row's line reads the input mesh through `State::finish_input_mesh`. That mesh comes from the part's history, or from the body kept in `finish_inputs` when the finish was made, valid while the input's recipe is unchanged.
   - Where neither exists (a reopened file), it falls back to the build's own count. For that, `FinishRun` now carries the run's length.
4. Bodies that are not exact give `None`.
5. `refresh_edges_said` is now also called from `refresh_measure`.
6. Every read is a lookup; nothing waits.

**The sentences, word for word:**
- Tool, Edges and Use Pick: "Picked: 1 edge, 8 mm. Fillet 2 runs on from it round the edges tangent to it: 7 edges, 141.115 mm in all"
- Receipt: "Created Fillet 2. Fillet 2 runs on …: 7 edges, 141.115 mm in all"
- Row: "1 edge picked: Extrude 1 edge (Line 1 / Line 2). Fillet 2 runs on …"
- All three were checked on a hidden window with the lug, and the row line appeared after the build with no pick between.

**The table:** 84 cells (6 routes × 7 parts × 2 tools), all pass in 108 s. tangent_run and finish_runs agree on every cell. The first run failed on Use Pick, because picks on an off root finish said nothing. I fixed that.
- On triangles, Edges refuses the click with "…click again when it is drawn", for ever. That was already the behaviour, and the line says no figure there.
- On triangles, a Fillet of every edge says "The triangle model could not verify the 2 mm fillet."

**Changed old tests**, both to the new words, which add the length:
- `bar_fit`'s literal now reads "4 edges, 215.398 mm in all".
- `fillet_runs_on`'s `LOOP` likewise, and its `FinishRun` assert now includes `length`.

**Runs so far:**
- The table: 7 tests, passed.
- `refresh::tests::bar_fit`: 16 passed.
- `fillet_runs_on`: 2 passed.

**Not done yet:**
- the three put-backs;
- the changelog piece;
- the runs of `edge_edit`, `parts` and `refgone`, the engine tests, `every_tracked_part_round_trips` (I added 4 `.solid` fixtures under `app/src/finish/reach_parts/`), the whole crate, `volumes.sh` and the demos.

The tree is clean and nothing of mine is running. The `cargo test` processes now running (pid 2618, and 9267/9270 for the editwait1 review) are not mine.
