# Tests that share a name in the temporary directory: a failure that comes and goes

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first (the last rule under
"Checking the running app": anything a test shares with the rest of the machine is private
to that test), and decision N-078 in docs/DECISIONS.md.

## Why

Five or six engineers run the whole test suite on this machine at once, all day. An hour
ago one of them saw `disk::open_tests::independent_test_processes_can_claim_the_same_document`
fail once and pass on the next run:

    panicked at app/src/working_files/tests.rs:19:31:
    called `Result::unwrap()` on an `Err` value: Os { code: 17, kind: AlreadyExists, message: "File exists" }

`Temp::new` there names its folder `solid-working-files-<process id>-<counter>` under the
system's temporary directory. Process ids come round again, and a run that ended early (a
failed test, a stopped engineer) leaves its folder behind: the temporary directory held
2,431 entries named `solid-*` at 03:05 today. About forty tests name a folder or a file by
process id alone (`grep -rn 'process::id()' app crates tools --include='*.rs'`):
`app/src/disk.rs`, `app/src/disk/window_tests.rs`, `app/src/export.rs`,
`app/src/export/step.rs`, `app/src/import.rs`, `app/src/tests.rs`,
`app/src/tests/new_features.rs`, `app/src/patterns/tests.rs`,
`app/src/sketch_tools/path_tests.rs`, `app/tests/step_exchange.rs`,
`app/tests/sketch_parity.rs`, `app/tests/sketch_latency.rs`. Each is a release check that
fails one day for no reason anyone can see. A "passed on rerun" is a fault, not luck.

## What must be true (the rulings; they say what, not how)

1. **Every test takes its place in the temporary directory from one helper**, which makes
   a folder that did not exist before and is this test's alone: it never takes or empties
   an existing folder, whatever is lying there (a name already there is passed over), and
   it removes its folder when the test ends, also when the test fails. A test that needs
   a file path takes a path inside such a folder. One helper per crate that needs one,
   with the same behaviour; no new crate.
2. **A failing test first**: with the name the helper would take already present as a
   folder left by "an earlier run", the helper still gives a fresh, empty folder, and the
   stale one is untouched. Then
   `independent_test_processes_can_claim_the_same_document` and the other tests of
   `disk::open_tests` thirty times in a row.
3. **No test names a place in the temporary directory by itself.** A guard test in the
   style of `app/src/tests/clocks.rs` fails when test code builds a path from
   `std::env::temp_dir()` outside the helper. A review found last night that the two
   guards we have caught one in seven of the forms that code would be written in: yours
   has a self-test that gives the classifier each form as text (`temp_dir().join(format!(..))`,
   the path bound to a name first and joined on a later line, `env::temp_dir` imported and
   called bare, `PathBuf::from("/tmp/...")`, `/private/tmp`, `TMPDIR` read from the
   environment) and the look-alikes that are allowed; say in one sentence what it holds
   and what it cannot.
4. **Product code is not a test**: `app/src/recovery.rs` and `app/src/working_files.rs`
   use the process id for their own reasons (a writer's liveness). Leave them, and say in
   the hand-back what they do with it and whether a recycled process id can hurt a person
   there (if it can, that is a finding: describe it, do not repair it here).
5. **The scripts too**: `demos/lib/*`, `demos/*.sh`, `tools/gate/*`, `tools/remote`: any
   fixed name or name by process id under a temporary directory. List what you find and
   repair it the same way (`mktemp -d`).
6. **Nothing is left behind.** Count the `solid-*` entries in the temporary directory
   before and after one whole run of the suite and of the demo scripts on your branch:
   the run adds none. Do **not** delete the entries that are there now: other engineers'
   runs are alive among them.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/fixhist , on branch `tmpnames`, cut
  from `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write (besides what your own tests make
  and remove in the temporary directory):
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/tmpnames
- Four engineers are at work in the product's code and add tests beside it
  (`app/src/commands/`, `app/src/patterns/`, the Hole's and the Fillet's code, the
  document's delete code). **Keep each change to the lines that name a temporary place**,
  so that their branches merge without a conflict; do not reformat or move tests.
- **Change nothing under `vendor/`** (its tests are the kernel's own).

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- No kernel type appears in `app`, `crates/viewport` or `crates/model`.
- Start the app only with its window hidden and private folders:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path.
- A test waits for something it can observe, up to the seconds in `tools/gate/hang-seconds`
  (`GATE_WAIT`); a test `tests::clocks` fails when a test waits on a deadline in literal
  seconds. Speed is measured in CPU time or in counts, never against the clock.
- Commit on `tmpnames` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it with its reason. A script must still check what it checked before.
- The changelog: nothing a person who uses the app can see changes, so no entry. Leave
  `docs/` and `AGENTS.md` to the architect: say in the hand-back what `AGENTS.md` should say.
- Before you hand back, on a release build of the branch: `git merge main` first, then
  build every target, tests included (`cargo test --release --offline --no-run`: two
  branches that merged cleanly as text did not compile together today); every `demos/*.sh`
  once (33 of them); `cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`
  (a recorded table of the volume of every part we have: a body that was exact keeps its
  numbers, every line that differs is explained in your hand-back, and the table is not
  written anew). Report honestly: a failure is a failure, a skipped check is skipped.
- Timebox: about seventy-five minutes. Order: 1 and 2, then the call sites, 3, 5, 6, 4.

## What to hand back

Your final message, at most 250 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then: the helper and where it lives; how many call
sites you changed, by file; the guard's one sentence; the thirty runs; the count of
entries before and after a whole run; what you found in the scripts; what the product's
own use of the process id does; the sentence `AGENTS.md` should have; what you did not do.
Do not hand back while a check is still running.
