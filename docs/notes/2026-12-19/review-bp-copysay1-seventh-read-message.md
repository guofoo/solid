# Review BP, seventh read: copysay1 round 7, on the trial with today's `main` (message to the Codex reviewer), 2026-12-19 (decision N-516)

Your sixth report ("Not clean": after two turns the removal writes the
opposite side into a stored description; two tests broken where the
branch meets `removealone1`) went back as one ruling (N-512), and round
7 is in. **This read is of the trial:**

    trial/copysay1-main3 = 23ee25c1
      parents: main ff2fa610, copysay1 399e1b38

The engineer merged `main` itself this time (`3b673aef`); `main` has
gained one more merge since (`shellmesh1`: the engine's Shell). No
conflict; git merged `crates/engine/tests/finish.rs` (both sides have
lines there) and the changelog. Take it into a private folder
(`git -C /Users/edwardtan/git/solid-new archive 23ee25c1 | tar -x -C <folder>`).
The worktree
(`/Users/edwardtan/git/solid-new/.worktrees/new/trialA`, `copysay1` at
`399e1b38`, clean) is not edited. This read's report is `report7.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/`.

## Read first

- `docs/DECISIONS.md` in the main checkout, rows N-512 and N-516.
- `docs/notes/2026-12-19/copysay1-round7-message.md` (what was asked)
  and `copysay1-round7-report-codex.md` (what was built), with
  `copysay1-round7-evidence/`. The engineer's folder:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r5/`
  (`round7_stored.tsv`, `r7/`).

## The law (N-512): what is stored and what is said

**A stored description has one maker, the pick's own, at the pick. The
removal of a repeat does not write it.** The removal writes the record
(`removed_owners`, `removed_repeats`) and nothing else. What a person
reads in this build (the heading, the bar, Properties, the picked-edge
line) is said from the pick and its record, live, with "(removed)".
The file's description is `main`'s byte for byte for the same steps. An
older build shows the pick-time sentence, as it does for a file `main`
saved.

I read the removal on the trial (`Document::remember_removed_names`,
`crates/model/src/document.rs`): it inserts into the two records and
touches no description; `support_face_up` and `words_from_rows` are
gone.

**Not a finding by itself, `main`'s (`mirrorside1`):** the heading that
goes to the made side on a cold reopen; the bar's failure detail naming
the side before the mirror; a pick-time side that is stale after one
turn on both builds.

## What I ask of this read

1. **Your sixth finding by your own steps,** both directions, from your
   saved inputs, in windows of the trial: after the removal, Undo, Redo,
   Save and a cold reopen the file's description is the pick's sentence
   and equals `main`'s bytes; the heading says the copy with
   "(removed)".
2. **The writers, from the code.** List every place on the trial that
   assigns a pick's stored description, in the model and the engine (I
   see `document.rs` near 802, `document/attachment.rs` near 277,
   `document/finish_edges.rs` near 441, `document/sketch/references.rs`
   near 266, `crates/engine/src/exact.rs` near 355). For each: is it
   the pick's own maker, at a pick or a re-pick; does `main` have it
   unchanged; can a removal, a Save, an open or a rename reach it. One
   that composes a description at another moment than a pick, and that
   `main` does not have, is the finding of five reads over again.
3. **Bytes against `main`, on documents of your own** (not the
   engineer's eighteen): the holders (Chamfer, Fillet, Hole, Shell,
   Sketch, Plane, Up to Face, a dimension), a grid, nested repeats, two
   losses one after the other, a rename between pick and removal and
   after it, turns before and after the pick. For the same steps the
   two builds' files differ only in the two record keys.
4. **What is said, as your earlier reads asked it:** the heading, the
   bar, Properties and the picked-edge line name the removed copy with
   "(removed)" from the record, follow a rename of a row that still
   stands, and keep the name a removed row had; a file saved by a real
   older build comes back saying what `main` says; the repeated ID and
   the unusable record as in your fourth read. A sample is enough where
   the code did not change; say what you sampled.
5. **The changed expectations.** 385 stored readings in the model's
   tables and the app's ledger changed with the ruling. The engineer
   says none comes from the maker under test. Check a sample of each
   table: the expected text is written by hand, is the fixture's own, or
   is `main`'s.
6. **Where the two repairs meet** (your section 2 of the sixth read):
   `crates/engine/tests/absent_original_instance.rs` compiles and
   passes; the seven sentences in `crates/model/tests/removealone1.rs`
   (lines 1106 to 1112) are what law M (a) gives, each read against a
   window; the changelog no longer lists as open what `removealone1`
   repaired. And `finish.rs` as git merged it.
7. **The repair put back:** the production change of `54158c7a`
   reversed alone; the two-turn test must fail on content in both
   directions.
8. **The changelog's entry on the trial** against the build: what the
   file keeps, what this build says, what an older build shows, the
   limits.
9. **Runs on the trial** (`export CARGO_BUILD_JOBS=4
   RUST_TEST_THREADS=4`; release, offline; one heavy run at a time):
   `cargo test --release --offline -p solid-engine --test absent_original_instance --test exact --test copy_names --test finish`;
   `cargo test --release --offline -p solid-model --test copykept --test removealone1 --test copysay`;
   the model's round trips
   (`cargo test --release --offline -p solid-model --no-fail-fast -- every_tracked_part_round_trips round_trip roundtrip file::`);
   the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   `cargo test --release --offline -p solid -- patterns::`. The whole
   crates, the volumes and all demos run on another machine on this
   same commit: not yours.

## The verdict

A review is clean when it confirms no loss of work and no wrong part or
number (N-101); this branch is also held to its subject: **no false
sentence, stored or said, that `main` does not have.** First line:
`Clean` or `Not clean — …`. For a finding say whether it is stored or
said, and whether `main` does the same. N-512 set the limit: this was
the last round on what is said of a removed copy; a false sentence
there takes the record and "(removed)" out of the branch.

Then: what held; the take-out's panic lines; the runs (exit, passed,
failed, ignored, seconds from `date`); every probe you did not run.

## Conduct, as before

Hidden, private windows only (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own), each
ended with the remote client's `quit`. `solid` has no `--help`: a bare
`solid`, `solid --help` or an unknown flag opens a real window on the
owner's screen. Never Open, Import, Save As or an export; never Save a
document without a path. Never a bare `patch`. Never `kill` or `pkill`
in any form. Nothing in the main checkout or in a worktree is edited;
no commit. Your last message is the report's text.
