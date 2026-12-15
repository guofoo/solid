# Review BL: `barfit4`, what the status bar says and where it sends you (brief for an Opus reviewer who wrote none of it), 2026-12-15

You are a reviewer on Solid, a CAD application in Rust on Makepad. A Codex engineer
repaired three faults of the window's status bar on branch `barfit4`. By the owner's rule
(decision N-101) a repair is read and run by an engineer who did not write it before it
merges, and **a review is clean when it confirms no loss of work and no wrong part or
number**; for a branch about words, "wrong" is a sentence on the window that is false, or
something left out with nothing that says where it is. You judge the branch, not the
whole program (N-322): a fault that is the same on `main` is listed, not held against it.

## Read first

1. `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`: the rules of the
   house. All of them bind you. Three matter most here:
   - **the app is started only hidden** (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
     path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), and ended with the remote
     client's `quit`, never a signal; the binary has no `--help` (`solid --help` or
     `solid` alone opens a real window on the owner's screen); never Open, Import, Save
     As or Export on a window, never Save a document with no path;
   - **no short bare word as a command** (the shell has about 550 aliases: `patch`, `cc`,
     `gpristine` and others do damage); use full paths (`/bin/cp`, `/usr/bin/patch`) and
     `git apply`; ask `whence -w <word>` when unsure;
   - **the last rule in that file, decision N-364: the remote client's compact tree
     prints at most 40 characters of a value.** Every sentence you judge here is longer.
     Read every status, hint, readout and panel text whole with the node's `json=1` form,
     and say in the report how you read them. A review lost a finding to this yesterday.
2. `/Users/edwardtan/git/solid-new/AGENTS.md` (who does what; "Done means"; "Checking the
   running app").
3. In `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`: **N-355** (the measurement and
   the three laws A, B, C this repair is held to), **N-365** (what came back and the two
   choices taken as made), and N-283, N-330, N-159 where they cite them.
4. `/Users/edwardtan/git/solid-new/docs/notes/2026-12-14/barfit4-stage1-handback-codex.md`
   (the measurement: its cases are the known faults) and
   `/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/barfit4-stage2-handback-codex.md`
   with `barfit4-stage2-evidence/` (the repair, its tables, its take-outs, its windows).

## Where

    /Users/edwardtan/git/solid-new/.worktrees/new/port1     branch `barfit4`, head `851db123`
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewBL/

`851db123` is the engineer's head `3ea1d393` with `main` merged in by the architect (no
conflict). `main` brought `rectsize1` (a typed size in a sketch), which changes
`app/src/fields.rs` and `app/src/sketch_ui.rs`, two files this branch changes too. The
branch's own change is `git diff main HEAD` there: 21 files, all under `app/`, and the
changelog. You commit nothing and leave `git status --short` empty. Every cargo command
and both gate scripts run with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, and
anything longer than a minute as a background task you can stop.

**Order.** Build, then start the app's whole crate (below) at once: it takes about two
hours. While it runs, read the code and work the hidden windows (they use the built
binary). **Take nothing out in that tree while a run builds or runs there:** do the
take-outs after it ends (`git apply` a cut, run the filter, `git apply -R`, see the tree
clean), or in a private copy with its own target folder.

## What to do

**1. Replay the known faults** on hidden windows of this build, at 760, 1000 and 1320
points, against the measurement's cases: the closing sentence that pointed at the row
already shown (law A; the pattern with copies off the part, the mixed document, the
reversed bracket's unmarked rows); the readout missing after the first Finish (law B; the
two by-hand cases of N-346, and the exit by a click on another row); the face's answer
that dropped three failed rows' notices; the creation receipts that said a name twice
(law C: every one the measurement lists, not only Fillet's).

**2. Take each repair out alone** and see its table fail on content, not on a panic: the
engineer lists nine (the marks, the owner-aware closing, the prompt's separation, the
readout's lifetime, the row exit, the face's amendment, the end at the next input, the
known run, the revised run). Report the failing cells you saw beside its counts.

**3. Read the tables** (`app/src/refresh/tests/bar_answers.rs`, `bar_answers/finish.rs`,
the changed expectations in `bar_fit.rs`, `bar_history.rs`, `finish/reach_table.rs`).
N-355 found the old table expecting the false sentence with words made by the join under
test, and entering behind the window. So: are the expected words written by hand or made
by the code they test? Does each cell enter where the window makes the state (the list's
click, a typed field with Return, the toolbar's action, an answer that arrives later)?
Which lists define the cells, and what of the class is not in them?

**4. One step to the side.** Yours to choose; these are where I would look.
- *Law A, "doing what the words say shows the rest":* each closing with nothing
  selected, a marked row, an unmarked row, a part's heading, several rows, a face or an
  edge picked in the view; under Roll Back; a row of a hidden part; with a tool in hand
  of each kind (a feature's picker, where the bar now says "leave the tool, then select a
  marked row": is it true for Fillet, Hole, Mirror, a Pattern, Measure? and in Edit
  Sketch with a sketch tool?). After you do what it says, is the whole of what was left
  out on the window?
- *The new mark "(notice)":* on each kind N-365 names; gone when its cause is undone and
  back on Redo; with a long row name (which gives way, the name or the mark?); under
  Roll Back; is any row marked whose words the bar never leaves out, and, across the
  sample parts and the demos' documents, is any piece left out whose row has no mark
  (the measurement found 11)? Do the demos that find rows by name still find them?
- *Law B, the readout's life:* what ends it and what does not: a hover, a resize, an
  orbit drag, the wheel, a key that does nothing, Save, Undo, the same row clicked
  again. A worker's report or the face's answer that arrives after the next input must
  not bring it back. A Finish of a fully constrained sketch, of one that cannot be
  extruded, of an empty one, of a sketch on a face.
- *Law C:* a receipt that lost something it used to say (the count, the millimetres);
  the words when the run arrives late and when the build then fails (the engineer made
  no hidden example of a late failed run: try to make one).
- *The merge:* anything of `rectsize1`'s typed-size receipts ("Width 60 mm. The centre
  moved to …", a refusal's sentence) that this branch's bar now cuts, doubles or loses.

**5. Runs** (command, passed, failed, ignored, seconds for each):
- `cargo build --release --offline -p solid -p solid-remote-client`
- **the app's whole crate, once:** `cargo test --release --offline -p solid --no-fail-fast`
  (decision N-342; the first run of this branch with `rectsize1`). A failure is reported
  with its test's name and message, and whether it fails on `main` too if you can tell.
- the tables: `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::reach_table::`
- the guards that read the sources:
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/volumes.sh` and `tools/gate/demos.sh`.
Not asked for: the model's and the engine's crates (the branch changes no file of
theirs; say so under what you did not run, after checking it).

## The report

Your last message is the report (write it to `report.md` in your folder as well if you
can). **Its first line is "Clean by N-101" or "Not clean"**, and if not clean, by which
class: a false sentence, something left out with no pointer, a lost readout, the merge
with `main`, or another (decision N-284). Then: each replay with the words you read; each
take-out with its failing cells; the tables as you read them; each step to the side with
what you did and saw, findings numbered with the exact steps, the words on the window
and the file; each run; **every probe you did not run**; and the end state: the tree
clean, every hidden window you started ended with `quit` and seen gone (the pids),
nothing of yours running. The owner has a window of the app open and other agents have
hidden ones: touch only what you started.
