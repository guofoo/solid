# Time never decides whether a feature exists (decision N-088)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework, with an exact B-rep kernel vendored under `vendor/`. Read
/Users/edwardtan/git/solid-new/AGENTS.md and docs/ARCHITECTURE.md first, and decisions N-050,
N-078, N-081, N-082, N-083 and N-088 in docs/DECISIONS.md.

## Why

A designer with ten years of SolidWorks built three parts on Solid this evening. All three
were finished. What stopped them, six times, was this:

- **N1. A new feature is dropped for time.** A copy of a cover (a plate with a rim, a grid
  of 24 holes and two mirrors, exact at 50,774.978 mm3): click the plate's top, press
  Hole. After a few seconds: "Exact geometry timed out. Try the build again." There is no
  Hole row, and nothing in the window to try again with. Mirror of an existing Hole on
  Right or Front: dropped at 5 to 6 seconds, no row, the same after save, quit and reopen.
  An Extrude Cut of a 10 mm circle sketched on a plane above the part: dropped. On a
  bearing cap of ten features, a 6 mm circle on the flange's top, Extrude Cut: "Building
  Extrude Cut", then at 6 s the same words, no Cut row; from a plane 50 above: 16 s, then
  dropped, twice. A new 60 x 40 x 10 box takes the same cut in 2 s. The machine's load was
  5 to 8. Six times the designer reached for a Rebuild that is not there.
- **N2. One end condition never builds.** On the knob: a plane beside it, a sketch with one
  point, a Hole, Tapped M4, Up to Next: exact, 21,950.969. Tick Reverse Direction: "The
  hole drills from the other side. Hole 1 failed. Exact geometry timed out. Try the build
  again. Showing Circular Pattern 1", and the part reads "about 22051 mm3 (approximate)",
  though the pattern alone is exact at 22,036.265. The same after reopening and with the
  plane on either side. Blind 10 in its place builds exact at once (21,954.235).

This afternoon an engineer gave the exact build of a part that is shown one allowance of
120 s of CPU that goes on in the background (decision N-081; `crates/engine/src/display_worker.rs`,
`mesh_engine.rs`, `approximation.rs`, `exact_cost.rs`), and the changelog of v0.31.1 says so
without limits. The designer has shown that a feature being added goes another way, with a
short allowance, and is thrown away when that runs out.

The report: /Users/edwardtan/git/solid-new/docs/notes/2026-12-02/by-hand-5-on-v0.32.md
(findings N1 and N2, the claims table, and the working notes at the end). The parts:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-02/by-hand-5/
(`cover-fresh-hole-timeout.solid`, `cover-mirror-timeout.solid`, `cover-planecut-timeout.solid`,
`cap.solid`, `knob-hole-timeout.solid`). Copy them into your tests as fixtures.

## What must be true (the rulings; they say what, not how)

1. **Find the way a new feature goes, before you change anything.** From the press of
   Hole, Mirror or Extrude Cut to the row in the tree: which worker builds what, with which
   allowance in CPU time and which limit by the clock, what is waited for before the
   document is changed, and where "Exact geometry timed out. Try the build again" is said.
   Do the same for an edit of an existing feature's value, which the designer did all
   evening without losing one. Write the difference down in a few sentences. Measure with
   `SOLID_ENGINE_TRACE=1` and `solid_engine::exact_cost` what each of the designer's
   dropped commands costs in CPU on the fixtures, by stage.
2. **A command that is valid makes its row at once.** Whether a Hole, a Cut, a Mirror, a
   pattern, a Fillet, a Chamfer, a Shell or a Rib becomes a row of the tree never depends
   on how long its exact body takes. What must be known before the row is made (the face
   exists, the sketch is closed, the selection is of the right kind) is decided from what
   is cheap and already there; everything else is the build's business. The part then
   builds in the background as after any edit, under the one exact build of up to 120 s of
   CPU, with the row saying that the exact body is still being built, and the triangle
   preview shown meanwhile, as an edited feature does today.
