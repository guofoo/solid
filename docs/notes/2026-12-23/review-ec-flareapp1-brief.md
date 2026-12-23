# Review EC: `flareapp1` (`50c13523`), three app tests moved to a refusal. To a fresh reviewer of another kind than its engineer, 2026-12-23 (decisions N-753, N-717, N-340, N-101, N-103)

Seventy-five minutes. You wrote none of this. The engineer is an agy agent; you are not.

## What it is

The batch `ready22z` (`125aaa39`: `main`'s code with `shellflush2` and `chamferflare2`, law R) came back from its whole run with three of the app's tests red, all on one part (decision N-340): **Box 1** 60 × 10 × 40 at the origin, **Cylinder 1** of radius 10 and height 10 at (0, 10, 10), **Union 1**. The cylinder's foot circle (centre (0, 5, 10), radius 10, in the plane y = 5) touches the box's front top edge (y = 5, z = 20) at (0, 5, 20). The finish is a Fillet of 2 mm or a Chamfer of 1 mm of the left half of that edge, picked at (−15, 5, 20).

On `main` the exact kernel refuses the finish and the body is built from triangles. On the batch it is refused on both routes and no body is drawn.

The engineer (`notes/flareapp1-report-agy.md`, evidence in `notes/flareapp1-evidence/`) took the brief's arm A: `main`'s body is not a finish of that edge, the batch is right to refuse, and the three tests move to the refusal. One commit over the batch, five files, tests and two parts only, no product code:

- `app/src/finish/reach_table.rs`: the case `branch` asserts the refusal on its twelve cells; a new case `flared arc` (`app/src/finish/reach_parts/flared-arc.solid`) keeps the old subject (the reach said before the build, then "not known on an approximate body"); `all_three_failures_stay_on_the_bar_after_the_stack_chamfer` takes another first finish; a new test opens a document saved with the Fillet in it.
- `app/src/refresh/tests/bar_answers/support.rs`: two rows take a new part, `triangle-fillet.solid`.
- `crates/model/tests/chamfer_branch.rs`: the refusal on both routes, and one built row with the foot 5 mm clear.

My arithmetic for the claim, which you check and do not take: a straight cut of the picked half that rises Size above the top face takes, from the cylinder, the half of the foot circle's segment beyond z = 20 − Size, times Size. The segment beyond a chord at distance d from the centre of a circle of radius 10 is 100·acos(d/10) − d·√(100 − d²). For the Chamfer (d = 9): 5.8726 mm², half 2.9363, times 1 mm. For the Fillet (d = 8): 16.3501 mm², half 8.1751, times 2 mm. The engineer measures ceilings of 2.9082 and 8.1346 mm² on `main`'s body, whose foot is a polygon of 72 sides, and an excess removal of 2.908 and 16.377 mm³.

## Asked

1. **First run**, on the trial: the three tests by name and the two new app tests (the report names all five), and the model's `chamfer_branch`. Green, with counts.

2. **Is `main`'s body wrong?** With a probe of your own in the model's tests on `main`'s code (the second worktree): the Fillet and the Chamfer of the picked half. Is material of the cylinder removed above the top face (faces with normal (0, −1, 0) at y = 5 + Size, their area)? The raw volume against the stock's raw volume less the hand figure of the half cut (25.752 mm³ for the Fillet, 15 for the Chamfer). Say in one line whether a person would call that body a Fillet of that edge.

3. **Read the commit** (`git show 50c13523`). For each moved test: does it keep its subject, and is any assertion weaker than the one it replaces? Is each expected sentence written from the code that makes it, or pasted from a run? Does `flared arc` reach the two lines that say "on an approximate body" (`app/src/finish.rs` and `crates/model/src/document/finish_edges.rs`; the report gives the line numbers)? Show it: with that sentence changed in the code, the case is red.

4. **The take-out again.** `crates/engine/src/finish.rs`, in `straight_tool`: `rails::trace(…).ok_or("unverified end")?` made `unwrap_or(0.)`. `chamfer_branch` and the moved app tests are red, at which lines, with which messages. Restored, green.

5. **The saved document.** Read `saved_approx_document_opens_with_fillet_failed_and_unchanged_on_save`. Does it hold that nothing of a person's work is lost: the Fillet and its values kept, the file's bytes the same after Save? Is the sentence a person reads true of the part?

6. **One step to the side: does the batch refuse a finish that `main` builds right?** Twelve parts near this one, each by a probe on the trial and on `main`'s code, each against a hand figure of your own:
   - the foot crossing the edge at an angle (the cylinder's centre at z = 12 and at z = 14);
   - the foot 0.5 mm clear of the edge (centre at z = 9.5);
   - the foot touching the edge away from its middle (centre at x = 10);
   - a cylinder of radius 5 touching the edge;
   - each with the Fillet of 2 mm and the Chamfer of 1 mm of the picked half, and two of them with the whole edge.

   For each: `main`'s route and figure against the hand figure, the trial's route or sentence. A row that `main` builds within its doubt of the hand figure and the trial refuses is a finding. A row both build wrong is listed apart.

## Not asked

The app's whole `finish::` and `refresh::` modules: the batch's whole run is on another machine now and holds them (`refresh::` takes over an hour here). The guard filters: the engineer's run is in its evidence.

## The verdict

First line "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. Then the items in order, every run with its start from `date`, counts and seconds, and every probe you did not run.
