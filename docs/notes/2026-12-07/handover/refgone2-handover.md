# `refgone2`: hand-over to a fresh engineer on Fable 5.2 (decision N-184)

The engineer of `refgone2` (Opus 5.5) was stopped at 15:13 on 2026-12-07 when the owner
paused all agents; the owner then moved every worker to Fable 5.2. It is not resumed.
You take the branch. You have written none of it.

## Where it stands

- Worktree /Users/edwardtan/git/solid-new/.worktrees/refgone2 , branch `refgone2`.
- Commits on `6a63bd06` (the old `refgone`): `07120081` (N-180: the rule and the words),
  `667f4067` (the changelog), `4aff3031` (the merge of `main` as it stood at 14:57, with
  `status1`). `main` has since taken `close1` (`bd3727bd`, sketch tools only): merge
  `main` again before the whole runs.
- **Changed and not committed** in the worktree: `app/src/edge_edit.rs` (11 lines; a copy
  is `refgone2-uncommitted-at-4aff3031.diff` beside this note). Written, never built or
  run. It is the previous engineer's repair of item 2 below. Read it; keep it or write
  your own.

## Read first

1. /Users/edwardtan/git/solid-new/AGENTS.md , whose rules bind you.
2. /Users/edwardtan/git/solid-new/docs/notes/2026-12-07/refgone-brief-6.md : the brief of
   this round (decision N-180). **Every rule in it binds you as it bound the engineer
   before you.**
3. In /Users/edwardtan/git/solid-new/docs/DECISIONS.md on `main`: N-180, then N-176,
   N-171, N-158, N-151 and N-142 (the history of the rule), N-165 and N-175 (the status:
   what is health and what is a report of an edit).
4. /Users/edwardtan/git/solid-new/docs/notes/2026-12-07/review-ag-refgone-5.md and
   `review-ag-refgone-6.md` (the sixth read: clean on everything it ran; cut short by the
   release check before its rule-outs, the head's runs and the merged build).

## What is left to do

1. **The merge `4aff3031` is not clean.** In a run cut short,
   `edges_counts_each_kind_of_unheld_end_by_edge` failed. The engineer's reading: on
   entering Edges the receipt (`edges_line`) says the row's unheld words and does not set
   the receipt's hold, so `status1`'s health says "Fillet 1: <words>" again after it; the
   bar says the notice twice. Its repair is the uncommitted change. Confirm the cause by
   a run before keeping the repair; the repair is done when the test fails without it.
2. **The test of `kept()`** (N-176's F4). With `kept()` made `set()` it fails only by its
   900-second wait running out. The engineer's reading: with `set()`, Return sends the
   stored names; the build fails; `finish_modifier` (`app/src/finish.rs`, about lines
   525 to 533) passes the same names to `apply_repick`; `Document::change` sees no
   difference and returns false; `finish_modifier` returns "The feature could not use
   those edges" before the edit is ended; the edit stays submitted and input stays held
   for good. No route was found that refuses with `kept()` in place, so it is latent on
   `main`. **Ruled by the architect:** (a) the test asserts the stored name first and
   waits for the answer to be taken, so that `set()` fails at the assertion in minutes;
   (b) the refusal branch ends the edit as every other answer does, as a small repair of
   its own with its own cell (a refusal there leaves the window answering). Confirm the
   reading by a run before building on it.
3. **Cells that review AG found missing** (by reading the merge): the unheld notice goes
   to the status through `counted()` as `short`, and no test covers it. In `status1`'s
   table (`app/src/refresh/tests/health_table.rs`), by the table's own lists: a row whose
   end is unheld, of both kinds ("ends elsewhere", "end face gone"), on a Fillet, a
   Chamfer and a sketch's row where the table's shape allows. What they hold (N-165,
   N-175, N-180 (2)): the notice is said once in the receipt of the row's own command
   (Select, Edges); after another row's command the bar says it as health ("Fillet 1:
   ..."), as the table's "short:" cells do; the row's panel says it wherever it stands;
   a row with a count and an end says both. Each cell fails with `short` taken off the
   notice or the notice left out of `counted()`.
4. The changelog as a commit of its own, true of the final head; the rule-outs of N-180
   (each named in the brief) with their failing cells; one of item 3's cells and N-180's
   two kinds on the hidden window; then the whole runs on the final head, each as a task
   you can stop: the model's crate, the app's crate, the 34 demos, the volumes.

## Hand back

The head's hash in one line the moment the code is committed (a fresh reviewer reads
it). The final message as the brief says: at most 250 words, "Can this be merged" first.
