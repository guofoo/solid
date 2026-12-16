# Review BM, third read of toolwrap1 (message to the same Codex reviewer), 2026-12-15

Your second read found the claim false at three places, and decision **N-383** restated
it in four parts, (a) to (d). Round 4 is built. Read first, in the main checkout
(`/Users/edwardtan/git/solid-new`): N-383 in `docs/DECISIONS.md`, and the hand-back,
`docs/notes/2026-12-15/toolwrap1-round4-handback-opus.md`.

**The branch:** `toolwrap1` at **`aa559682`**, in
`/Users/edwardtan/git/solid-new/.worktrees/new/trialB`: the engineer's `a66a470a` with
`main` merged in by the architect (the names of a Loft's sides; no conflict, the
changelog alone touched by both). Read-only as before: you change no file of the branch
and commit nothing; take-outs in a private copy with a target of its own, or applied and
put back with the tree seen clean. Your folder is the one you had; this read under
`third/`, the report appended as `report3.md`.

## This read is on (a) to (d) alone, and it is the last

The first line of your last message is **"Clean by N-101"** or **"Not clean"** with the
class (decision N-284). A review judges its branch (N-322). **N-383's timebox:** this is
the third attempt at one claim. If you find the changelog's first paragraph false again,
there is no fourth round: say exactly which words are false and what the table does
measure, and the sentence is cut to that. So for every fault, give the smallest true
sentence.

1. **(a) The figure, 483.** From the layout (`app/src/layout.rs`: Objects 230, a line,
   the view, a line, Properties 250) and from a hidden window: the view not drawn at
   482, drawn at 483. Then the claim at 483 and at a spread of widths above it, by
   every set of bars that can stand together, on real windows read with `json=1`: every
   control whole, none over another, each pressed.
2. **(b) The stacks come from the layout.** The test
   `every_child_of_the_column_above_the_view_is_a_bar_of_the_table`: add a bar to the
   column in a private copy (and a child to the "line" it excuses) and see it fail; take
   a bar of the table out of the column. Is there a thing above the view that is not a
   child of that column (a popup, a menu, an overlay) and can cover a control?
3. **(c) Your three findings, each at the named content.**
   - The three-answer Delete question from the bushing (Cut 1), Section on and off: the
     answers whole and pressed from 483; your figures 315 and 304 against the
     engineer's.
   - The recovery offer for `machined-cover-plate-revision-two.solid` above every set:
     whole from 483; Section's chooser reachable.
   - Recent with ten rows, alone and under the offer: its own rows whole and pressed at
     483; **what it pushes off, measured by you**, against the changelog's figures (the
     view up to 514 and 555 alone; under the offer the view in 17 of 20 sets up to 579,
     the Delete answers to 501, Cancel Mirror to 491, Flip to 497, On Face to 515); that
     closing Recent brings each back; and **what `main`'s window shows at the same
     width and state** for each thing pushed off (whole, cut at the side, or gone): the
     changelog must not call new what is old, nor leave out what is new.
   - The probe the engineer did not run: with a strip up, the other controls pressed,
     not only measured, at 483 and at two widths above the last push-off.
4. **(d) The hold.** Your replay in both orders; left down, right down, left pressed
   again, left up (rows stay), right up (rows go); and the changelog's sentence on a
   release the window never sees, on a window.
5. **The changelog, word by word against the build:** the first paragraph, the hold's
   paragraph and the four "Still open" items as the hand-back quotes them. Every figure
   in them is one you measured or one the table prints.
6. **Nothing moved at 1320 and above** (the frame of `main` the table holds), and five
   demos of your choice.
7. **The take-outs:** the figure lowered by 20; `recovery_offer` out of the strips; the
   repeated press put back. Each fails on content.

## Runs (four threads, offline, release)

The build; the guards with the table
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: tests::toolbar_wrap::`);
`cargo test --release --offline -p solid -- working_files:: delete_question::`.
**Not yours:** the app's whole crate, the volumes and all the demos (they run at
`aa559682` on another machine).

## The app

The binary has no `--help`; `solid --help`, `solid` alone or an unknown flag opens a real
window on the owner's screen. Start it only hidden (`MAKEPAD_HIDE_WINDOWS=1`) with
`--remote`, a file path and private `SOLID_DATA_DIR`/`SOLID_LOCK_DIR`; end it with the
remote client's `quit`, never `kill`; never Open, Import STEP, Save As, Export STL or
Export STEP on a window (the recovery offer and Recent are reached by the working
files in your private data folder, as before). `patch` and many short words are aliases
in this shell: `git apply` or `/usr/bin/patch`, full paths for `/bin/cp` and `/bin/mv`.

## Report

`report3.md` in your folder, and your last message in full: each probe with its steps
and what was read; each figure of the changelog beside yours; each take-out; each run's
command, passed, failed, ignored, seconds; every probe you did not run; how many hidden
windows, each ended with `quit` and seen gone; the tree clean, nothing of yours running.
