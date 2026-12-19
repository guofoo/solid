# copysay1, round 6: the replay comes out; a returned file says what `main` says (message to the engineer), 2026-12-18

Review BP's fifth read of your round 5 (`37ee6b31`) is in:
`docs/notes/2026-12-18/review-bp-copysay1-report5.md` in the main checkout
(`/Users/edwardtan/git/solid-new`, read only), its evidence in
`review-bp-evidence-fifth/`; decision N-454 in its `docs/DECISIONS.md`.

**What held: both findings of the fourth read**, by the reviewer's own steps
on three builds (the repeated ID in four shapes; renames after a removal,
on disk and back from both older builds), 150 hidden windows, two take-outs
red on content. No pick lost, no part changed.

**Not clean, on one finding, by ordinary tools: a false side.** A Box, a
Mirror in the Top plane, a sketch on the copy's upper face (the bar says
"the top of Box 1, the copy of Mirror 1"); the Mirror removed; Save. The
heading says "Sketch on the top of Box 1, the copy of Mirror 1 (removed)";
the file says "the **bottom** of Box 1, the copy of Mirror 1 (removed)";
and after an older build has saved the file, the heading here says bottom
too. The mirror image of the case gives top for bottom. The reviewer read
why: the heading is made with the sketch's normal
(`pick_description_on_face`, `app/src/combine.rs:438`), the file's sentence
without it (`pick_description`, `crates/model/src/file/names.rs:59–71`), and
once the older Save has dropped the kind the stored sentence decides the
heading as well.

## The ruling (N-454): N-435's limit is applied

N-435 said that a fifth read not clean by ordinary tools takes the replay
out. It does.

1. **Law M (c) is withdrawn.** No path recognises a "returned sentence". A
   pick whose `removed_repeats` record is absent (never written, or dropped
   by an older build) is said exactly as `main` says it from the same
   bytes: the same functions, line for line where you can
   (`has_returned_sentence`, the `inline` form of `SavedPick`, the early
   return in `words_from_rows` and what hangs on them go).
2. **Law M (d) is withdrawn with it.** Save writes for every pick the
   description `main` writes: the stored one. `description()` in
   `file/names.rs` no longer makes a sentence at Save, and
   `descriptions_current` and its two callers in `file.rs` go: a Save of an
   unchanged document reuses the file's bytes as on `main`.
3. **Laws M (a) and M (b) stay**: a pick that carries a record is said from
   the record, with the copy's place and "(removed)"; a record that cannot
   be read, or an ID that stands twice, speaks for nothing.

What a person loses: a file saved by an older version comes back with that
version's words for a pick on a removed copy. The changelog says so.

## Measure first (no source changed), then go on or stop

The withdrawal may or may not put the right side into the file: I have not
measured where "bottom" is written. `crates/model/src/document.rs:842` and
`:898` write a pick's description at a removal with `pick_description`
(no normal); `document/attachment.rs:277` writes it at the pick with
`pick_description_on_face`.

Make this table before any edit, on `main` (`d17e3259` or later), on your
head, and on your head with (c) and (d) taken out in a private copy. Rows:
the reviewer's two cases (picked from Top at Y = 50; picked from Bottom at
Y = −50), a sketch on a linear pattern's copy, a sketch on the original (no
repeat), a Plane on a mirror's copy. Columns, at each step (the pick; Save;
the repeat removed; Save; the file with `removed_repeats` stripped, as an
older Save leaves it; reopened): the stored `description`, the file's
`description`, the heading, the bar's failure detail.

- **If with (c) and (d) out every cell equals `main`'s** except where a
  record makes the words (the place and "(removed)"), and the side written
  into the file is the side the heading shows: go on with the withdrawal
  alone.
- **If the wrong side is written at the removal** (lines 842 or 898): the
  description written at a removal for a support that is seen from a side
  (a sketch's face, a plane's face) is made by the maker the heading uses,
  with that support's normal. That is the one addition allowed. Go on.
