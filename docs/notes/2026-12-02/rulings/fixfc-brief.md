# Three repairs from review F: a held Quit that still loses an edit, and two checks that pass when they should not

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first, and decisions N-073, N-078
and N-085 in docs/DECISIONS.md.

## Why

A reviewer who wrote none of this afternoon's code ran probes against it and confirmed
eleven faults. Three are yours. The review, with the steps of each:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-02/review-f-afternoon-of-v0.31.md
(findings 1, 10 and 11, and the first and last of its "Eight regression tests"). Its
throw-away tests and logs: /Users/edwardtan/git/solid-new/docs/notes/2026-12-02/review-f-probes/
(`review_gate.rs`, `review_parity.rs`, `window_common.py` and the other `window_*.py`). A
probe is where your failing test starts.

## What must be true (the rulings; they say what, not how)

1. **A person who quits is told the truth about their work (finding 1, data loss).** Today:
   an edit; a Save that is held; Quit, which is held and asks for a recovery copy at once
   (a repair of this afternoon); the recovery folder cannot be written; a second Quit ends
   the app, and the shutdown says "the recovery copy is kept". Afterwards the edit is in
   neither file (`app/src/file_commands.rs:27`, `:389`, `:405`, `app/src/working_files.rs:274`).
   - When the recovery copy asked for at a held Quit or close **has been written**, the
     notice says so, and a second Quit ends at once, as now (decision N-078).
   - When it **could not be written**, the notice says that, with the reason the system
     gave, and says plainly that quitting now loses the changes since the last Save or the
     last recovery copy, whichever exists. A second Quit after that notice still ends the
     app: the person has been told, and it is theirs to choose.
   - When it **is not written yet**, the second Quit waits for that one small write to end,
     either way, and then acts on which of the two happened. That is a wait on a fact
     (N-078): the writer has answered, or the writer has gone.
   - Nothing the app says claims a copy is kept unless its write was confirmed. Look for
     every other place that says a file or a copy "is kept" or "was saved" and check each
     against the same rule; list what you found.
   The neighbours: a close of one window in place of Quit; a document that has never been
   saved; a recovery folder that is missing, read-only, full (if you can make that without
   harm; otherwise say it was not tried); the Save answering between the two Quits; two
   windows with unsaved work.
2. **The table of volumes fails when an exact body is lost (finding 10).** It is the
   instrument by which the architect reviews every change to the geometry kernel (N-085).
   Today, when a body recorded as exact runs out of time in the new build, the comparison
   lists it under "not compared", prints "all as recorded" and exits 0
   (`crates/model/tests/volumes.rs:251`, `:288`). A body recorded as exact that is no
   longer exact, for whatever reason (out of time, approximate, failed), is a difference:
   it is printed as one, old and new, and the test fails. A body recorded as "ran out of
   time" that still runs out is the only thing left out of the comparison, and one that
   now finishes is printed as a difference too (an improvement to accept). The summary
   line says how many bodies were compared and how many were not. The script's exit code
   follows. Test the comparator itself with small made-up tables: exact to exact with
   another digit, exact to out of time, exact to approximate, exact to failed, out of time
   to exact, a body added, a body gone.
3. **A test that runs itself in a child fails when the child ran nothing (finding 11).**
   This afternoon every such test was given a check that its child ran exactly one test;
   one was missed: `app/tests/sketch_parity.rs:10` and `:16`. Repair it with the helper
   that is there, then look again for any other (`grep -rn 'current_exe' app crates
   tools`, not only `"--exact"`), and say what you found.

For every case you make work, name its neighbours and test them too.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/fixhist , on branch `fixfc`, cut
  from `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/fixfc
- Five other engineers are at work, in the engine and in the Hole's and the sketch's code.
  One of them finishes small true-ups and may touch `app/src/working_files.rs` (a working
  file left behind by an unclean end is cleared at the next start) and adds one line to
  `tools/gate/volumes.txt`: keep your changes in `working_files.rs` to the recovery copy at
  a held Quit, and do not write the table anew.
- Change nothing under `vendor/`.

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- Start the app only with its window hidden and private folders:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path. A folder you make unwritable for a test is one
  you made, inside your scratch folder or the test's own temporary folder, and you make it
  writable again before you finish.
- A test waits for something it can observe, up to the seconds in `tools/gate/hang-seconds`
  (`GATE_WAIT`); a test `tests::clocks` fails when a test waits on a deadline in literal
  seconds.
- Commit on `fixfc` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it. A script must still check what it checked before.
- The changelog: bullets under the heading
  `## v0.31.2: sketch habits and small true-ups from the fourth by-hand session (2026-12-02)`
  at the top of `CHANGELOG.md`. Leave `docs/` and `AGENTS.md` to the architect.
- Before you hand back, on a release build of the branch: every `demos/*.sh` once,
  `cargo test --release --offline --no-fail-fast`, and `tools/gate/volumes.sh` twice.
  Report honestly: a failure is a failure, a skipped check is skipped.
- Timebox: about ninety minutes. Order: 2, 3, 1.

## What to hand back

Your final message, at most 250 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then, per ruling: what is true now and which test
shows it; the exact words a person now reads at a held Quit in each of the three cases;
the other "is kept" claims you checked; the other self-running tests you found; the files
you changed; what you did not do.
