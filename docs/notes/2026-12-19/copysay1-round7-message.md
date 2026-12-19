# copysay1 round 7: the message to its Codex engineer, 2026-12-19 (decision N-512)

Review BP read a sixth time, on the trial of your head with today's
`main` (`753e7cc0`), and is **not clean** on one finding, with two
breakages where the trial meets `removealone1`. Read its report whole
first: `/Users/edwardtan/git/solid-new/docs/notes/2026-12-19/review-bp-copysay1-report6.md`
(its files in `review-bp-evidence-sixth/` beside it and in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/sixth/`).
Worktree and folder as before
(`/Users/edwardtan/git/solid-new/.worktrees/new/trialA`, branch
`copysay1` at `7f138edf`;
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r5/`).

## What held

Your merge held in every item the reviewer checked (the three
resolutions, the six expectations, the union of test names: 3,072 on
the trial). The fifth read's case is closed. Thirty files through two
real older Saves: 120 second Saves byte for byte, every word `main`'s.
A pick with a record: the repeated ID in four shapes, renames, every
road that writes a file. Where the two repairs meet on a window, they
agree: an original survives a removal, a copy fails and is named with
"(removed)". No pick lost, no part or number changed.

## The finding

A Box, a Mirror in the Top plane keeping the original, a sketch on the
copy's upper face, an Extrude; then Box 1 turned 180° about X and
Union 1 turned 180° about X; then the Mirror removed. `main` keeps the
stored description, "the top of Box 1, the copy of Mirror 1", which is
right. The trial writes **"the bottom of Box 1, the copy of Mirror 1
(removed)"**, while its own heading says top. The mirror image of the
case writes top for bottom. Undo restores it, Redo writes it again.

The cause is where the reviewer puts it, and I have read it:
`Document::remember_removed_names` (`crates/model/src/document.rs`)
writes the record and then **composes the pick's description again**
(`words_from_rows`), with a side from `support_face_up`, which takes the
stored pose where the heading takes the resolved frame. Round 6 repaired
that maker's side for one case; this is the next case.

## The ruling (N-512): law M (a) is about what is said, not what is stored

N-454's limit for this read was: not clean on a pick with a record
stops the work for a reading of M (a) and M (b). This is that reading.

**A stored description has one maker, the pick's own, at the pick. The
removal does not write it.** `remember_removed_names` writes the record
(`removed_owners`, `removed_repeats`) and leaves `description` as it
stands. `support_face_up` and the composition at the removal come out.
What a person reads in this build (the heading, the bar, Properties,
the picked-edge line) is said from the pick and its record, live, as it
is now, with "(removed)". The file's description is the pick maker's
sentence, as on `main`: byte for byte `main`'s for the same steps.

Every finding since the third read has been a stored sentence written
by a second maker (the replay, the Save, the removal). There is no
second maker after this. An older build shows the pick-time sentence,
as it does for a file `main` saved; that is the price and the changelog
says it.

Not yours: the heading that goes to "bottom" on a cold reopen and the
bar's failure detail (both `main`'s too, `mirrorside1`); a stored side
that is stale after one turn on both builds.

## Measure first (the change uncommitted)

`round7_stored.tsv`: the stored description, the file's, the heading,
the bar and the failure detail at each step, on `main`, on your head
and with the change, for: your five cases of round 6; the reviewer's
two-turn case and its mirror image, from its saved inputs; a turn
before the pick, one turn after, two after; a Linear and a Circular
Pattern's copy; a Plane; a double Mirror; a pick with two losses one
after the other; Undo and Redo round the removal; Save, reopen.

**Go on only if** every stored and every file description with the
change is `main`'s byte for byte, and every live reading is your head's
except where your head's was the finding. Otherwise stop with the
table.

## Then

1. **Take `main` in** (`git merge main`; it holds `removealone1` and
   `shellexact1` now). I measured it: one conflict, the changelog (keep
   both entries and your own removals from the earlier still-open list).
   Four files merge by themselves and the reviewer has read them merged
   (`bindings.rs`, `lib.rs`, `names.rs`, `delete_plan.rs`): no finding.
2. **Where the two repairs meet, the tests are yours** (a merge keeps
   both sides' tests, N-069):
   - `crates/engine/tests/absent_original_instance.rs:134,145` does not
     compile on the merged tree: the two `Repeat` literals lack the
     `name` your branch added.
   - `crates/model/tests/removealone1.rs:1138`: seven expectations are
     `main`'s sentences for a copy lost to a removal; the merged build
     says the copy with "(removed)". Each expectation becomes the
     sentence the decisions give, written by hand, named in your table
     of changed expectations.
   - `CHANGELOG.md`: your entry's last bullet ("Still open on `main`
     too — Removing a pattern or mirror alone can break …") is repaired
     by `removealone1`: it goes.
3. The tables and ledgers of rounds 5 and 6 that expect a description
   composed at the removal change with the ruling: say how many
   expectations, and that each new one is written by hand or read from
   `main`, not from the maker under test.
4. The changelog's sentences about what the file keeps: made true
   (the file's description is the pick's own sentence; "(removed)" is
   said by this build from the record).
5. Tests that fail with the change out: the two-turn case in both
   directions asserts the file's description is the pick's sentence.
   Show the take-out's panic lines.
6. Runs on the final head (`export CARGO_BUILD_JOBS=4
   RUST_TEST_THREADS=4`, release, offline, one heavy run at a time):
   `cargo test --release --offline -p solid-engine --test absent_original_instance --test exact --test copy_names`;
   `cargo test --release --offline -p solid-model --test copykept --test removealone1`;
   the model's round trips
   (`cargo test --release --offline -p solid-model --no-fail-fast -- every_tracked_part_round_trips round_trip roundtrip file::`);
   the seven guard groups; the app's `patterns::`, `history::` and
   `combine::tests::`. Not the long list of round 6 again: the whole
   crates run on another machine on the merged head.

## The timebox

This is the last round on what is said of a removed copy. If the next
read finds another false sentence there, stored or said, the record and
"(removed)" come out of the branch and it goes in with the copy names
of its first item alone.

## Hand back

`report7.md` in your folder and your last message the same text: the
table with its counts against the go-on rule; the merge and the three
meeting items; the changed expectations with counts; the commits; the
take-out; the runs (exit, passed, failed, ignored, seconds); what you
did not run; `git log --oneline 7f138edf..HEAD`; `git status --short`
(empty). Times from `date`.

As before: hidden private windows only, each ended with the remote
client's `quit`; `solid` has no `--help` (a bare `solid`,
`solid --help` or an unknown flag opens a real window on the owner's
screen); never Save As or an export; never a bare `patch`; never `kill`
or `pkill` in any form.
