Clean: I confirmed no loss of work and no wrong part or number. Every fault put back is caught. One new wrong behaviour, introduced on this branch: Edges refuses a Chamfer that builds when its input is a failed finish that passes its body on.

# Review L: edges4 (commit 1eafd5f5)

- **Clock:** start 23:20:33 PST, end 23:25:36 PST (read with `date`).
- **Worktree:** /Users/edwardtan/git/solid-new/.worktrees/v018, clean at the end. No app was started.
- **Probes:** `probes/r3/` holds `mutate.py`, `current.rs`, `failed_finish.rs`, the logs, and `installed-probes.diff`.

## Faults put back, one at a time

Each was reverted after its run, against the `edge_edit` and `finish::tests` tests (100 tests).

| Put back | What fails |
|---|---|
| K1: `kept_names` removed at Edges' Finish (`finish.rs:528`) | `edges_finish_answered_without_names_keeps_the_untouched_name` |
| K2: removed at the repair by Use Pick (`:553`) | `a_repair_answered_without_names_keeps_the_picked_name` |
| K3: removed at a new feature (`:577`) | `a_new_fillet_answered_without_names_keeps_the_picked_name` |
| C: the current check removed (both the lighting and the click) | 3 tests, including the drawing table and `lost_is_said…` |
| C, click only | 2 tests (the drawing table, `lost_is_said…`) |
| S: `same_edge_name` made always false | all 100 app tests pass; the engine test `two_names_are_one_edge_by_their_faces_and_ends` fails. No route in the window reaches the guard. |

The author's account is confirmed: each fault is caught by its own row.

**Is "three places" all of them? Yes, for a finishing feature.**

- Fillet, Chamfer, Shell and Hole all commit through `finish_modifier`, at those three lines.
- "Every edge" made a list, and Take Away Lost, are committed by Edges' Finish (place 1).
- Two other places store names that come from a computation, not from a feature's answer:
  - a Hole from two edges (`edge_hole.rs:183`), whose names are computed on the drawn mesh with nothing sent beforehand;
  - a Plane (`planes.rs:438`), whose names are the worker's captured faces.

  Neither has a sent name it could drop. This is from reading; not run.

## "Exact and current", one step to the side

"Current" is decided per body, by its recipe. `BuildList::prepare` invalidates only a body whose tagged recipe changed. Probe R5 (Edges open on an exact box, then):

| Case | Input current? | A click outside the set |
|---|---|---|
| An edit in another part | yes | added (rightly accepted) |
| A Chamfer added after the Fillet in the same part | yes | added (rightly accepted) |
| Roll Back while Edges is open | — | Edges ends; nothing is clicked |
| An upstream resize | no | refused ("…still being built…") |

Nothing is wrongly refused because of an unrelated edit.

## The part did not build

Probe R6 (the box's build errors):

- The words are true: "Box 1 did not build, so the edges of Fillet 1 cannot be changed until it does. Escape keeps Fillet 1 as it was".
- Every exit leaves with the same bytes: Finish ("nothing changed"), Cancel, Escape, Plane. Undo leaves and is an ordinary Undo.
- Take Away Lost answers "No edge of Fillet 1 is lost" and stays in Edges.

**NEW. CONFIRMED. Wrong behaviour, introduced here** (`app/src/edge_edit.rs:120`, `:169`, `:208`; the `failure_text(edges.input)` checks). Probe R7:

- A box with a Fillet that fails ("The edge is no longer at the stored point") but passes its body on, and a Chamfer on that body. The Chamfer builds: no failure, and it has a body.
- Edges on the Chamfer says "Fillet 1 did not build, so the edges of Chamfer 1 cannot be changed until it does", lights nothing, and refuses every click.
- On edges3 this Chamfer's edges could be changed, because its input body was current and exact.
- The check should ask whether the input has a body to answer from, not whether the input row failed.
- No loss of work and no wrong part: the person can leave, and nothing is saved.

## Once more on this commit

- **l1:** repaired. Refused on the preview; on the exact body "keeps its 2 edges: nothing changed", at 35,982.831853. The same with the mesh-only commit.
- **l2:** repaired. Refused on the preview; the set is unchanged at 17,920.875.
- **The clamp:** r = 10 gives 42,349.601075 and r = 12 gives 38,310.303662. Taking a rim out and putting it back returns the same volume, and both rims are kept.