- **If it comes from anywhere else, or `main` itself writes the wrong side
  into the file: stop and report** with the table.

**Not yours, and listed:** the bar's failure detail names the side the face
was made as ("bottom") where the heading names the side it is seen from
("top"). `main` does the same (the reviewer shows it on both older builds);
it is queued as its own piece. Do not repair it here; the table shows that
your head and `main` say the same there.

## Do

1. Merge `main` into the branch first (it merges without conflict today;
   `gatefew1` stage 2 is in it, decision N-452). If a conflict appears, stop
   and describe both sides. `main`'s source check
   `every_reader_of_a_tap_count_is_known` counts the words `taps`,
   `tap_count` and the like by file: if your test files add hits, a made-up
   count in a test is entered with its count and you say what it is; a
   reader of Makepad's tap count in production code is not entered: stop
   and report.
2. The measurement above, saved as a `.tsv` in your folder.
3. The withdrawal, as ruled; the one addition if the table calls for it.
4. **The tables say the new rule.** In the returned-files harness
   (`crates/model/tests/copykept.rs`, `copykept/`,
   `app/src/patterns/tests/copy_sequences.rs`): for a file an older Save has
   been through, the expected words are `main`'s, written by hand for the
   cases the walk names (not taken from the function under test); at every
   Save the file's `description` is the stored one. The reviewer's two cases
   are rows of their own, by hand: the file's sentence, the heading before
   and after the return, Undo and Redo, a second Save byte for byte.
   Expectations of rounds 3 to 5 that held the old rule change; say how
   many, by table, and show three of each kind before and after.
5. **13,894 record-free files** stay byte for byte what they were (your
   round 5 count): run it again.
6. The changelog: the paragraph on files from older versions says what is
   so now; the still-open list gains the split between the heading's side
   and the failure detail's.

## Stop and report, rather than decide, if

- taking (c) out changes what a pick **with** a record says, or a failure,
  a volume or exactness anywhere in the 261 cases;
- `main`'s own words for a returned file are false in a way that loses a
  pick or names another part (say the case; that is a ruling);
- anything under `crates/engine` or `app/src` outside tests would have to
  change beyond deleting what served (c) and (d).

## Take-outs (show the failing lines)

With `has_returned_sentence` put back: the returned-files rows fail on
words. With the regeneration at Save put back: the reviewer's two rows fail
on the file's sentence. With the one addition taken out, if you made it:
the two rows fail on the side.

## Runs (yours)

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` first; offline; release.

- `cargo test --release --offline -p solid-model` (the whole crate: you
  touch its tests)
- `cargo test --release --offline -p solid-engine` only if a file under
  `crates/engine` changed
- `cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources:: refresh::tests::health_table:: file_commands:: working_files::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/volumes.sh`
- `tools/gate/demos.sh` (all)

A window you start yourself is hidden, remote, with a file path and private
data and lock folders, and is ended with the remote's `quit`: the `solid`
binary has no `--help`, and `solid --help`, a bare `solid` or an unknown
flag opens a real window on the owner's screen. Never press Open, Import
STEP, Save As, Export STL or Export STEP, and never Save a document that
has no path.

Not yours: the app's whole crate on the merged head (another machine).

## The limit

This is the take-out N-435 named, not a sixth repair of the replay. If the
sixth read is not clean on a returned file, there is nothing left to take
out and the architect decides whether the record is worth its key; if it
is not clean on a pick that carries a record, the work stops for a reading
of laws M (a) and M (b) before any code.

## Hand back (`report-round6.md` in your folder, and your last message)

The measurement's table and which branch of it you took; what you removed
and what you added, by file and commit; the expectations changed, by table,
with the three examples of each kind; the take-outs; the 13,894; the runs
as a table (command, exit, passed, failed, ignored, seconds, from the
commands' own output); what you did not run; `git status --short` (empty)
and `git log --oneline 37ee6b31..copysay1`. Times from `date`.
