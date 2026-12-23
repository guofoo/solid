# `flarejoin1`: a Fillet or Chamfer picked on both sides of the point where a foot touches the edge still cuts a pocket. The brief, to law R's engineer (Codex), 2026-12-23 (decisions N-760, N-759, N-717, N-340, N-101, N-103, N-029, N-688)

A repair of a wrong part that a person reaches, on `main` today and on the batch with your law R alike. Two hours.

## What came back on your law R

The batch `ready22z` (your `chamferflare2` with `shellflush2`) was run whole on another machine and three of the app's tests were red: they had expected a Fillet and a Chamfer to be built where a cylinder's foot circle touches the box's edge, and your end check refuses them. A fresh engineer showed the refusal is right (`notes-j/flareapp1-report-agy.md`): `main`'s body has a pocket cut into the cylinder above the top face, 16.377 mm³ too much for the Fillet of 2 and 2.908 for the Chamfer of 1. The tests moved to the refusal on the branch `flareapp1`, and a model test of it was added, `crates/model/tests/chamfer_branch.rs`. Its review (`notes-j/review-ec-flareapp1-report.md`, with the probe and tables in `notes-j/review-ec-evidence/`) is clean. Nothing in that was a fault of yours.

## The fault

The same review went one step to the side and found this, the same on `main` and on the batch:

The part is `chamfer_branch.rs`'s: a Box 60 × 10 × 40 at the origin and a Cylinder of radius 10 and height 10 at (0, 10, 10), united. The foot circle touches the box's front top edge at (0, 5, 20) and splits it into two halves. A Fillet or Chamfer picked on **one** half is refused on the batch: the half ends at the touch point, `rails::trace` finds no end there, and `straight_tool` answers "unverified end" (`crates/engine/src/finish.rs:733` on the batch).

Picked on **both** halves (in the window: a click and a shift-click), it is built, and the body is `main`'s wrong one:

| Row of the review's table (`tables-item6.tsv`) | Ceiling facing down, built | By hand, the foot's segment inside the cutter | Removed, built | Removed, the box's share alone |
| --- | --- | --- | --- | --- |
| Cylinder at x = 10, Fillet 2, both halves | 16.2692 mm² at y = 7 | 16.3501 mm² | 84.258 mm³ | 51.504 mm³ |
| Cylinder of radius 5, Chamfer 1, both halves | 4.0562 mm² at y = 6 | 4.0875 mm² | 36.781 mm³ (34.067 by the triangle route alone) | 30.000 mm³ |

The figures are the reviewer's, and I have not run them again.

## The cause, as I read it: yours to show or to correct, first

In `finish.rs` the straight tool's end check is skipped at an end where another picked chain has a point (the closure `joined`, with the comment "Two selected tools meeting at a corner trim each other there"). Two halves of one straight edge meet at the touch point, each calls its end joined, neither is traced there, and the two tools run through the cylinder's foot.

This is my reading of the code; I ran nothing. **Item 0 is to show it or to correct it**, before any change to the product: for the two rows above, which chains are made, what `joined` answers at (0, 5, 20) and whether `rails::trace` is called there.

## Ruled (N-760 b)

1. **A joint inside a picked run is checked as a run's end is, unless it is plain.** A joint is plain when the two faces beside the edge go on unbroken through it and nothing else of the body stands within the tool's reach there. At a joint that is not plain the finish is refused, as it is for one half, with a sentence that is true of the part a person has; or it is built right, if that is the simpler thing and a row shows it right against a hand figure. Which of the two is yours to choose; thin first.
2. **Nothing is refused that is built right today.** Two picked edges meeting at a true corner of the body trim each other as before. Two halves of a straight edge split by something that does not stand in the tool's way (two boxes side by side with their tops and fronts flush; a boss whose side meets the edge from below the cut) are built as before, to the bit. A row that the repair turns from a right body into a refusal is a finding against the repair.
3. **No threshold is moved.**
4. **Not asked:** anything under `app/` (your sandbox cannot run its tests: the review runs them and adds the window's rows), anything under `vendor/`, the far rows, the hint's wording.

## Asked, in this order

0. The cause, as above.
1. **Who reaches a joint inside a run.** The ways a document gets a straight edge in two picked pieces, by kind: a foot touching the edge from the top face (a cylinder; a sphere's or a cone's foot if a document can make one stand there); a foot touching from the front face; a second body's edge ending on it (a box set back, a box flush, a rib); the same edge picked whole where nothing splits it. One line each on what stands in the tool's way.
2. **The table** (N-103: a class is held by a table generated from the lists that define it), a test of the model beside `chamfer_branch.rs`: those parts, by what is picked (one half, the other, both, every edge of the top face), by the tool (Fillet 2, Chamfer 1, and a Size smaller than the gap where there is one), on both routes (`MeshEngine::new()` and `mesh_only()`), with the cylinder at x = 0 and x = 10 and of radius 10 and 5. Each row: refused with which sentence, or built, and then the raw volume and area against a hand figure worked in the test from the document's numbers by code that calls nothing of the engine's finish, each written figure within its step; and for a built row that no face of the result faces down above the top face inside the foot (the pocket's ceiling).
3. **Take-out** (N-103): the repair out, the table red on the both-halves rows with the pocket. One panic line. Restored, green.
4. **Nothing else moves.** Every tracked part's roots (route, volume, area, step, sentence) on your head against the batch: the same, or listed with the figure by hand. The model's `chamfer_branch`, `chamfer_flare`, `chamfer_runs`, `chamferend`; the engine's unit tests (`-p solid-engine --lib`) and its test binaries whose names begin with `finish` or `chamfer`; `tools/gate/volumes.sh` if your sandbox lets it run, and listed as not run if it does not; the source guards for the files you touch under `crates/model/tests` and `crates/engine/tests`.
5. **`chamfer_branch.rs`'s first lines** say both tools "refuse on both routes instead of gouging an undercut into the cylinder": make them true of what is picked.
6. **The changelog's sentence** for this repair, with one part and what a person sees before and after.

## Where it stands

A new branch `flarejoin1` cut at the batch `ready23i` (`a25f4aea`: `main` with `flareapp1`, which holds your law R, `shellflush2` and the moved tests), in your worktree: `git checkout -b flarejoin1 a25f4aea`. That batch is on another machine for its whole run; if it comes back with something, I say so, and this branch is cut again as its own change (N-669).

## The report

`report-j1.md` in your folder, and your last message the same text. First line: what a joint inside a picked run gets now, and whether any row of the table is outside its step or newly refused. Then items 0 to 6 in their order; the take-out with its panic line; every run with its start from `date`, exit, counts and seconds; what you did not run and why; the files changed, with the source guards for those under `crates/model/tests` and `crates/engine/tests`; the head; `git status --short`; and that nothing of yours is still running.

If the time runs short, cut the parts of item 1 that no document makes, then the smaller Size of item 2, and say so.
