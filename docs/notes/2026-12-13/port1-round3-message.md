# `port1`, round 3: the message to the engineer (Opus), 2026-12-13

Written at 05:30 after review AQ's second read of `cdf09fb0` (not clean). Decision N-280.
Sent to the port's engineer when a place is free (`.worktrees/new/port1`, branch `port1`).

---

Round 3 of `port1`, on top of `cdf09fb0`, same branch, same worktree
(/Users/edwardtan/git/solid-new/.worktrees/new/port1), same rules. Review AQ's second read is
**not clean**. Read it whole first:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-13/review-aq-port1-second-read.md (its
scripts, its tables and the three files the first finding stands on are beside it in
`review-aq-2-evidence/`; its folder is
/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-port1/second/ , read only).
Decision N-280 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md is the ruling this message
carries.

What the read confirms, so that you do not spend time on it: 973 sketch files exchanged
between the tag's program and the head in both directions (965 identical at the first save,
eight differ in coordinates only, by at most 7.8e-8 mm; every head save and every edited save
reopens on the tag with the same bytes; volumes agree to six places); A1, A2 and B each fail
on content when reversed; A3's withdrawal (N-249) is justified; arc1's 6,265 sweep lines are
the old platform's; the kernel's 2,589 tests and the facade's 44 pass on your head (the
reviewer ran them: your whole run does not include them, and my record N-266 said it did).

## 1. The port does not narrow what opens (the blocker)

On the tag's own window: a Front sketch, Line from the origin, typed `2500 0`,
`0.0000002 90`, `2500 180`, `0.0000002 270`, Finish Sketch, Save. The tag opens it again
and saves the same bytes ("1 closed outline, area 0.001 mm2"). The head refuses it as
damaged: "item 1 Outline 1: A path needs at least three different corners". The same at
200 by 0.000000015 mm. With A1's corner test alone undone both open on the updated
platform. The three files are `review-aq-2-evidence/tag-flat{0,1,2}.solid.unchecked`.

N-245 (a) ruled that whether a path has three different corners and whether two sides
overlap are judged at the sketch's zero. It was written for the build (the profile: `f1c`'s
Extrude must refuse as the tag's does), and it was written without saying where it does
**not** apply. It reached the reader. That is my ruling's breadth, and it is corrected:

- **Reading a file is not a build and not a gesture.** Every file the tag's reader accepts,
  the head's reader accepts, with the sketch as read (A2). The checks a file passes through
  on its way in are the tag's, to the letter.
- **The zero judges what is made from here on**: a gesture (a click, a typed side, a drag, a
  tie) and a build (Extrude and the other features refuse an outline whose corners are one
  at the sketch's zero, with words and with no body, as `f1c`'s overlap does).
