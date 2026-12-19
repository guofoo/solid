# entryomit1, stage 1: which left-out features should make Edit Sketch check its edges again (a measurement and a proposal; no source changed), 2026-12-18

You are an engineer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its authors' context. Stage 1 is a
measurement and a proposal. **You change no source file and commit nothing.**
You start no window: the application is not run at all in this job.

## Where

- Worktree (yours): `/Users/edwardtan/git/solid-new/.worktrees/new/trialD`,
  branch `entryomit1`, at `main`. Build and run tests there.
- The main checkout `/Users/edwardtan/git/solid-new` is read only for you.
- Your report folder (probes, tables, `progress.md`, `report.md`):
  `/private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/`.
  It is part of your workspace. **Write nowhere else outside the worktree.**

## What is known

Edit Sketch on a sketch that follows edges of the part opens once those
edges are checked (`app/src/editor_entry.rs`, its tests under
`app/src/editor_entry/tests/`). The check is a "nested" build job. Law P (b)
(decisions N-429, N-452 in `docs/DECISIONS.md` of the main checkout): **the
opening asks again only for what the followed edges were made from: their
stock, and the features left out of that stock's own history.**

Review BW found the build wider than the law
(`docs/notes/2026-12-18/review-bw-gatefew1-report.md` in the main checkout,
"Finding 1"; its private test is `review-bw-evidence/bw.rs`, its output
`review-bw-evidence/run-bw.txt`, the window logs `jobwin.out`,
`jobwin2.out`): a Box with a Fillet that fails, on a body no followed edge
is made from; the file is opened, the part settles, Edit Sketch is pressed:
one nested job and "Checking support edges for Sketch 3" before the sketch
opens, where nothing needed checking. What is saved is right; it is a wait.

The cause as read: `entry_projection_changed` (`app/src/combine.rs:862`)
compares the followed stocks' `SketchSource`s; their equality counts the
omitted features (`crates/engine/src/face_plane.rs`); that key is the whole
document's omitted set (`Sources::with_omissions`,
`crates/model/src/document/attachment.rs:25`); a recovery changes it
without changing the document's revision, so the planner has sent nothing
and the opening does.

**The two directions are not equal.** Too wide is a wait. Too narrow is a
wrong part: review BW's "narrow" take-out
(`review-bw-evidence/out-narrow.diff`, `out-narrow.txt`) saves −4.9999 and
1,620 mm³ where 22.5 and 3,600 are right. Whatever is proposed keeps that
take-out red.

## Measure

1. **The finding as a cell.** Run review BW's private test (`bw.rs`: put it
   where its header says, run it, take it out again) and show its three
   rows on `main`: UnrelatedFails (0 root, 1 nested), UnrelatedHolds (0, 0),
   ChainFails (0, 1).
2. **Which omissions bear on a stock: a table generated from the code.**
   List, from the model's own code, every route by which one feature's
   result reaches another's (a source body, a tool body of a Combine or a
   Cut, a Mirror's or a pattern's source, a sketch on a face, a followed
   edge, an Up to Face end, a plane made from a face, and whatever else the
   code has: the list is the code's, not this sentence's). For each route,
   one document in which a feature fails and is left out **on** the followed
   stock's history by that route, and one in which it fails **off** it.
   For each document, by two ways in (the toolbar; a double click on the
   row): the jobs sent at the opening on `main`; whether the followed edges
   are in fact different with and without the omission (compare the
   projected edges' geometry, to a tolerance you state); and so whether a
   job was needed. Count: needed and sent, needed and not sent (**a wrong
   part: stop and report at once if any**), not needed and sent (the
   finding), not needed and not sent.
3. **Two repairs, measured, not built:**
   - **(A) the key is narrowed**: a stock's omitted set is the document's
     set cut down to the stock's own history. Where it would be made, what
     else reads a `SketchSource`'s equality or its omitted ids (list every
     reader in `crates/` and `app/`), and which rows of table 2 would then
     be "needed and not sent" if a route were forgotten.
   - **(B) the job is moved**: when a recovery changes the omitted set
     without changing the revision, the planner sends the nested jobs then,
     as it does after a change of revision, so the opening finds the
     submitted recipe current. Where that would be, how many jobs a
     recovery then sends in each document of table 2, what the bar shows
     meanwhile, and what happens when Edit Sketch is pressed before the
     answer.
   For each: the rows of table 2 it turns from "not needed and sent" into
   "not sent", the rows it leaves, and what could make it too narrow.
4. **Two tests that are owed** (say where each would live and what its
   cell is; do not write them into the tree):
   - no test holds the filter of followed owners in
     `entry_projection_changed`: review BW took it out and the 42 cells of
     `jobs_at_opening` (`app/src/editor_entry/tests/jobs.rs`) stayed green
     (`review-bw-evidence/out-nofilter.diff`). Which document and which
     earlier submission make a cell that goes red without the filter?
   - the judge in `app/src/refresh/tests/bar_fit.rs` says "lost the
     beginning of the reply" for a correct bar when the reply has no space
     (one long word, also in a script without spaces). What rule would
     judge the beginning without splitting on a space?

## Propose

Which of (A) or (B), or neither, and why, by the counts; the table that
would hold it (generated from the routes of 2, with the narrow take-out);
what it leaves open. If table 2 shows a row "needed and not sent" on
`main`, that row comes first and nothing else matters until it is reported.

## Rules of the road

- `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo
  command; offline; release (`cargo test --release --offline -p solid -- <filter>`).
  The tests of the entry are long (`jobs_at_opening` alone is about ten
  minutes here): filter narrowly and run one at a time.
- **Do not start the application.** The `solid` binary has no `--help`:
  `solid --help`, a bare `solid` or an unknown flag opens a real window on
  the owner's screen. The entry's tests use a widget tree without a window;
  that is all this job needs.
- A probe is a file in your report folder, or a test you add in the
  worktree and take out again: `git status --short` is empty when you
  finish.
- **Keep your state on disk**: `progress.md` in your report folder (done,
  measured with figures, next), brought up to date after every step; each
  table as a `.tsv` there the moment it exists.
- **Do not end your turn while a command of yours is still running.** Run
  a long command in the foreground, or wait for it, and report only when
  you have its output.
- If a write is refused, do not retry it: say which path it was and go on.
- This shell has many aliases: no short bare words as commands. Use
  `git apply` or `/usr/bin/patch` (never a bare `patch`), `/bin/cp`,
  `/bin/mv`, `/bin/rm`, `/bin/mkdir`, `/bin/cat`; search with `git grep`.
- Stop and report rather than decide if the comparison is wrong in the
  narrow direction anywhere on `main`.

## Hand back (`report.md` in your report folder, and your last message)

First line: "Measured:" and the four counts of table 2. Then: the three
rows of 1; the routes as the code lists them; table 2 (also as a `.tsv`);
(A) and (B) with their figures; the two owed tests; the proposal; every
probe you did not run; `git status --short` (empty). Times from `date`.
