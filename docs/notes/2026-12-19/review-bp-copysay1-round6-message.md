# Review BP, sixth read: copysay1, round 6 (message to the Codex reviewer), 2026-12-19 (decisions N-454, N-488)

Your fifth report ("Not clean": a false side in a saved sentence; no pick
lost, no part changed) was ruled as decision N-454: the limit N-435 set
was applied. Round 6 is in the same worktree
(`/Users/edwardtan/git/solid-new/.worktrees/new/trialA`, clean, `copysay1`
at `cfb10d7c`: a merge of `main` as of 18 December 19:35 and four commits
on the `37ee6b31` you read). This read's report is `report6.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/`.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never
edited):
- `docs/DECISIONS.md`, row N-454: what was withdrawn, the one addition
  allowed, what is queued as `main`'s, and the limit after this read.
- `docs/notes/2026-12-18/copysay1-round6-message.md`: what the engineer
  was asked.
- `docs/notes/2026-12-19/copysay1-round6-report-codex.md`: its
  measurement (90 readings on three builds, then 30 on the final), the
  cause, the commits, the changed expectations with counts, three
  take-outs, its runs. Its files are in `copysay1-round6-evidence/`
  beside it and in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r5/round6/`.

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
- **The one addition** (N-454's second branch, which the engineer's
  table showed was the case): the wrong side was written at the removal,
  by a maker that did not have the support's normal. A support that is
  seen from a side is now described there with its normal
  (`support_face_up` in `crates/model/src/document.rs`).
- **Known, `main`'s, queued as `mirrorside1`, not a finding:** the bar's
  failure detail names the side a face was made as, where the heading
  names the side it is seen from.
- **Listed, not a finding:** a file that an older build has saved reads
  here as it reads on `main`.

## The question, put exactly

Does the branch at `cfb10d7c` lose a pick, change a part or a number, or
say a false thing that `main` does not say? And is your fifth finding
closed?

## What I ask of this read

1. **Your finding by your own steps, with your real builds of `main`
   and of v0.34.5:** the Box, the Mirror in the Top plane, the sketch on
   the copy's upper face, the Mirror removed, Save; then through the
   older build's Save and back; the mirror image of the case; the Plane
   on such a face; a Linear Pattern's copy. At each step the stored
   description, the file's, the heading: one side, the picked one.
2. **Each of the three changes put back, alone** (the engineer lists
   three take-outs: the replay, the regeneration at Save, the normal).
3. **One step to the side.**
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
     are `main`'s (the engineer compared 13,894 files against the head
     you read last, not against `main`: do it against `main` on a sample
     of your own).
   - *A pick with a record,* M (a) and (b): what you held in the fifth
     read (the repeated ID in four shapes; renames after a removal; the
     bar, Properties and the picked-edge line agreeing) still holds.
   - *Every road that writes a file,* and Undo and Redo around the
     removal and the Save: window and file in step.
   - *Cost:* Save composes nothing now; counts or CPU on your largest
     file at `37ee6b31` and at the head, never the clock.
4. **What the tables prove.** Most expectations changed (64,422 of
   88,002 walk prefixes, 26,424 edit readings). The engineer says the
   returned words come from handwritten phrases: check that the ledger
   does not call what it tests, and that a wrong side would turn a cell
   red (put one in).
5. **The changelog against the build:** older Saves, and the failure
   detail's limit.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline,
release; one heavy run at a time.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid-model --test copykept`
- `cargo test --release --offline -p solid-model --no-fail-fast -- every_tracked_part_round_trips round_trip roundtrip file::`
- `cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources:: refresh::tests::health_table:: file_commands:: working_files::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- the demos of your fourth read

Not yours: the model's whole crate (the engineer ran it: 933 passed, 4
ignored), the app's whole crate and the merge with today's `main` (mine,
on the node, after this read).

## Hand back

`report6.md` and your last message the same text. First line: "Clean" or
"Not clean" and why, in one sentence, on the question above. Then the
findings (each with its file, the steps, what is said and what is true,
and whether `main` has it); what held; the three take-outs' panic lines;
the side probes one by one; the runs (exit, passed, failed, ignored,
seconds); the windows started and each ended with `quit`; every probe
you did not run; `git status --short` (empty). Times from `date`.

As before: the app's binary has no `--help` (a bare `solid`,
`solid --help` or an unknown flag opens a real window on the owner's
screen); hidden private windows only, each ended with the remote
client's `quit`; never Save As or an export; never a bare `patch`; never
`kill` or `pkill` a window; change no source in the worktree and commit
nothing.
