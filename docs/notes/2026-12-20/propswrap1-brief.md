# `propswrap1`: every line Properties writes is shown whole (brief to an engineer, 2026-12-20, decisions N-650, N-653)

You are an engineer on a Rust CAD application (`solid`, on Makepad). You work alone in your
own git worktree, on the branch `propswrap1`, which stands on the batch `ready10`
(`8ed0cde8`). You commit on that branch and nowhere else. You merge nothing in.

Read `notes/common-rules.md` in your folder first, then this brief whole.

## The fault (review CW, finding 3)

Properties cannot show a very long figure. With a 100000000 × 120000001 × 60000000 mm
block, shelled with 0.06 mm walls and selected, the panel shows

    about 100000000 x 120000000 x 60000000 mm, about

and the figure itself, "1600000000000000 mm3", is cut off: the label is two lines high and
its text needs three. A person reads "about" and no number.

- The reviewer's document and picture are in the folder this prompt names as the
  reviewer's: `win/box3.solid` (copy it; never open the original) and `win/box3-sel.png`.
- The label is `measure` in the Properties panel, with `mass_note` under it
  (`app/src/mass_properties.rs`; the test
  `the_properties_panel_scrolls_both_measurement_lines_and_the_fields_below_them` there
  draws the panel with no window and reads what was laid out).
- Whether shorter figures clip, at which panel width, and whether `main` clips anything a
  person can make there, is not known. Measure it first.

## The law

**Every line Properties writes is shown whole.** At the narrowest width the panel can
have and at the longest text a line can carry, no part of it is cut off: the text wraps
and its label grows with it, and what is below moves down inside the panel's scroll.
Nothing is shortened, abbreviated or dropped to make it fit, and no figure changes.

## The class, not the row

The class is every text the Properties panel writes about a body or a selection, times the
longest form each can take, times the panel's widths.

1. **List the labels** of the panel that carry text made at run time (the measurement
   line, the note under it, the reason a body is approximate, a refusal, the size and the
   centre if they are lines of their own), from the panel's own definition.
2. **List the longest text of each**, from the code that makes it and not from a guess:
   the figures at their most digits (a volume of sixteen digits with "about", a centre of
   thirteen digits and three decimals on three axes, a size of three nine-digit sides),
   the longest reason and the longest refusal the engine can give.
3. **The widths**: the panel's least width, its width in a new window, and one wider.

## What is asked

1. **Measure before you change anything**: a table, label × longest text × width, of what
   is cut off on your base, by the test's own way (laid out with no window) and for the
   three worst rows in a hidden window with a picture. Commit the table's test first, red.
2. **Repair it at the layout**, once for the class and not per label, so that a label
   added later is held too.
3. **The table stays as a test** in the app's `mass_properties` module: generated from the
   two lists, drawn as the existing test draws the panel, asserting on what was laid out:
   every line of every text lies inside its label's rectangle, the label inside the
   panel's content, and the rows below it are not overlapped. It names the label, the
   text and the width when it fails.
4. **Take the repair out**: the table is red, with its line. Put it back: green. Show
   both in the hand-back.
5. **In hidden windows**: `box3` before and after, selected, with pictures; one ordinary
   part (a 40 × 20 × 10 mm box) before and after, to show nothing moved for a short text;
   the panel scrolled to its end with the long text, to show the fields below can still
   be reached and typed in.
6. **One step to the side**: the same long figures wherever else the app writes them (the
   status bar, the feature list's notes, a prompt). Listed with what you saw; repaired
   only if it is the same layout fault and costs a line; otherwise reported.

## Not yours

- The engine, the model, the figures themselves and their rounding.
- `CHANGELOG.md`: write the paragraph you would add in your hand-back, and do not touch
  the file.
- Any other panel's layout, unless the one repair covers it.

## Runs (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time)

- Build first: `cargo build --release --offline -p solid -p solid-remote-client`.
- The app's tests start only on a count of 1 or less, read in the same command and
  refused otherwise; write the count beside each run:
  `n=$(ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'); if [ "$n" -le 1 ]; then <the run>; else echo "refused: $n runs"; fi`
- Yours: the app's `mass_properties::` module whole; the 25 filters of
  `notes/app-source-guards.txt`; any module of the app whose file you touched.
- Not yours: the app's whole crate, the model, the engine, the demos. They run on another
  machine at your hand-back.

## Rules for windows

- The app is started only hidden and only like this:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours> SOLID_LOCK_DIR=<another> ./target/release/solid --remote <a scratch copy>.solid &`
  It prints `[makepad-remote] pid=N`. `./target/release/solid-remote N help` lists what
  it answers; `grab out=<file>.png` takes a picture; `quit` ends it.
- The `solid` binary has no `--help`. `solid` alone, `solid --help` or any unknown flag
  opens a real window on the owner's screen: never do that.
- Never press Open, Import STEP, Save As, Export STL or Export STEP (they open a system
  dialog on the owner's screen). Never Save a document that has no path.
- End every window with the remote client's `quit` and check it is gone. Never `kill` or
  `pkill` in any form, and never run a window under `timeout`.
- A wait is for something you can observe, never a sleep; no assertion on elapsed time.
- A test takes its temporary folder from `TempPlace`, never from `temp_dir()` or `/tmp`.

## Other rules

- This shell has about 550 aliases: `patch` fetches from npm (use `git apply`), `grep` is
  another program (use `/usr/bin/grep`), `cc` is `cargo clean`. Use full paths for
  `/bin/cp`, `/bin/mv`, `/bin/rm`, `/bin/mkdir`, `/bin/cat`, `/usr/bin/diff`.
- Never `git stash`, never `git add -A`; `git add <paths>` and commit those paths. No web
  request, no install, no new crate.
- Read no file outside your worktree, your folder and the reviewer's folder.

## The hand-back

Write it to `report.md` in your folder; your last message is the same text.

- The two lists and the table before and after (counts, and the rows that were cut off).
- What you changed, in which file, and why there.
- The take-out: the repair out, the test red with its line, the repair back.
- The windows: each pid, when it opened and when `quit` ended it, the pictures' names.
- Every run: the command, when it started (from `date`), the count read, its exit,
  passed / failed / ignored, seconds.
- The step to the side, and everything you did not run or could not decide.
- The paragraph for the changelog.
- `git log --oneline 8ed0cde8..HEAD`, `git status --short`, and that nothing of yours is
  still running.
