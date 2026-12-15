# Review BI: `mainred1`, the repair of two red tests on `main` (brief for an Opus reviewer), 2026-12-14

You are a reviewer on Solid, a CAD application in Rust. You wrote none of this. You read
and run; you repair nothing and commit nothing. The house rules are in
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`: read them first, they
bind you (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` on every cargo command; release,
offline; a run of more than a minute is a task you can stop, never detached; no app
window is needed for this review, so start none; never type `patch`).

Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/reviewA`, on `trial/mainred1`
(`5de5838c`: `main` with the branch merged). The branch is two commits by a Codex
engineer, tests only: `f4ed1945` (`app/src/tests/seam.rs`, 25 lines) and `42531649`
(`app/src/refresh/tests/approx1/cells.txt`, two lines). Its brief is
`docs/notes/2026-12-14/mainred1-brief.md`, its hand-back
`docs/notes/2026-12-14/mainred1-handback-codex.md` (both in the main checkout,
`/Users/edwardtan/git/solid-new`), the ruling decision N-342 in `docs/DECISIONS.md`.
`git diff main...mainred1` shows all of it.

Anything you need to change to test (a put-back, a probe) you change in a copy
(`git archive HEAD | tar -x -C <a folder of yours under /private/tmp/claude-501/s/283008210176/scratchpad/reviewBI>`),
or in the worktree with the tree restored before the next run (`git status --short`
empty at the end).

## What to settle

**1. The guard (`seam.rs`).** The claim: a dot that directly follows a dot is no field
access, so the range in `&text[..ends.first()...]` (`app/src/refresh.rs:93`) is no longer
read as a pick name's `.ends`; and the guard has lost nothing.
- Run the guards; put the repair back out and see
  `tests::seam::the_window_asks_the_engine_for_pick_meaning` fail with
  `app/src/refresh.rs:93: .ends`.
- Try to get a real read of a pick name's field past the repaired guard that the guard
  of `main` catches: every way you can think of to write `.ends`, `.faces`,
  `.face_names`, `.description` followed by parsing, next to a range, a struct's rest,
  a line break, a comment between the dots. Say what you tried and what each gave. One
  that gets past is a finding.
- Is anything else in the app's sources now let through that was flagged before? (Run
  the guard of `main` and the repaired one over the tree and compare what each flags:
  the only difference should be that one line.)

**2. The record (`cells.txt`).** The claim: in the case "enclosure fillet at 35.5",
Fillet 1's picks in their order are Line 1/4, 1/2, 2/3, 3/4; all four tie (the two
70 mm faces, two 35.5 mm fillets need 71); by N-332's clause (a) (an edge that was
picked takes its own place in the order of the picks) the first pick, Line 1 / Line 4, is
named, on both routes. So the two recorded lines change from "Line 1 / Line 2" to
"Line 1 / Line 4" and that is right, not merely what the build says.
- Check it yourself from the case's document (`cases()` in
  `app/src/refresh/tests/approx1.rs`, and the fixture it reads) and the rule
  (`crates/engine/src/exact/finish_width.rs`, decisions N-324, N-332, N-337). Do not
  take the hand-back's list of picks on trust.
- One step to the side: with the same document and its picks in another order (in a
  copy, by a test or a probe of your own at the model's level), does the failure name
  the pick that is then first? If it names Line 1 / Line 4 whatever the order, the rule
  is not what decides here and that is a finding.
- Put the two old lines back: `refresh::tests::approx1::table_enclosure_fillet` fails as
  the brief says.

## Runs (count and seconds for each)

- The guards: `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid -- refresh::tests::approx1`
- Not asked: the app's whole crate (run on this tree today by two others, with exactly
  these two failures), the model's, the engine's, demos, volumes.

## The report

Your final message is the report, at most 300 words. **Its first line is "Clean by
N-101" or "Not clean" and which** (N-101: clean confirms no loss of work and no wrong
part or number; here, that the two tests are right to pass and nothing real is let
through). Then: what you settled on 1 and on 2, with the figures; the runs; the
put-backs; every probe you did not run; the tree clean and nothing of yours running.
