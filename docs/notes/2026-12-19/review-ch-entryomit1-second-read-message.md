# Review CH, second read: entryomit1 round 3 (`e403bc58`), on its trial with today's `main` (`f8af345b`) (message to the Opus reviewer), 2026-12-19 (decision N-546)

Your first read ("Not clean": a sketch no feature uses, whose followed
edge a built feature really removed, says it waits for a failed Fillet
above; findings 1a, 1b and 2) went back as one ruling and one round.
The round is in. **This read is of a new trial:**

    trial/entryomit1-main2 = f8af345b
      parents: main f9182407, entryomit1 e403bc58

Take it into a new private copy
(`git -C /Users/edwardtan/git/solid-new archive f8af345b | tar -x -C <folder>`)
and `main` the same way (`git archive f9182407`). Your folder is the
one you had; this read's report is `report2.md` there and your last
message, the same text. The engineer's worktree
(`.worktrees/new/trialD`) is read-only to you.

**The trial is mine, and it is not a plain merge.** `main` has moved a
long way since the branch left it (78 files under `app/src`). One
conflict, the changelog, resolved by hand: `main`'s text, then the
branch's entry, and one Still open list with `main`'s bullets and the
branch's. Three files were changed on both sides and merged by git:
`app/src/combine.rs` (`main` +3 −2, the branch +28 −4),
`app/src/replies.rs` (`main` +4 −4, the branch +13 −3) and
`app/src/editor_entry/tests.rs` (`main` +5 −5, the branch +1). Read
each where the two sides meet. If the trial does not build, stop and
say so: that is the first thing to know.

## What happened since your read

Read these rows of `docs/DECISIONS.md` in the main checkout before
anything: **N-524, N-533, N-534, N-546.** And in
`docs/notes/2026-12-19/`: `entryomit1-round3-message.md`; the
engineer's three reports (`entryomit1-round3-report-agy.md`,
`entryomit1-round3-report2-agy.md`,
`entryomit1-round3-final-report-agy.md`); in
`entryomit1-round3-evidence/` the route table (`round3_routes.tsv`,
114 cells), `main`'s six rolled-back cells (`round3_main_rb.tsv`), the
windows before and after, and the take-out logs.

**Law V (h), N-524:** what a sketch waits for is answered in one
place, the model's (`Document::failed_support_in`,
`crates/model/src/document/history.rs:75`), from a history's answer;
the app keeps no walk of its own (`app/src/combine.rs:272`,
`failed_input`, asks it); so a sketch no feature uses reads what it
reads when one does.

## Decided, not a finding by itself (N-533, N-534)

A sketch that follows a stock which is rolled back. `main` walks with
an empty set of rolled-back rows at rest and with the real one in Edit
Sketch (`crates/model/src/document/attachment.rs`, `app/src/combine.rs`),
so such a sketch can read at rest what it does not read in Edit
Sketch, and a feature of another part reads the stock as if nothing
were rolled back. That is `main`'s, queued as `rollwalk1`, and on the
changelog's still-open list. The route table holds its six cells with
marks: three `as main`, one `right by hand`, two `as with nothing
rolled back (rollwalk1)`. Report what you see there under "`main` has
it too". **It is a finding only if** a rolled-back cell reads worse
than its mark, or a cell with nothing rolled back is wrong.

## What I ask of this read

1. **Your three findings by your own steps,** in hidden windows of the
   trial and of `main`: 1a and 1b read "is gone" with the Delete
   advice; 2 reads "waits for Intersect 1". Your 120 random orders:
   none wrong.
2. **Each repair put back, alone, and restored:** (h) out (the app's
   own walk back in `failed_input`): the three named tests red;
   `pending_failure` out: the two `orders` tests red. Panic lines.
3. **One step to the side.**
   - *The readers, from the code.* List every place on the trial that
     decides what a sketch says it waits for, or whether its edge is
     gone. Each asks the model's one helper, or it is a finding.
   - *Free and used, on routes of your own* (not the engineer's 54
     pairs): a sketch that follows two edges of different stocks; one
     that follows an edge of another part; a Shell, a Draft and a Hole
     as the failing feature; two failing features above, the lower one
     left out. The free sketch and the used one read the same, and
     both read what a hand reading of the history gives.
   - *`pending_failure`.* It stands in for a support that has no
     history row yet. Find the case where it is stale: the support
     fails, the sketch waits, then the support is repaired and builds.
     Does the sketch stop waiting, in every order the worker's answers
     can arrive in? And the reverse.
   - *Undo and Redo* across a failure made and repaired; Save and a
     cold open in each state: the same sentences.
   - *Where today's `main` meets the branch:* Sketch on Face and the
     bar's notices have changed on `main` since your read. One flow of
     each in a window of the trial, beside a failed row.
4. **The changelog against the build:** the branch's entry and its
   still-open bullet, each sentence tried.
5. **Runs you owe** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
   release, offline, one cargo run at a time): the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   `cargo test --release --offline -p solid -- editor_entry::`;
   `cargo test --release --offline -p solid -- refresh::`; the model's
   whole crate (`--no-fail-fast`; the branch adds a test file there;
   about an hour and three quarters at four threads: start it early in
   the background and do the window work beside it).
   **Not yours:** the engine's and the app's whole crates, the volumes
   and all demos run on another machine on this same commit.

## Rules

As in your brief, unchanged: the worktree read-only; the app only
hidden with private folders and ended with `quit`, never `kill` or
`pkill`; `solid` has no `--help`; never Open, Import STEP, Save As,
Export STL or Export STEP, never Save without a path; no wait without
a bound; a kept part is `.solid.unchecked` unless opened on `main`;
`git apply` or `/usr/bin/patch`, never the bare `patch`.

## The report

First line `Clean` or `Not clean — …` (N-101). **Here a finding is a
sketch that says its edge is gone when it is there, or waits when the
edge is gone; a free sketch that reads otherwise than the used one
with nothing rolled back; a feature that builds on `main` and fails on
the trial.** Then: the replay; the take-outs with their panic lines;
the readers you listed; your routes with counts; the changelog;
"`main` has it too", apart; the runs with exit, passed, failed,
ignored and seconds; times from `date`; every probe you did not run.

**The timebox (N-524):** round 3 was the last on this class. If you
find a free sketch reading otherwise than a used one again, say so
plainly: the work goes to a fresh engineer, briefed from your report.
