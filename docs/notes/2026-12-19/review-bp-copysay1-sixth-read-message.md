# Review BP, sixth read: copysay1 merged with today's main (message to the Codex reviewer), 2026-12-19 (decisions N-454, N-488, N-508)

Your fifth report ("Not clean": a false side in a saved sentence; no pick
lost, no part changed) was ruled as decision N-454: the limit N-435 set
was applied. Round 6 followed, and then `main` was merged into the
branch. **This read is on what will merge: the trial commit `753e7cc0`
(branch `trial/copysay1-main2`), which is today's `main` and the branch
`copysay1` at `7f138edf`.** It is checked out nowhere: take it into a
private copy under your folder
(`git -C /Users/edwardtan/git/solid-new archive 753e7cc0 | tar -x -C <your folder>`),
as you took `main` and v0.34.5. `main` for every comparison is the
trial's first parent, `61c62c8c`. This read's report is `report6.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/`.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never
edited):
- `docs/DECISIONS.md`, row N-454: what was withdrawn, the one addition
  allowed, what is queued as `main`'s, and the limit after this read.
  Row N-488: round 6 as it came in.
- `docs/notes/2026-12-18/copysay1-round6-message.md`: what the engineer
  was asked.
- `docs/notes/2026-12-19/copysay1-round6-report-codex.md`: its
  measurement (90 readings on three builds, then 30 on the final), the
  cause, the commits, the changed expectations with counts, three
  take-outs, its runs; files in `copysay1-round6-evidence/`.
