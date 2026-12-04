# edges3: Edges says "lost" only on the exact body; a commit keeps the names it was not told about (review I3 findings 6 and 14; by-hand 8 finding 5)

Engineer: Claude (Opus, high effort), the one who wrote `edges2`. Worktree
`.worktrees/reviewA`, branch `edges3`, handed back at `48692de2` on 2026-12-03 at about
22:00. Brief: the message summarised in `rulings/by-hand-8-assignments.md`. **Not merged:
under decision N-101 it is reviewed on its branch first** (review L,
`rulings/review-l-brief.md`, started at 22:05 in `.worktrees/v018`).

## The hand-back, as given

Can this be merged: Yes. `edges3` at `48692de2`, with `main` merged in. Every target
builds, and the whole check passed: 34 demos, 2,108 tests, volumes all as recorded.

**What happened on the hidden window, and why:**
- **Review 6:** previews carry approximate names of their own. Edges looked stored names
  up on any mesh that had names, so on the widened box's preview the good front/right edge
  was "lost" (Take Away Lost lit), and the status kept saying so after the exact body
  arrived.
- **Clamp:** same cause. Its preview called both chamfered rims lost (2 lost at bore 20
  and at 24); on the exact body Edges showed 2 edges, none lost. The hover was silent
  because `pick_tool_active` did not include Edges.
- **Review 14:** Finish took the worker's names as final. A mesh-only answer carries none,
  so the untouched back/bottom edge lost its name.

**The one function:** `Mesh::named_edge` in `crates/engine/src/edge_set.rs` gives the
answer only on an exact body; on anything else the edge is "unchecked". The build used to
resolve names with `pick_index` in `bindings.rs`, and Edges with `named_edge_index` on any
named mesh. Both now call `named_edge`. Finish keeps a name its answer lacks (`kept_names`
in `app/src/finish.rs`, used in all three places an answer's names replace stored ones).

**Tests:** a table of 4 drawing kinds x 2 commit engines = 8 rows, walking entry, clicks,
the body replaced, Finish and the answer; plus a genuine-loss table over the same 4 kinds,
the clamp, and the hover. Nothing found beyond the three. I could not show them failing on
the old code, because they use the new types; the window runs above show the faults
instead.

**On the window now:** the box says "Checking its edges on the exact body", with no lost
and no Take Away Lost. After exact it shows 2 edges, and the saved file keeps the
back/bottom name. The clamp shows 2 edges, none lost, and names the edge under the pointer.

**Left:**
- A part that never gets an exact body says "checking" for good; this is listed under
  known problems.
- Two engine `shell_offset` tests timed out once under load and passed alone and in the
  full run.
- I did not change how Edges is left.

## The architect's note

- No change under `vendor/`.
- Two tests timing out under load, with the limit at 900 seconds, is the machine at a
  load of 34 with five engineers each running the whole suite and every demo for their
  hand-back. From the next brief an engineer runs the tests and demos of what it touched;
  the whole suite and every demo are run once, on the merged tree, by the architect.

## Second round, after review L (handed back at `66851bbe`, about 22:36)

Can this be merged: Yes. `edges3` at `66851bbe`, `main` merged in, every target builds. App
and engine tests: 1,283 passed, 0 failed. `demos/v0.34.sh` passes.

**What I chose:** refuse, not hold. On a body that is not exact, nothing is lit as a
member, and a click answers "Fillet 1 changes its edges on the exact body, which is still
being built: click again when it is drawn". The v0.34 demo needed no change: it waits for
its words, which come once the body is exact.

**Your two findings:**
- Finding 1: a stored point no longer picks out an edge. `stored_edges` answers only on the
  exact body; elsewhere every edge is "unchecked".
- Finding 2: the one place that adds an edge refuses a name the set already holds
  (`same_edge_name`, in the engine).

**Observation 3:**
- A pattern's direction and axis now go through the same function, `build_edge_index`.
- Its "cannot check" branch is reached by an engine test.

**Table:** 4 drawing kinds x 4 clicks = 16 rows: (a) lit member, (b) real member, (c) the
edge at a stale stored point, (d) an edge outside the set. Clicks are tried on entering
and again after the exact body arrives. Each row asserts the saved names and the volume
against hand figures. Your `l1` and `l2` probes are rows (b) and (c).

**Not reached:** a part whose body is approximate to the end. There Edges never changes the
set; this is in the known problems.

Held for the same reviewer again (review L, after `delete4`).

**Reviewed again before its merge** (review L, 22:39 to 22:47,
`../review-l-edges3-second-round.md`): clean. Both of the review's faults repaired; the
table is real (bodies built by the engine, stored names and built volumes checked) and
catches three of four faults put back. It does not hold the kept names (the third
pass's finding 14: with that repair removed all 20 Edges tests pass), and a click on a
body that is exact but no longer current still adds an edge (what is saved is right).
Both go to the engineer as a follow-up branch; the second is in the changelog's known
problems.

**Merged by the architect at 22:57** (one conflict, the changelog's known problems). On
the merged tree: every target compiled; the engine's and the app's tests: 1,284 passed, 0
failed; `tools/gate/demos.sh demos/v0.34.sh demos/v0.20.sh`: both passed.

## Follow-up branch `edges4` (handed back at `1eafd5f5`, 23:20; in review L before it merges)

Can this be merged: Yes. `edges4` at `1eafd5f5`, up to date with `main` (`0f1e370a`), every
target built. App and engine tests: 1,289 passed, 0 failed. `demos/v0.34.sh` passes.

**Rows added, and what fails with each repair removed:**
- **Kept names:** three rows, one per place (a new Fillet, a repair by Use Pick, Edges'
  Finish). Each commits an answer with no names, then reads the file back, resizes the box
  and checks the built volume against the hand figure. With `kept_names` removed, all three
  failed. Your table missed it because the mesh-only worker's answer for Edges still
  carries names; the new row clears them.
- **A body no longer current:** the drawing table now has this kind, so 5 kinds x 4 clicks,
  plus the commit table. With the current check removed, its rows failed; one click was
  then caught only by `same_edge_name`.
- **`same_edge_name`:** reached by a test of the function in the engine. With it removed,
  that test failed.
- **A part that did not build:** one test; Edges says so and no click changes the set.

**Left:** a part that is approximate to the end; this is in the known problems.

**`edges4` reviewed twice before its merge** (review L: `../review-l-edges4-before-merge.md`,
clean on every fault put back, one regression; `../review-l-edges4-second-round.md`,
clean). **Merged by the architect on 2026-12-04 at 00:04** (`b966b69e`; one conflict, the
changelog's known problems).