3. **A build that is given up leaves the row and says so on it**, with the reason (out of
   CPU, or stopped by the watchdog: the two are told apart since this afternoon), and
   **the row can be asked to build again**: a "Rebuild" in the row's menu on the right
   button and beside the row's state, which starts the build of that feature and what
   follows it afresh. Decision N-050 stands: a feature that failed passes its body on.
4. **Nothing is lost on the way**: Undo takes the row away in one step; a second command
   pressed while the first builds is taken in order (a rule of this afternoon says a
   second press of the same feature button while it builds is ignored with words: keep
   it); Save writes the row whether its body is built or not, and a file opened again
   builds it.
5. **A Hole's Up to Next with Reverse Direction builds** on the knob as fast as the
   unreversed one, exact, with the volume of the formula (work it out: the drill enters the
   round side of the bore's wall). Find why it runs out of time (the search for the first
   wall from that side, the checks after the cut, or a search that does not end) and repair
   that; if it is a search that does not end, say so plainly. The neighbours: the same on
   the pillow block's oil hole reversed, on a tube, into a bore that is off the drill's
   axis; Blind and Through All reversed.
6. **The first seconds are not wasted.** Say, from your measurement, why a Hole on a part
   of ten features costs 5 to 16 s on a loaded machine when the part was exact a moment
   ago: what is built again that was already built. Remove the largest repeated cost if it
   is thin (the stock under a new feature is the body that is already kept), and give the
   CPU time of each of the designer's commands before and after.
7. Every acceptance check of the exact path stays; a body is never called exact that was
   not verified. **Change nothing under `vendor/`** unless the cause is there: then the
   change is a commit of its own that touches nothing else, with what and why, the
   architect reviews it itself (decision N-085), and you give the facade's tests' totals
   before and after.

For every case you make work, name its neighbours (the same thing one step to the side) and
test them too: a command while rolled back; on a part whose last feature failed; on an
approximate part; two commands in a row; a command, then Undo before it has built; a
command, then Quit.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v015 , on branch `cmdtime`, cut
  from `main` (tag `v0.32` and its notes). Work only there. The main checkout and every
  other folder under /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never
  write there. ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/cmdtime
- Four other engineers are at work. One makes commands work command first and gives patterns a second direction (`app/src/commands.rs`, `actions.rs`, `sketch_ui.rs`, `sketch_tools*`, `patterns.rs`, `features.rs`, `field_choices.rs`, `layout.rs`). One moves the UI thread's heavy work to workers (`crates/viewport`, `app/src/dimension_edit.rs`, `replies.rs`, the save path). One checks that a number is shown only to the digits that are true (`crates/engine/src/display*`, the mass readout). One repairs small things (Revolve's axis, a Hole's side from a plane, the words of Delete). Where you must change a file one of them lives in, make the smallest change and name it.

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
- Commit on `cmdtime` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it with its reason. A script must still check what it checked before.
- The changelog: bullets under a new heading at the very top of `CHANGELOG.md`,
  `## v0.32.1: the repairs for the fifth by-hand session (2026-12-02)` (create it if it is
  not there; another engineer may have: then add yours). Leave `docs/` and `AGENTS.md` to
  the architect.
- Before you hand back, on a release build of the branch: `git merge main` first, then
  build every target, tests included (`cargo test --release --offline --no-run`: two
  branches that merged cleanly as text did not compile together today); every `demos/*.sh`
  once (32 of them); `cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`
  (a recorded table of the volume of every part we have: a body that was exact keeps its
  numbers, every line that differs is explained in your hand-back, and the table is not
  written anew). Report honestly: a failure is a failure, a skipped check is skipped.
- Timebox: about three hours. Order: 1, 2 and 3 together, 4, 5, 6. When time runs short,
  stop at a clean commit and say exactly which are done.

## What to hand back

Your final message, at most 350 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then: how a new feature went and goes now, in four
sentences; per ruling what is true now and which test shows it; each of the designer's
dropped commands on the fixtures, with its CPU time before and after and what the window
shows; Rebuild; the cause of N2 and its volume; the files you share with others; the demo
scripts you changed, each with its reason; what you did not do.
