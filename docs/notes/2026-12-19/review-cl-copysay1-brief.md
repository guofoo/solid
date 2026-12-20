# Review CL of copysay1 after the cut (`c3310ae7`), on its trial with today's `main` (`910fc748`): the brief, 2026-12-19 (decision N-545)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its author's context. The
engineer was of another kind, and so was the reviewer of the seven
reads before yours: you are fresh on purpose. Read the common rules
first: `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

Your folder is named in the lines above this brief (make it). Your last
message is the report and its only copy.

## What the branch is now

`copysay1` set out to name a copy in every sentence the app says about
it. After seven reads it was cut back (N-520, corrected in N-532) to
one thing: **the notices of a Hole row name each copy as the selection
does** (row and column, the mirrored copy, the point, nested repeats).
Everything else it had added is taken out. It touches `app/src` (8
files), `crates/engine` (15), `crates/model` (17) and the changelog.
Nothing under `vendor/`.

**The rule the cut is held to:** outside a Hole row's notices the
branch says, stores and writes what `main` does, byte for byte.

**You read the trial, not the branch's head:**

    trial/copysay1-main4 = 910fc748
      parents: main c4a55ca1, copysay1 c3310ae7

No conflict; `main` gained notes only since the branch took it in.
Take the trial into a private copy
(`git -C /Users/edwardtan/git/solid-new archive 910fc748 | tar -x -C <folder>`)
and `main` the same way (`git archive c4a55ca1`). The engineer's
worktree (`.worktrees/new/trialA`) is read-only to you.

## Read first

In `/Users/edwardtan/git/solid-new` (never edited):

- `docs/DECISIONS.md`, rows **N-512, N-520, N-532, N-545.** N-532
  corrects N-520's list: `removed_owners`, `remember_removed_names` and
  "(removed)" after a removed owner are `main`'s and stay exactly as on
  `main`.
- In `docs/notes/2026-12-19/`: the seventh read
  (`review-bp-copysay1-report7.md`, evidence in
  `review-bp-evidence-seventh/`); the cut's message and the answer to
  the engineer's question (`copysay1-cut-message.md`,
  `copysay1-cut-answer-message.md`); the engineer's report
  (`copysay1-cut-report-codex.md`) and, in `copysay1-cut-evidence/`,
  its table (`cut_table.tsv`, 279 documents by eleven readings), the 21
  changed notices (`notices.tsv`), the inputs, the take-out and
  **`final-source.diff`, everything the trial's code still differs from
  `main` by.**

**Nobody has seen the cut in a window.** The engineer worked with its
sandbox on (N-531) and read the app's texts from the widget tree in a
test binary. So this read begins in hidden windows.

## What I ask of this read

1. **The seventh read's finding, by its steps, in windows of the trial
   and of `main`.** A mirrored Hole, a Chamfer on the copy's upper rim,
   the Mirror removed alone, the Hole made to fail: the bar and
   Properties say on the trial exactly what they say on `main`, from
   above and from below, across Undo, Redo and a cold open.
2. **The rule, on documents of your own** (not the engineer's 279):
   the same steps in a window of `main` and a window of the trial; the
   saved files compared byte for byte, and what is said (the heading,
   the bar, Properties, a failed row's detail and reason, the warning
   for an unknown field, the picked-edge line) compared as text.
   Among them: each kind of repeat removed alone; a finish's Edges
   finished with an edge kept from before; a rename of a repeat and of
   the repeated row; Undo and Redo; a file that carries the old
   `removed_repeats` key (both builds warn of one unrecognised field
   and write the same bytes).
3. **The notices that stay.** For each kind in `notices.tsv` and for
   arrangements of your own (a grid with one copy off the part, a
   circular Pattern, a Pattern of a Mirror and a Mirror of a Pattern,
   one Hole at several points under a Pattern, a count above nine, a
   repeat renamed after the Hole was made): the notice names the copy
   that is in fact off the part or cuts nothing, by a hand check of
   where each copy lands; and its words are the words the selection
   shows when that copy's face is picked in the window.
4. **`final-source.diff`, read whole.** Everything in it serves a Hole
   row's notice, or is a test. A call of a description maker that
   `main` does not make, a stored word that `main` does not store, or a
   changed sentence outside a Hole notice is a finding.
5. **The take-outs:** the engineer's (the circular notice put back to
   `main`'s: the notice test red, with its panic line); and one of
   yours the other way: put a difference from `main` into a sentence
   outside the Hole notices and say which of the branch's tests goes
   red. If none does, say so: then nothing on the branch holds the rule.
6. **The tests.** Every test name on `main` is on the trial (count
   them yourself). The six tests the cut removed were the branch's own
   and tested what was cut: check each against the report's reason.
7. **The changelog against the build:** each sentence of the branch's
   entry, tried; it restores `main`'s limitation about a missing copy.
8. **Runs you owe** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
   release, offline, one cargo run at a time, in your private copy):
   the engine's whole crate and the model's whole crate
   (`--no-fail-fast`; the model's takes about an hour and a half at
   four threads: start it early in the background and do the window
   work beside it); the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   `cargo test --release --offline -p solid -- patterns:: finish:: tree_menu::`;
   `tools/gate/demos.sh demos/v0.11.sh demos/v0.16.sh demos/v0.20.sh demos/v0.31.sh`
   (the four scripts that read a Hole notice).
   **Not yours:** the app's whole crate, the volumes and all demos run
   on another machine on this same commit.

## Decided, not a finding by itself

- `main`'s own limits, which the cut restores on purpose: a sentence
  about a copy whose repeat was removed uses the stored words; Edges,
  finished with an edge kept from before, writes that edge's stored
  description again (`edgesrewrite1`, queued); a mirrored copy's side
  can be named from the wrong side by the maker `main` uses
  (`mirrorside1`, queued). Report them under "`main` has it too" if you
  meet them, with the cell.

## Rules

The worktree is read-only to you: changed sources live in private copies
under your folder, and you commit nothing. The app is started only
hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended with the remote
client's `quit`; never `kill` or `pkill` in any form, signal 0 included.
The `solid` binary has no `--help`: `solid --help`, `solid` alone or an
unknown flag opens a real window on the owner's screen. Never Open,
Import STEP, Save As, Export STL or Export STEP on a window, and never
Save a document without a path. No wait on a file or a process without
a bound and an end you can reach. A part you keep is named
`.solid.unchecked` unless you opened it on `main`. `patch` in this
shell is an alias that fetches from the network: use `git apply` or
`/usr/bin/patch`.

If a probe cannot be made without changing the worktree, or a build of
`main` or of the trial does not start, stop and say what you had.

## The report

Your last message (and `report.md` in your folder, the same text).
First line `Clean` or `Not clean — …`. A review is clean when it
confirms no loss of work and no wrong part or number (N-101). **Here a
finding is: outside a Hole row's notices, anything said, stored or
written that differs from `main`; a Hole notice that names the wrong
copy or is false; a lost pick, a changed body, a wrong number.** Then:
the replay; your paired documents with counts; the notices; the diff;
the take-outs with their panic lines; the tests; the changelog;
"`main` has it too", apart; the runs with exit, passed, failed,
ignored and seconds; times from `date`; every probe you did not run.

**The timebox (N-520):** the cut was the last work on this subject. If
you find a fault, say plainly which kind it is: a difference from
`main` outside the notices (the cut is not whole), or a notice that is
false (the one thing kept is wrong). I decide from that whether the
branch goes in at all.