- A file that opens and cannot be built says so as the overlap case does today ("Two sides
  of the outline overlap: Extrude will refuse this sketch"): the sketch's summary names what
  a feature will refuse, in the words the feature will use. No new sentence where one
  exists.
- The one refusal that stays is N-249's: the hand-altered file that no tag ever saved. Its
  line in the changelog quotes what the head says today (the reviewer saw "the outline
  crosses itself"; the piece says "three different corners").

**The class, held by a table made from a list, not by these two files.** The list is every
check on the path a file takes from disk to an open document (`Document::open`, the
sketch's `validate_stored` and what it calls, the profile fallback, the migrations) whose
criterion differs between `v0.34.3` and your head: produce it from the diff and give it in
the hand-back, each with its file and line on both sides. For each entry, a file **saved by
the tag's program** (/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.3/solid ,
hidden, with `solid-remote` beside it; or the tag's writer where the window cannot make it,
said so) that the tag's criterion accepts and the head's new one would not: it opens on the
head, shows the sketch as read, saves bytes the tag opens, and the feature that cannot be
built from it says why. The reviewer's three files are the first rows. An entry for which
no tag-saved file can be made is listed with the reason. Rule-out: A1's test back on the
reader's path fails the rows on "damaged".

Say also what Extrude of the 2500 by 0.0000002 outline does on the tag and on the head. If
the tag builds a body and the head refuses, that is listed in the piece as it is (a sliver
thinner than the sketch's zero is not built); it is not a reason to build it.

## 2. The comparison is green over the model's whole crate

`SOLID_SKETCH_COMPARE=1 cargo test --release --offline --no-fail-fast -p solid-model`: 865
passed, 1 failed (the run you listed as not made).
`opening_quietly::a_stored_sketch_inside_its_tolerance_opens_unchanged_and_silent_at_every_version`
fails the open's equality at `comparison.rs:37`: 10.000000000004 against 10.000000000001,
compared **before** the settle; both paths then store exactly 10, and all 300 accepted cases
store identical data. N-251 ruled "for opens, equal bits" of what is **stored**. The check
compares what is stored: after the settle, the numbers the writer would write. It is not
loosened and not switched off for the case.

With it, three things the reviewer had to build privately, shipped as cells that fail with
the guard out (its `mutate.py`, `purpose.rs`, `pillow.rs` and `mutations.diff` show them):
the open's equality, "what an edit stored moves when opened again", and the edit bound. And
the comments say what the code does: the header of `comparison.rs` still claims identical
stored bits for edits; 1e-9 mm is called nanometres (it is a thousandth of one); the edit's
bound is twice the floor times the extent only when both outcomes reach the floor, and the
sum of the two allowances otherwise.

## 3. The record (the changelog's piece for the port)

Each is the reviewer's, with its evidence in the report:
- the hand-altered file's refusal, in the words the head says;
- the channel's Trim: the head's Trim succeeds and Line 1 goes (97 curves from 98); the
  "x = −9" description belongs to before the Trim;
- the removal rule is claimed for a table that holds its counterexample (the clevis, driver
  6−): the piece claims it for the cells that obey it and lists this one, as N-245 said;
- the equalities: the counts quoted cover 285 sketches; over all 950 tracked sketch files
  (1,983 sketches) the reviewer's table is the one to print;
- the first-save sentence joins three populations and its ceiling is passed (1.058e-7 mm in
  `near-support`): one sentence for each population, each with its own figure;
- **an improvement to say**: on the head, a 30 mm line at 37° and a tangent arc of radius 2 m
  or more takes a new length (30.5, 40) where the old solver refuses "the constraints cannot
  all hold". `arc1`'s "Still open" list in the changelog names that refusal as a known
  problem: when this branch merges `main` (below) the line is taken out there and said here;
- N-251's wording: the qualification of the edit's bound, and that a legacy read takes the
  engine's allowance without a check of its miss when it does not converge in no steps.

The reviewer's list of checks at a zero that `port1-zero-class-table.txt` does not have
(`revolve.rs:67,99,107`, `contact.rs:87,125,150`, `footprint.rs:97,247`, `copies.rs:43`,
`intersections.rs:5`, `trim.rs:113,148,400–437`) is for `zero1`, after the port: add them to
the table as rows not judged, and change none of them.

## 4. Merge `main`

`main` has moved since you took it (`git log --oneline port1..main`): the app's tests wait
for their workers' notices in place of polling (`testtime1`: `app/src/tests/worker_notice.rs`,
`tests::wait_for_file`, `refresh::tests::round`), and `seed1` is in. `git merge main`
conflicts in the changelog only (both sides' pieces are kept; yours stays last under
`## v0.34.4`). Neither has been built or run on the updated platform. A test that fails or
sits to the limit under the new wait there is a finding: its name and what it waited for,
and no repair by a sleep, a spin or a shorter deadline. More of `main` will follow before
your branch is read again (`closework1`, `smalls2`, `refgone2` are in review); you will be
told.

## Runs, on the merged head (four threads: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; one heavy run at a time)

- the table of item 1 and the engine's and model's tests around the reader;
- **the model's whole crate in the comparing mode** (about an hour and a half): 866 passed;
- the strict subset; `every_tracked_part_round_trips`;
- the whole suite once (`cargo test --release --offline`), which now holds `testtime1`'s
  wait and `seed1`'s tables on the updated platform; `tools/gate/volumes.sh`;
  `tools/gate/demos.sh`, all of them.
- Not the kernel's and the facade's tests: nothing under `vendor/` changes in this round
  (if something must, stop and say so first).

## Hand back

Your final message is the report, at most 400 words: item 1, the list of the reader's
checks that changed and the table's rows, what the three files do on the head, what Extrude
says on both programs, what fails with the rule-out; item 2, where the open is now compared,
the model's crate in the comparing mode, the three cells; item 3 in a line each; item 4, the
merge and anything the new wait showed on the updated platform; the runs with counts and
real/user/sys seconds; everything you did not run; the head; the tree clean and nothing of
yours running. If your one hand-back call is used, send it to "main" by SendMessage.
