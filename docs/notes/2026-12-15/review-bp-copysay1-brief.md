# Review BP: `copysay1`, every sentence about a copy names it as a pick's words do (brief for a Codex reviewer who wrote none of it), 2026-12-15

You are a reviewer on Solid, a CAD application in Rust on Makepad. An Opus engineer made
one maker for the name of a pattern's or a mirror's copy and moved every sentence about a
copy onto it, on branch `copysay1`. By the owner's rule (decision N-101) a repair is read
and run by an engineer who did not write it before it merges, and **a review is clean
when it confirms no loss of work and no wrong part or number**; for a branch about words,
"wrong" is a sentence on the window that is false or that names a copy by a number
nobody can count on the part or find on the window, or something left out with nothing
that says where it is. You judge the branch, not the whole program (N-322): a fault that
is the same on `main` is listed, not held against it.

## Read first

1. The rules of the house, appended below the line at the end of this brief. All of them
   bind you: the app only hidden and ended with `quit`; no bare short word as a command;
   every text on the window read whole with `json=1`.
2. `/Users/edwardtan/git/solid-new/AGENTS.md` (who does what; "Done means"; "Checking the
   running app").
3. In `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`: **N-367** (the law: a number in
   the words for a pick is one the window shows under the same name, or one a person
   would count on the part; and its construction), N-375, **N-380** (the sixth read of the
   branch before this one, whose two limits are this branch), N-359, **N-395** (what came
   back), and N-386 and N-389 (an expectation the program computes agrees with the
   program).
4. In `/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/`: `copysay1-brief.md` (what
   was asked: four pieces), `copysay1-handback-opus.md` (what came back), and
   `review-be-loftnames1-sixth-read-report.md` (the faults as they were measured: four
   drawings, a Remove Feature case, nine spellings the old guard let pass).

## Where

    /Users/edwardtan/git/solid-new/.worktrees/new/trialA     branch `copysay1`, head `2a3f46d8`
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/

The branch merged `main` at `2289fadd`; its own change is `git diff main...HEAD` (29
files: `crates/engine`, `crates/model`, `app`, the changelog; nothing under `vendor/`:
check). `main` has since gained the toolbars that wrap, in `app/` only. You commit
nothing and leave `git status --short` empty. Every cargo command and both gate scripts
run with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, and anything longer than a
minute as a task you can stop and wait for. Take nothing out in that tree while a run
builds or runs there: use a private archive of the head with its own target folder
(`git archive`), which is also how to build `main` (`2289fadd`) as a control.

## What to do

**1. Replay the known faults** on hidden windows of this build, every sentence read
whole from the bar, the row's caption and Properties: the sixth read's four drawings (a
Hole in a Linear Pattern of 2 by 2 and of 3 by 3 with copies 0.0001 mm apart; a Hole on
two sketch points in a pattern; a Hole on points 1, 4 and 5) and its Remove Feature case
(a Chamfer's edge on a copy, the pattern deleted alone), each with Undo, Redo, and a
save and reopen. Then the same Remove Feature for a Mirror, and for a Fillet.

**2. Take each of the four pieces out alone** (the one maker; the kept words of a
removed repeat; the guard's rule; the list closed by the macro) and see its table fail on
content, not on a panic. Report the failing cells beside the engineer's counts (18 of
57; 16 of 28; the guard's three tests; the size assertion).

**3. Read the tables** (`app/src/patterns/tests/copysay.rs`, 57 cells over 19
arrangements; `crates/model/tests/copysay.rs`, 28; `crates/model/tests/copywords.rs`,
2,436; the guard `app/src/tests/copy_words.rs`). Are the expected sentences written by
hand, or made by the maker under test? Are the documents made by the tools or built
behind them? The brief asked for every kind of repeat by every notice the program can
say about a copy (left out as too close, as coinciding, as off the part; a Hole's point;
the row's caption; Properties): which of those cells exist, and which do not? What do
the 2,436 cells assert, each: a sentence, or only that something was said?

**4. One step to the side.** Yours to choose; these are where I would look.
- *A sentence about a copy the maker does not make.* Read the three crates for a number
  that comes from a slot, an index or a position and reaches a sentence by another road
  than `RepeatKind::place`: beside another word than the guard's (instance, entry,
  position, item, an ordinal), through `write!`, `push_str`, a constant, a helper that
  returns the word, a plural. Then try to pass the guard on purpose with spellings
  beyond the nine. The engineer took `:` out of the guard's joining characters for one
  false alarm: does "copy: {n}" now pass?
- *Every kind of repeat, on windows:* a Linear Pattern in one direction and in two, on
  an edge and on a cylinder's axis; a Circular Pattern; a Mirror; a pattern of a
  mirrored feature and a mirror of a patterned one (the nested name: "At the mirrored
  copy, Hole 1 at Point 2 in copy 3 of Linear Pattern 1": is each part of it one a
  person can find?); a pattern that has lost its second direction (N-359); a body
  repeated whole and a feature repeated. For each: the number said, counted on the part
  and looked up in the pattern's panel.
- *"The seed position".* `main` said it of a Mirror's original only; the one maker says
  it of slot 0 of every kind, and one engine test's expectation was changed for it
  ("Copy 1 does not land" became "The seed position does not land";
  `crates/engine/tests/finish.rs`, commit `2a3f46d8`). Can a document made with the
  tools put that sentence, or any sentence with those words, on the window? If it can:
  the pattern's panel counts the original as copy 1, so is "the seed position" a name a
  person would find? Say what the window says and where.
- *A repeat removed alone (piece 2).* `Document::face_words` now answers nothing when
  any repeat of a slot is gone, and `saved_pick` reads that as the owner removed. So:
  does anything that built on `main` after a pattern or a mirror was removed alone now
  fail, or anything that failed now build: a Fillet or a Chamfer on the original's own
  edge, a Sketch on Face, a Hole, a Shell, a Draft or a Measure on a face that is still
  there? (That would be a wrong part, not a wrong word.) The pattern renamed before it
  is removed; an inner pattern of two removed; removed with what depends on it; Undo
  after it and an edit after that. The changelog says Properties shows the saved words
  without "(owner removed)": is that all that is left open?
- *The file.* The brief forbade a change to the format. `Repeat` gained a name and the
  node tags gained `instance_kinds`: is anything of that written? Make the same part by
  the same steps on this build and on `main`'s and compare the saved files; open each
  build's file on the other. A file saved by `main` with old words ("copy 202") keeps
  them as saved: see it.
- *A long or odd name:* a pattern renamed to words that look like a copy's name, and a
  name long enough to push the bar's sentence into Properties: is the pointer true?

**5. Runs** (command, passed, failed, ignored, seconds for each):
- `cargo build --release --offline -p solid -p solid-remote-client`
- the tables and the guard: `cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: tests::copy_words::`
  and `cargo test --release --offline -p solid-model --test copysay --test copywords`
- the engine's whole crate: `cargo test --release --offline -p solid-engine --no-fail-fast`
- the guards that read the sources:
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- by `tools/gate/demos.sh <those>`, the demos whose steps make a pattern or a mirror
  (find them; the engineer says no demo's text changed: `git diff main...HEAD -- demos`).
**Not yours:** the app's whole crate, the volumes and the whole demos gate (the
architect runs them on another machine, on this head merged with `main`), and the
model's whole crate (the engineer's run of 5,482 s stands: 912 passed, 0 failed, 4
ignored at `0da30e3c`; see with `git diff 0da30e3c HEAD --stat` that only one engine
test file changed after it, and say so).

## The report

Write it to `report.md` in your folder, and make your last message the report in full.
**Its first line is "Clean by N-101" or "Not clean"**, and if not clean, by which class:
a copy named by a number nobody can count, a false sentence, a wrong part, a changed
file, or another (decision N-284). Then: each replay with the words you read; each
take-out with its failing cells; the tables as you read them; each step to the side with
what you did and saw, findings numbered with the exact steps, the words on the window
and the file, and whether `main` does the same; each run; **every probe you did not
run**; and the end state: the tree clean, every hidden window you started ended with
`quit` and seen gone, nothing of yours running. The owner has a window of the app open
and other agents have hidden ones (a reviewer is working in another worktree now):
touch only what you started.