- `docs/notes/2026-12-19/copysay1-merge-report-codex.md`: the merge of
  `main` as of 19 December 00:38 into the branch (`4f9e4355`, then
  `7f138edf`): three conflicts and how each was resolved, six changed
  expectations, the count of test names, its runs; files in
  `copysay1-merge-evidence/` and in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r5/merge-main/`.

## What the trial holds beyond the branch

`main` took in two branches after the engineer's merge:
- `removealone1`: features on the original survive removing or switching
  off a Pattern or a Mirror alone, and Delete no longer asks about them.
  It changes the engine's names and edge matching and the model's Delete
  plan. **It is next to this branch's subject** (what is said of a pick
  whose repeat was removed).
- `shellexact1`: a tapered Loft's flat walls are exact planes. Nothing
  of this branch's.

The trial's one conflict is the changelog (both entries kept; the
branch's own removals from the earlier still-open list kept). Four files
that both sides changed merged without a conflict and nobody has read
them merged: `crates/engine/src/bindings.rs`, `crates/engine/src/lib.rs`,
`crates/engine/src/names.rs`, `crates/model/src/document/delete_plan.rs`.

## What stands now

- **Law M (a) and M (b) stay** (N-421, N-435): a pick with a record is
  said from the record, with its place and "(removed)"; a record that
  cannot be read, or an ID that stands twice among a pick's entries,
  speaks for nothing.
- **Law M (c) and M (d) are withdrawn** (N-454). A sentence that comes
  back from an older build without its record is no longer replayed: the
  pick is said by this build, from the document and its records, as
  `main` says it. Save no longer composes sentences: a stored
  description is written as stored.
- **The one addition** (N-454's second branch): the wrong side was
  written at the removal, by a maker that did not have the support's
  normal. A support that is seen from a side is now described there with
  its normal (`support_face_up` in `crates/model/src/document.rs`).
- **Known, `main`'s, queued as `mirrorside1`, not a finding:** the bar's
  failure detail names the side a face was made as, where the heading
  names the side it is seen from.
- **Listed, not a finding:** a file that an older build has saved reads
  here as it reads on `main`.

## The question, put exactly

Does the trial `753e7cc0` lose a pick, change a part or a number, or say
a false thing that `main` (`61c62c8c`) does not say? And is your fifth
finding closed?

## What I ask of this read

1. **Your finding by your own steps, with your real builds of `main`
   and of v0.34.5:** the Box, the Mirror in the Top plane, the sketch on
   the copy's upper face, the Mirror removed, Save; then through the
   older build's Save and back; the mirror image of the case; the Plane
   on such a face; a Linear Pattern's copy. At each step the stored
   description, the file's, the heading: one side, the picked one.
2. **Each of the three changes put back, alone** (the engineer lists
   three take-outs: the replay, the regeneration at Save, the normal).
3. **The merge.**
   - The three resolutions in `4f9e4355` (`app/src/patterns.rs:851`,
     `app/src/patterns/tests.rs:879` and `:1971`): both sides' rules
     hold in the merged code, on a window and in the tests.
   - The six changed expectations of the merge report: each is what the
     decisions it names say. One of them is a number: a clicked
     measurement of 19.98765432109 is stored and shown as 19.987654.
     What `main` stores and shows for the same click, and whether a
     typed value keeps its digits on both.
   - No test dropped: your own count of test names on `61c62c8c`, on
     `7f138edf` and on the trial; the trial holds the union.
4. **Where the two repairs meet** (one step to the side, new in this
   read). With `removealone1` in: a Pattern and a Mirror removed alone
   where later features stand on the original and on a copy; the same
   switched off and on. For each pick: does the feature stand as `main`
   has it, and what do this branch's sentences say of it. "(removed)"
   stands beside a name only where the repeat is gone and the pick was
   on its copy; a pick on the original that survives says nothing
   false. The four files that merged automatically, read as merged.
   `main`'s tests for this (`crates/engine/tests/absent_original_instance.rs`,
   `crates/model/tests/removealone1.rs`) and the branch's (`copykept`)
   on the trial.
5. **One step to the side, as planned before the merge.**
   - *Other sides.* A Mirror in the Front and in the Right plane (which
     words swap there); a double Mirror; a Mirror of a Pattern; a
     Circular Pattern's copy at 180 degrees and at 90; a side wall where
     there is no top or bottom; a face at a slant; a cylinder's end; a
     copy whose generating item was itself moved or turned before the
     removal. What `support_face_up` answers in each, against the
     heading.
   - *Without the replay.* Thirty files of your own with removed-repeat
     picks, through your real older builds' Save and back: every
     sentence here is `main`'s for the same file, and no pick is lost,
     no row fails that did not fail, no volume moves.
   - *Without the regeneration.* A rename, then Save: the file's
     description is the stored one. For a file with no record, the bytes
     are `main`'s, on a sample of your own.
   - *A pick with a record,* M (a) and (b): what you held in the fifth
     read (the repeated ID in four shapes; renames after a removal; the
     bar, Properties and the picked-edge line agreeing) still holds.
   - *Every road that writes a file,* and Undo and Redo around the
     removal and the Save: window and file in step.
   - *Cost:* Save composes nothing now; counts or CPU on your largest
     file at `37ee6b31` and on the trial, never the clock.
6. **What the tables prove.** Most expectations changed in round 6
   (64,422 of 88,002 walk prefixes, 26,424 edit readings). The engineer
   says the returned words come from handwritten phrases: check that the
   ledger does not call what it tests, and that a wrong side would turn
   a cell red (put one in).
7. **The changelog against the build,** both entries: older Saves, the
   failure detail's limit, and the sentences the branch took off the
   earlier still-open list (each is repaired on the trial).

## Runs (yours, on the trial in your private copy)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline,
release; one heavy run at a time.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid-model --test copykept --test removealone1`
- `cargo test --release --offline -p solid-engine --test absent_original_instance --test exact`
- `cargo test --release --offline -p solid-model --no-fail-fast -- every_tracked_part_round_trips round_trip roundtrip file::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- the demos of your fourth read

Not yours: the app's whole crate (its `patterns::` modules alone took
the engineer 13,736 s on this machine), the model's and the engine's
whole crates, every demo and the volumes. They are running on another
machine on this same commit, and I read them.

## Hand back

`report6.md` and your last message the same text. First line: "Clean" or
"Not clean" and why, in one sentence, on the question above. Then the
findings (each with its file, the steps, what is said and what is true,
and whether `main` has it); what held; the three take-outs' panic lines;
the merge's items and the meeting of the two repairs, one by one; the
side probes one by one; the runs (exit, passed, failed, ignored,
seconds); the windows started and each ended with `quit`; every probe
you did not run; `git -C /Users/edwardtan/git/solid-new/.worktrees/new/trialA status --short`
(empty). Times from `date`.

As before: the app's binary has no `--help` (a bare `solid`,
`solid --help` or an unknown flag opens a real window on the owner's
screen); hidden private windows only, each ended with the remote
client's `quit`; never Save As or an export; never a bare `patch`; never
`kill` or `pkill` a window; change no source in any worktree and commit
nothing.
