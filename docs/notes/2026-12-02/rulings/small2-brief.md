# Nothing is chosen silently, and four small things, from the fifth by-hand session (decision N-088)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first, and decisions N-073, N-076,
N-078, N-083 and N-088 in docs/DECISIONS.md.

## Why

A designer with ten years of SolidWorks built three parts on Solid this evening and left a
list. Two items on it are places where the app chose something without asking and made a
different part; the rest are small and cheap. The report:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-02/by-hand-5-on-v0.32.md (findings N5,
N6, N11, N12, N13, the row for F14 in its first table). The parts:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-02/by-hand-5/ .

## What must be true (the rulings; they say what, not how)

1. **Revolve asks for its axis (N5).** A knob's profile with its left edge on the sketch's
   vertical axis, no centreline, Revolve: it took the horizontal axis without a word and
   made a different part (35,342.917 mm3 for 25,564.71). As Mirror asks for its plane
   (decision N-076): with one centreline in the sketch, that is the axis, as today; with
   none, or with several, Revolve says what to pick and waits: a centreline, a straight
   line of the sketch picked last, "Vertical axis" or "Horizontal axis" from the list
   (written alike: today one reads "vertical" and the other "Horizontal axis"). Where only
   one of the sketch's two axes can be the axis without the profile crossing it, that one
   is offered first and the status says why. An older file's Revolve opens as it was. A
   demo script that relies on the silent choice is changed with the smallest change, and
   listed.
2. **A Hole from a point on a plane drills from the side of the part the plane is on
   (N6).** Today it drills from the side the sketch faces: a plane 20 to the right of a
   knob and one 20 to the left both give a hole that enters on the right. Decision N-083
   says: the axis is the line through the point, square to the plane, and the hole starts
   where that line first meets the part coming from the plane's side. With the plane
   outside the part, that is the side the plane is on; with the plane inside the part (a
   boss that grew through it), it is the side it was on when the Hole was made, or the
   sketch's facing if that was never known; Reverse Direction drills from the other side
   in every case. A file made today opens to the same part (say how: a file of version 32
   may have to keep "the side the sketch faces" as its meaning, and a new one take the
   next free file version, which is 33 unless another engineer has taken it today: read
   how `crates/model/src/file.rs` chooses, and say which you took).
3. **Delete says what it will do in the order it will do it (N11).** Select Revolve 1 with a
   Fillet on it, Delete: "Revolve 1 is used by Fillet 1. Remove Feature takes Fillet 1 off
   and keeps Revolve 1." Nothing is deleted, which is safe, and the sentence reads
   backwards. Say first that nothing was deleted and why, then what would delete what
   ("Revolve 1 was not deleted: Fillet 1 is built on it. Delete Fillet 1 first, or ...").
   Find the other refusals of Delete and of Remove Feature and make them read the same way.
4. **No working file is left behind (N13).** A clean close through the close bar's Save
   left `.solid.<pid>.0.saving`, a working copy of the Recent list, in the data folder
   until a later start removed it; an earlier session found one after a `crash`. A write
   that ends well leaves no working file. One left by an unclean end is removed at the
   next start, once the recovery has been offered and answered, and never while the
   process that wrote it is alive (decisions N-073, N-078: decide on facts, not on its
   age).
5. **A label names the part (F14).** "Sketch 1 position in Revolve 1 (Part 1, mm)" still
   reads so for a sketch; this afternoon's repair made a feature's label name its part
   ("Cut 2 position in Part 1 (mm)"). The same for a sketch, a plane and anything else
   that shows such a label.
6. **A Fit pressed before the part is shown fits the part when it arrives (N12).** On
   opening a file the view is empty for some seconds, and Fit then fits only the planes.
   The view is another engineer's this evening (see below): do only this, in the app: a
   Fit asked for while the first body of a document is still being built is kept and done
   when it is shown. If it cannot be done without the viewport crate, say so and leave it.

For every case you make work, name its neighbours (the same thing one step to the side) and
test them too. Tests where the logic lives.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewA , on branch `small2`, cut
  from `main` (tag `v0.32` and its notes). Work only there. The main checkout and every
  other folder under /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never
  write there. ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/small2
- Four other engineers are at work. One makes commands work command first and gives patterns a second direction (`app/src/commands.rs`, `actions.rs`, `sketch_ui.rs`, `sketch_tools*`, `patterns.rs`, `features.rs`, `field_choices.rs`, `layout.rs`). One moves the UI thread's heavy work to workers (`crates/viewport`, `app/src/dimension_edit.rs`, `replies.rs`, the save path). One makes a new feature's row appear at once and build in the background (`app/src/replies.rs`, the engine's workers). One checks that a number is shown only to the digits that are true. Two engineers are in the Hole's code this evening besides you: keep your change there to which side a plane-drilled hole starts from, and name every file you share. **Change nothing under `vendor/`.**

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
- Commit on `small2` only, with plain `git commit` (no identity overrides). Never touch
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
- Timebox: about two hours. Order: 1, 2, 3, 4, 5, 6. When time runs short, stop at a clean
  commit and say exactly which are done.

## What to hand back

Your final message, at most 300 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then, per ruling: what is true now and which test
shows it; the exact words Revolve and Delete now use; the file version you took and how a
file of version 32 opens; the files you share with others; the demo scripts you changed,
each with its reason; what you did not do.
