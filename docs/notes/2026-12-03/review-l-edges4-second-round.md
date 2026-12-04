Clean: I confirmed no loss of work and no wrong part or number. The regression is repaired, and the new test fails when it is put back.

# Review L: edges4, second round (commit aec52a5c)

- **Clock:** start 23:45:28 PST; the end is in the last line.
- **Worktree:** /Users/edwardtan/git/solid-new/.worktrees/v018, clean at the end. No app was started.
- **Probes:** `probes/r4/` holds `side.rs`, `tests-with-probes.rs` and the logs. The mutations are in `probes/r3/mutate.py`, which now also has `REG`.

## The regression, probe `failed_finish.rs` (R7): repaired, with one condition

- **Run as I left it**, without the part's history installed, Edges says "Chamfer 1: 1 edge. Checking its edges on the exact body" and refuses the click as while checking. That is the author's stated rule: refused until the history answers.
- **With the history installed** (the "two failed finishes in a row" case below and the author's test), the Chamfer on a failed Fillet that passes its body on opens: one edge lit, a click adds an edge, and the volume is 23,960 in the author's test, matching the hand figure.
- **The condition:** in the window, a part whose history has not yet answered refuses the click until it does. I did not time that in the window.

## The regression put back (`REG`: a refusal whenever the input has a failure)

The new test `edges_stands_on_the_body_the_build_gives_the_feature` fails, and it is the only one that fails.

## One step to the side

Each case below was run with the part's history installed as the display worker answers it.

- **A suppressed Fillet as the input:** Edges opens, one edge lit; a click adds an edge; Cancel leaves the same bytes.
- **A Hole as the input** (picked at a point off the part): Edges opens and works as above. I did not print whether that Hole actually failed. The Chamfer's row was neither failed nor waiting.
- **Two failed finishes in a row**, with a Chamfer on the second: Edges opens and works.
- **The Fillet itself failed for one lost edge** (the case Edges exists for):
  - It opens with "2 edges, 1 lost. Edge at Box 1 top / Hole 1 (removed) wall is gone…"
  - Take Away Lost answers "Took away the lost edge … Fillet 1: 1 edge".
  - Cancel leaves the same bytes.
- **An input waiting on a body that is not there** (an Intersect with a box 50 away):
  - The history says the Fillet waits for Intersect 1.
  - Edges says "Intersect 1 did not build, so Fillet 1 has no body to stand on…", lights nothing, and leaves with the same bytes.
- **A Cut whose tool misses, as the input:** Edges said "1 edge, 1 lost" and lit nothing, because the Chamfer's own build fails ("The edge is no longer at the stored point"). That is the build's answer, shown as such. I did not find out why the stored point misses on that Cut's body; it is unrelated to this round.
- **The input waiting on another part:** covered only by the Intersect case above. A Fillet whose input waits on a separate part's failure was not built separately; not run.

## The faults of last time, put back on this commit

| Put back | What fails |
|---|---|
| K1 | `edges_finish_answered_without_names_keeps_the_untouched_name` |
| K2 | `a_repair_answered_without_names_keeps_the_picked_name` |
| K3 | `a_new_fillet_answered_without_names_keeps_the_picked_name` |
| Cclick (the click's current check) | the drawing table and `lost_is_said…` |
| C (both current checks; rewritten for this round's line) | 3 tests: `a_genuine_loss…`, the drawing table, `lost_is_said…` |
| S (`same_edge_name` always false) | app tests pass, as before; the engine test `two_names_are_one_edge…` fails |

## Not run

- The hidden window, so the click refused until the history answers was not timed.
- A Fillet whose input waits on a failure in another part, built separately from the Intersect case.

All six faults of last time are still caught on this commit.

Clock: start 23:45:28 PST, end 23:50:52 PST.
