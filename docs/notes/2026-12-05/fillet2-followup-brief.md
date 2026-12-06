# fillet2, a follow-up of two small things from the replay (after its merge)

To the engineer who took `fillet2` over. Review U's replay of your head `19eaec7f` is
Clean (`review-u-replay.md` beside this brief; read its findings 1 and 4), and the
branch is merging as it stands. Two small things come as further commits on the same
branch, in the same worktree (`.worktrees/audit`), and merge with the next batch.
First `git merge main` (it holds your merge and `cpaxis`).

1. **A refusal never ends with the kernel's raw status** (finding 1, new with this
   branch). `finish_refusal::refusal` passes the facade's message whole, so the window
   says "... (a smaller size, or more material beside the edge) (Fillet Corner Error:
   Corner Edge Computation Failure)." and, on a boss on a sloping or a round face,
   "(Fillet Corner Error: Unable to Compute Geometry)". The first round's
   `boss_fillet.rs` cut that parenthesis off on purpose and the new function lost it.
   The rule: what the window shows of a facade's message is its sentence; the
   engineering status in the trailing parenthesis goes to the log, not to the person.
   One function does that for every finish refusal (and say in the hand-back where
   else in the engine a facade message reaches a status whole: list, do not repair).
   Do not cut by guessing at " (": the facade's own sentence has a parenthesis of its
   own ("(a smaller size, or more material beside the edge)") that must stay; if the
   facade gives the sentence and the status apart (`BlendFailure`), take them apart
   there; if it does not, say what the facade would need, and cut only a trailing
   parenthesis that names a kernel error.
   Held by a table over the facade's failure kinds that the engine can receive for a
   Fillet and a Chamfer, on real documents (the reviewer's hair file and its two
   bosses are cells): no sentence shown contains "Error:", "status" followed by a
   number, or a kernel's type name; with the repair out the table fails.
2. **The changelog says what the row says** (finding 4): a boss on a sloping face gets
   the kernel's measured width ("... a face beside the selected edges is 1.041232 mm
   wide ...", which is true); the sentence that says it "gives no measured width" is
   corrected.

Runs: the engine's tests and the model's `lever_fillet` tests; the app's whole test
crate; `tools/gate/demos.sh` on every demo, once. All the rules of your brief stand
(nothing under `vendor/`; the app by hand only hidden, with a copy of a file and
private folders; never kill). About forty minutes.

Hand back by SendMessage to "main" (your one hand-back is spent), at most 150 words,
leading "Can this be merged: Yes" or "No": the commits, the one function, the table's
cells and how many fail with it out, where else a facade message reaches the window
whole, every sentence that changed (old and new), the runs.
