# copysay1: every sentence about a copy names it as a pick's words do (brief, 2026-12-15)

To start when a place is free, after `loftnames1` is on `main`. For the Opus engineer of
`loftnames1`'s sixth round, who made `RepeatKind`, or a fresh one briefed from this file.

## Where

    worktree   /Users/edwardtan/git/solid-new/.worktrees/new/trialA     branch `copysay1`, cut from `main` once `loftnames1` is merged
    folder     /private/tmp/claude-501/s/283008210176/scratchpad/copysay1/

Read `AGENTS.md`, then in `docs/DECISIONS.md`: **N-367** (the law and its construction),
N-375 (round 6 as it merged), **N-380** (the sixth read: clean, with two limits that
are this brief's), N-359 and N-322. The sixth read is
`docs/notes/2026-12-15/review-be-loftnames1-sixth-read-report.md`. The rules for every
worker are in `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`: read
them first; they bind you.

## The law

N-367: **a number in the words for a pick is one the window shows under the same name,
or one a person would count on the part.** `loftnames1` made it true of a pick's words,
by construction: `Kind::repeat_kind` alone makes a `RepeatKind`, and `instance_words`
(`crates/engine/src/pick_words.rs`) is one match with no default arm. This piece makes
it true of **every sentence the program says about a copy**.

## What is wrong today (each measured by review BE, on `main` too)

1. **A Hole's and a pattern's own notices count by the place in a list.** Two makers
   outside the one match: `crates/engine/src/bindings.rs` (about lines 1609 and 1674 to
   1676: "Hole copy {}", "point {position}", "point {p} of copy {position}",
   "copy {position}") and `App::copy_words` in `app/src/patterns.rs` (a match of its own
   over `Kind`). On a grid of 2 by 2 the copy in row 2, column 2 "is 0.0001 mm from copy
   201"; in 3 by 3 "from copy 401"; a Hole on two sketch points says "from point 1 of
   copy 201"; with points 1, 4 and 5, "The hole at Point 5 is 0.0001 mm from point 5",
   where the second is Point 4. The changelog's "Still open (Loft and Sweep names)"
   lists them.
2. **A pattern or a mirror removed alone** (Remove Feature), when a Fillet or Chamfer
   had its edge on one of its copies: the notice says the edge without the pattern
   ("edge at Box 1 top / Hole 1 at Point 4 wall is gone"), as if it had been on the
   original, which is still there.
3. **The guard is a tripwire for one spelling** (`app/src/tests/copy_words.rs`): it
   reads for `copy {`; the same number written as `copy #{}`, by a word and a number
   formatted apart, or by joining strings passed it in each of the three crates (the
   reviewer's nine variants are in its report, under "N-367 and the take-outs").
4. **The table's lists are written by hand** (`crates/model/tests/copywords.rs`: `KINDS`,
   `ROUTES`; `RepeatKind::ALL` is an array written by hand), and it reads two picks of
   the five.

## What to build

**(1) One maker for the name of an instance.** Every sentence that names a copy, a row
and column, or a sketch's point gets the name from the same match that makes a pick's
words, in the form the sentence needs (inside a pick's words; as the subject of a
sentence; inside a sentence), and a sketch's point by its id. The two makers above call
it and keep no number of their own. What a notice says about *which other copy* it is
too close to is named the same way (the copy in row 2, column 1; Point 4). A copy that
has no name a person would count is "a copy of …", as a pick's words already say.

**(2) A lost pick keeps its copy's name.** Measure first where the pattern's words are
lost when the pattern is removed (say it in the hand-back), then make the notice name
the pick as it was named while the pattern stood, with the pattern said to be removed,
in a person's words. **If this needs anything new stored in the file, stop and say what:
do not change the file's format.**

**(3) The guard reads for the word, not the spelling.** A literal that could name a copy
by a number, anywhere outside the one maker, fails it; the reviewer's nine variants are
the guard's own test (each caught, in each crate), and the allowlist stays checked both
ways.

**(4) The lists are closed by the compiler.** `RepeatKind::ALL` cannot fall behind the
enum (a variant added without it does not compile, or a test built from an exhaustive
match fails); the model's table takes its kinds and routes from the program's closed
lists and asserts its size; it reads the five picks of the first reads, not two, where
the stock has them.

**Not to build:** words saved in files by earlier versions stay as they were saved
("copy 202" from v0.34.4, as the changelog says); no change to which copies are left
out or why; nothing under `vendor/`.

## Done means

- **Red first:** the table of (1): every kind of repeat by every notice the program can
  say about a copy (left out as too close, as coinciding, as off the part; a Hole's
  point; the row's caption and its Properties), on real documents made by the tools,
  against sentences written by hand; and (2)'s cases for a pattern and a mirror, on a
  Fillet and a Chamfer. Say how many cells are red on `main`.
- Each of the four pieces taken out alone fails on content.
- On hidden windows: the reviewer's four drawings of 1 (2 by 2, 3 by 3, two points,
  points 1, 4 and 5) and its Remove Feature case, read from the bar and Properties
  whole (the node's `json=1` form), with Undo and Redo and a save and reopen.
- A demo's expectation changes only where this law changes the sentence it checks,
  text only, no step touched (decision N-381); list the demos' diff line by line.
- The changelog's piece under "v0.34.6 (in work, untagged)", and the lines this ends
  taken out of "Still open (Loft and Sweep names)".

## Runs, at your final head

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, as tasks you can stop, each
waited for before you hand back: the build; your tables; the engine's whole crate
(`cargo test --release --offline -p solid-engine`); the model's whole crate
(`cargo test --release --offline -p solid-model --no-fail-fast`: you add to its `tests/`,
decision N-130); `cargo test --release --offline -p solid -- patterns:: dimensions:: finish::`;
the source guards; `tools/gate/volumes.sh`; `tools/gate/demos.sh`.
**Not yours: the app's whole crate.** The architect runs it at your final head on
another machine (decisions N-342, N-377).

## Hand back

Your last message is the report, in full: the head and commits; the one maker and every
caller; where (2)'s words were lost and how they are kept; the guard's rule and its nine
cases; the lists; each table's size and red count on `main`; each take-out; the windows'
readings; the demos' diff; each run's command, passed, failed, ignored, seconds; what
you did not run; the tree clean, every hidden window ended with `quit` and seen gone,
nothing of yours running.
