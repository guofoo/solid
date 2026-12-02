`fixes1` is merged into `main` as v0.30.1 and next at the gate. Thirty repairs from four
engineers on one branch, every test kept, two faults found that only the combination had
(the heading lookup that walked a circular reference for ever before Save could refuse it;
the JSON accessor): this is what I hoped the integration would be. Thank you.

The second pass. Two more fix branches are ready, and two more are being written.

## In your worktree

`git checkout -b fixes2 main` (`main` is at the commit after `240dabd`: your `fixes1`, with
the changelog's title set to v0.30.1).

## Merge, in this order

1. `fixnames` (the names engineer: the geometry review's findings 3 and 11, the by-hand
   faults in holes and in the words for faces; with it comes `repairs3`, "opening a file
   builds nothing"). Its author found 14 conflicts with `main` before your `fixes1` landed;
   their hand-back and conflict lists are in `DIR/handbacks/fixnames.md` and
   `fixnames-full.md`. They name the substantive overlaps: typed missing-pick errors, copy
   identity on stepped Hole cutters, feature or body mode on repeats, Measure's trims, and
   stable directions on single edge members (`fixview`'s work, now in `main`).
2. `fixreverse` (the v0.30 engineer: Depth is a size and Reverse Direction a side; a new cut
   starts with the switch off; file version 28). Hand-back in `DIR/handbacks/fixreverse.md`:
   it expects conflicts in the changelog and in the depth edit in `app/src/main.rs`, and
   says how to combine them.
3. If, when you have finished those two, either of these branches exists and its tip is
   newer than an hour: `fixshell` (the Shell engineer: a drafted cone shelled with the
   wrong wall; a sphere and a torus refused before they are tried) and `fixsketch` (the
   sketch engineer: Trim against a converted edge; a stale sketch state after Replace
   Reference; ring and row copies). Check with `git log -1 --format=%cd fixshell` and look
   for a hand-back file `DIR/handbacks/fixshell.md` or `fixsketch.md`: merge a branch only
   if its hand-back file is there, because that is how I tell you it is finished. If it is
   not there, leave it for a third pass.

The rule is the same: no test of either side deleted, weakened or ignored; two repairs that
cannot both hold come back to me. Three decisions rule on what these branches touch: N-065
(a hole's X and Y), N-066 (a part's density), N-067 (what a name means on a copy).

## Then

- File versions in landing order: 27 is v0.28's (a part's name); 28 is `fixreverse`'s. If
  another branch needs one, it takes the next.
- One changelog entry at the top, `## v0.30.2: the repairs for the reviews, second part
  (2026-12-02)`, in the form of your v0.30.1 entry: grouped by what a person would notice.
- On a release build of `fixes2`: every `demos/*.sh` once, `cargo test --release --offline
  --no-fail-fast`, and the model suite once more with `SOLID_SKETCH_COMPARE=1` (it runs the
  old sketch solver beside the new one on every solve; say how long it takes).
  `CARGO_BUILD_JOBS=4`.
- Hand back in your last message and in `DIR/report-fixes2.md`, **leading with "Can this be
  merged: Yes" or "No"**, in the form of your last one.

The environment rules are the ones you were given. Commit on `fixes2` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixdoc
