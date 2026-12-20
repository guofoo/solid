# mirrorfuse1, round 4: review CS's second read, two findings (message to the same engineer), 2026-12-20 (decisions N-619, N-592, N-615, N-101)

Review CS read round 3 on the trial `76b7c16f` (your `6b342a9a` with
`main` `5caca27e`), in its own probes and in hidden windows. Most of
it held, and held well: its eleven first-read cases and the hollow
one build at hand after the edit and after reopening (12 of 12,
where `main` fails all twelve); the six take-outs are red, each
alone; 18 of 18 joins that come and go; 10 of 10 away from the origin
and turned; law F 32 of 32; priority 70 of 70; damaged marks 45 of 45;
the readers that still fail say `main`'s sentences byte for byte (20
of 20). It is not clean on two findings. The report and its tables are
in your folder (the header above says where). Read the report first.

## Finding 1: the seed's measure where the seed's face is not whole

`ItemFrames::record_seed` takes the bounds of the uncut prism or
cylinder. Round 3 kept it away from a seed that is trimmed *inside*
the repeat (a Fillet, a Chamfer, a Cut before the Pattern: 22 rows
declined in `main`'s words, rightly). It did not keep it away from a
seed's face that is trimmed from *outside* the repeat:

- **the stock the seed is joined to** buries or swallows part of it
  (a plate with the bottom 4 mm of a patterned cylinder in it; a
  taller wall over one side of a patterned boss);
- **a feature after the repeat** cuts it (a Cut after the Pattern or
  the Mirror, before the Hole).

Before the copies join, the pick is placed on the face as it is,
trimmed. When an edit joins them, `bindings.rs:448` and
`radial_hole.rs:132` change to the seed's uncut measure, and the hole
jumps with no word. Nine rows in six documents; the reviewer's
replays, each in windows, with hand figures:

| Document (its table's name) | Pick | Hand | `main` | Your head |
|---|---|---|---|---|
| `3a_cyl_embed_h12_orig` | Radial Hole, lower end 5.5, on the original | (0, 0, 9.5) | (0, 0, 9.5), exact | **(0, 0, 5.5), exact, no word** |
| `3a_stock_embeds_cyl_orig` (from end 3) | the same kind | (0, 0, 7) | (0, 0, 7), exact | **fails**: "the drill centre misses its cylindrical face" |
| `3a_stock_embeds_cyl_orig_fe5` | the same kind | (0, 0, 9) | (0, 0, 9), exact | **(0, 0, 5.34), not exact, no word** |
| `3a_cut_after_pattern_cyl_orig` | Radial Hole, lower end 3, on the original, a Cut after the Pattern | (0, 0, 6) | (0, 0, 6), exact | **half a hole across the cut rim at (0, 0, 3.425), no word** |
| `3a_stock_wall_trims_boss_top` | Centre and Offset [1, 0] on copy 2 | (−18, −5, 19) and (−17, −5, 19) | fails, "is gone" | **(−20, −5, 19) and (−19, −5, 19), no word** |
| `3a_cut_after_pattern_boss` | Centre and Offset | (−10, −17, 19) and (−9, −17, 19) | fails, "is gone" | **(−10, −15, 19) and (−9, −15, 19), tangent to the cut wall, not exact, no word** |
| `3a_mirror_cut2mm_c2`, `3a_mirror_cut_after_cyl_c2` | Radial Hole on the Mirror's copy, cut after the Mirror | (0, 0, 14) | fails, "is gone" | **(0, 0, 16), no word**; half a hole at 16.575 |

The first four are worse than a silent other place: **`main` builds
them right at hand and your head does not.** Round 3's message said
"no cell that was at its hand place before is lost". These are lost
cells, and they are on the original, which round 3 gave the seed's
measure too.

## The law, made exact

Round 3's law stands: a marked pick found through a joined face is
placed only by what belongs to the picked copy, and where that cannot
be had exactly the row fails in `main`'s words. What "belongs to the
picked copy" is was left to you and I now rule it:

**After a join, the face the pick stands on is the part of the joined
face that lies inside the seed's face carried to the picked copy.**

1. **Where that part is the seed's face whole,** the seed's measure
   places the pick. That is round 3's repair and it stays.
2. **Where it is less than whole because of something that is not a
   copy of the same repeat** (the stock, a Cut or another feature
   after the repeat), that part is what the pick stood on before the
   join, and its own extent places the pick: its lower and upper
   limits along the axis for a Radial Hole, its bounds for Centre and
   Offset, and so for every reader of your round 3 list. The hole
   stays where it was.
3. **Where another copy of the same repeat has taken part of it** (a
   copy standing on another's face, a copy inside another), **or
   where the engine cannot tell 2 from 3 exactly,** the row fails in
   `main`'s words.

Never the uncut seed where the face is trimmed; never the joined
face's extent. The original is a copy like the others here.

Two things follow and are part of the law:

- **Whole means whole over the face, not at sample points** (law V,
  decision N-587, ruled on another branch: an acceptance holds over
  the whole face or it is not made). If the test is made on the mesh,
  say what bounds it and why a trim smaller than a triangle cannot
  pass it.
- **The measure of the round is continuity.** For every cell: the
  place after the join is the place before the join carried with the
  copy (and that is the hand figure), or the row failed in `main`'s
  words. A cell where the two places differ and no sentence is shown
  is the fault, whatever the cause.

How the part is found is yours (the contributor table you built in
round 3 knows which faces made the joined face; the seeds' own solids,
carried to the other copies, say exactly where another copy stands).
Measure before you choose.

## Finding 2: two of the app's tests are red on your head

`cargo test --release --offline -p solid -- patterns::` on the trial:
72 passed, 2 failed (808 s), both in
`app/src/patterns/tests/copy_sequences.rs`:

- `a_mirrored_sketch_keeps_the_picked_side_through_removal_and_an_older_save`
  (line 860): 6 of 30 wrong, each the heading after the Mirror is
  removed: `"Sketch on the top of Box 1, a copy of Mirror 1 (removed)"`
  where the table expects `"Sketch on the top of Box 1"`.
- `every_order_of_renames_and_losses_speaks_from_the_rows` (line 627):
  4,428 of 88,002 prefixes and 687 of 27,771 distinct files wrong, the
  same words (`"the top of Locating lugs, a copy of Linear Pattern 1
  (removed)"` for `"the top of Locating lugs"`).

The cause is yours and intended: a pick fixed to a repeat that is
later removed now names it (`document.rs`, the `removed_owners`
branch; your take-out 5 holds it in the model). `6b342a9a` moved the
model's `copykept.rs` and did not run the app's module, which holds
the same words. My round 3 message did not list that module among
your runs; it should have.

**Ruled:** the new words are right and the app's table follows. On
`main`, after the repeat is removed alone, a Sketch made on a copy
reads "Sketch on the top of Box 1" and fails with "the end of Extrude
2 is gone", where the end of Extrude 2 is there to see. Your sentence
says what happened. So:

- the expectation in `copy_sequences.rs` changes **by the rule, not by
  the output**: a pick fixed to the removed repeat names it, as
  ", a copy of <its name at removal> (removed)"; a pick with no mark
  reads as on `main`, in every cell. Say in the report how many cells
  moved in each of the two tests and that no cell of an unmarked pick
  did;
- the 687 files: say what differs in them (the description written at
  Save) and show that such a file opens and saves byte for byte on
  your head, and what `main`'s build reads in it;
- nothing else under `app/` changes.

## What is asked, measured first

1. **The table before any change** (`r4/cells-before.tsv`), generated
   from lists: the seeds your measure accepts (a prism by its
   outline, a cylinder, a Box) by what trims the picked face from
   outside the repeat (nothing; the stock burying part of it from
   below; the stock swallowing a side; the stock flush with it; a Cut
   after the repeat on the original, on a copy, on both; another
   feature after the repeat) by the repeats of your stage tables
   (Mirror by Keep original, Linear along the axis and across it in
   one and two directions, Circular by a picked axis and by the
   origin, nested) by the readers of your round 3 list (Centre,
   Offset, anchor, the Radial Hole's two ends, and the rest) by the
   copy (the original, copy 2, copy 3) by the state (made, the join,
   Undo, Redo, reopened). For each cell on `main` and on your head:
   the place before the join, the place after it, the hand figure;
   and one of four counts: at hand; failed in `main`'s words;
   **elsewhere with no word**; **at hand on `main` and not on your
   head**. The reviewer's nine rows and four lost cells are among
   them and must reproduce.
2. **Also in the table: a copy that takes part of another's face**
   (a Linear Pattern whose direction rises out of the face; a Mirror
   in a slanted plane; a copy inside another), so that case 3 of the
   law is measured and not assumed.
3. **The repair, by the law.** After it the third and fourth counts
   are 0 in every cell, and every cell at hand before is at hand.
4. **The reviewer's replays as tests** through documents, with their
   hand figures, in the model's `copy_frames`.
5. **Take-outs:** each new piece out alone, its cells red, the panic
   line; restored, green. Round 3's six still red.
6. **Finding 2** as ruled above.
7. **Kept:** round 3's counts by state, law F, the eleven and the
   hollow case, the twenty failing readers' sentences.
8. **The changelog, your entry.** (a) Under still open, one line for
   what decision N-615 found on `main` and your branch leaves as it
   is: a Hole on a boss or a cylinder that has **no** copy mark (made
   before the Pattern or Mirror, or saved by an older build) lands
   elsewhere with no word when the copies join; seven of thirteen
   measured, for example a Radial Hole 7 mm up the original cylinder
   that is found 17 mm up after the copies fuse along the axis. Queued
   as `barejoin1`. (b) One line for what case 3 of the law refuses,
   with a figure. (c) Leave the wording of the rest; I rewrite four
   sentences of it at the merge.

Do not stop on what a table shows: report it, repair what the round
names, count the rest.

## Your worktree and what not to merge

`/Users/edwardtan/git/solid-new/.worktrees/new/frameM`, on
`mirrorfuse1` at `6b342a9a`, clean. **Merge nothing in this round.**
`main` has moved since `5caca27e` only under `docs/`, and a batch of
five other branches is in its whole run; your branch meets it at an
integration, not here.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a
time, in the foreground:

1. the engine's whole crate;
2. the model's `copy_frames`, `removealone1`, `copykept` and every
   other test file you touch, as you work;
3. `tools/gate/volumes.sh`;
4. the model's whole crate, once, on the final head (owed: the round
   changes where a Hole is built, N-522). `exact_profiles`' resized
   pillow blocks can time out on a busy machine on `main` too: if it
   is red, rerun that binary alone and report both;
5. **the app, last, once each, on the final head:**
   `cargo test --release --offline -p solid -- patterns::tests::copy_sequences::`
   and then the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
   The app's test binary is the heaviest thing on this machine and you
   cannot see what else runs: build it once, run these two filters
   once each, and nothing else of the app. If the first is red, repair
   and run it once more; say how many times you ran it.

**Not yours:** the app's whole crate, the rest of `patterns::`, the
demos and every window: the reviewer replays in windows at its third
read, and the whole run is made on the batch.

## Rules

Your sandbox is as before: builds, test binaries, the volume gate and
commits; no app window, no demo script, no process listing. Nothing
under `vendor/`, `docs/`, `tools/` or `demos/`; under `app/` only
`app/src/patterns/tests/copy_sequences.rs`. `patch` in this shell
fetches from the network: `git apply` or `/usr/bin/patch`. A probe of
yours runs four threads. Nothing is pushed.

## Hand back

`report10.md` in your folder and your last message the same text:
start and end from `date`; a finding of your own first, if the table
gave one; the table's four counts before and after, on `main` and on
your head, with the reviewer's nine rows and four lost cells by name;
how the part of the face is found and how "whole" is decided, with
its bound; case 3's cells; the tests; the take-outs with their panic
lines; finding 2's counts; the runs with exit, passed, failed,
ignored and seconds, and how many times the app's binary ran; every
check not run; `git log --oneline 6b342a9a..HEAD`; `git status
--short`.
