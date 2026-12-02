# Small true-ups from the fourth by-hand session (v0.30.7)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first, and decisions N-068, N-070,
N-072, N-073 and N-078 in docs/DECISIONS.md.

## Why

A designer with ten years of SolidWorks built three parts on Solid today. Their mark for "it
tells the truth: sizes are right, nothing lands silently in a wrong place" was 19 of 25.
Besides the large findings, which others are repairing, they left a list of small things
that are simply untrue or misleading. Each is cheap, and together they are points. The
report: /Users/edwardtan/git/solid-new/docs/notes/2026-12-02/by-hand-4-on-v0.30.6.md (the
row for finding 12, findings F9 and F14, and the working notes at the end).

## What must be true (the rulings; they say what, not how)

1. **A countersink fits its screw.** The M4 countersink preset is 8.3 mm across, smaller
   than the head of an M4 countersunk screw. The countersink column of the table in
   `crates/model/src/hole.rs` is replaced by ISO 15065:2005, Table 1 ("Countersinks for
   countersunk head screws with head configuration in accordance with ISO 7721"), which the
   architect read from the standard's public sample today. Countersink diameter Dc, nominal
   (its minimum), 90 degrees:

   | Thread | Clearance hole dh (ISO 273 medium, min) | Dc nominal | Dc max |
   | --- | --- | --- | --- |
   | M1.6 | 1.80 | 3.6 | 3.7 |
   | M2 | 2.40 | 4.4 | 4.5 |
   | M2.5 | 2.90 | 5.5 | 5.6 |
   | M3 | 3.40 | 6.3 | 6.5 |
   | M3.5 | 3.90 | 8.2 | 8.4 |
   | M4 | 4.50 | 9.4 | 9.6 |
   | M5 | 5.50 | 10.4 | 10.65 |
   | M6 | 6.60 | 12.6 | 12.85 |
   | M8 | 9.00 | 17.3 | 17.55 |
   | M10 | 11.00 | 20.0 | 20.3 |

   Today's table has 4.7, 5.6, 6.3, 7.3, 8.3, 10.4, 12.4, 16.5 and 20.5 for M2 to M10. The
   standard has no countersink for M12 or for the sizes it does not list: for those the
   preset stays what it is and the comment says that it is not from the standard. The
   comment above the table names the standard and its edition for each column, and says
   plainly which columns the architect has not checked against a standard (the counterbore
   column and the tap drills: leave their numbers alone).
2. **A file made before this opens to the same part** (N-068). Find out whether a Hole
   stores its size by name or by its dimensions. If by name, a countersunk hole in an older
   file must keep the diameter it was made with: say how you did it (the next free file
   version, read how `crates/model/src/file.rs` chooses versions: 30 is taken by another
   engineer today and 31 may be; say which you took), and test it with a file written by
   today's `main`.
3. **The Size list offers the sizes a designer uses.** First the first-choice sizes (M2,
   M2.5, M3, M4, M5, M6, M8, M10, M12), then, if at all, the others. M2.2, M4.5, M5.5, M9
   and M11 are not offered; a file or a typed value that names one of them still works.
4. **The recovery offer gives its time as the person's clock shows it**, not in UTC
   ("from less than a minute ago (14:22:39)").
5. **A STEP file names its solid and its product after the part**, not after the last
   feature and not "Solid". A part with no name of its own takes the document's file name.
   Two parts with the same name stay two solids. The STEP tests' reader checks the names.
6. **A working file left behind by an unclean end is cleared away** (the tester found a
   stray `.solid.<pid>.0.saving` in the data folder after a `crash`). It is removed at the
   next start, once the recovery has been offered and answered, and never while the process
   that wrote it is alive (N-073, N-078: decide on facts, not on its age).
7. **What the window names is what was picked.** A patterned or mirrored copy of a hole is
   named as a copy ("Hole 1, copy 3 of Circular Pattern 1"), in the status and in Measure.
   Selecting a Rib's row lights the rib, not the top face of the base. The label "Cut 2
   position in Rib 1 (Part 1, mm)" names the part the cut is in.
8. **A failure asks only for what can be done (F9).** A mirrored or patterned Hole whose
   copy no longer lands on the part says so ("Hole copy 2 does not land on the part") and
   says what to do (move the seed, change the plane, or delete the repeat). It does not say
   "Pick it again".
9. **A second press does not cancel the first.** Pressing Mirror again while a Mirror is
   being built cancelled the first with "Feature cancelled because its document or
   selection changed". The second press is ignored with a word that the feature is still
   being built, and the same for the other feature buttons.

For every case you make work, name its neighbours (the same thing one step to the side) and
test them too. Tests where the logic lives.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewA , on branch `trueups`, cut
  from `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/trueups
- Five other engineers are at work. One builds a Hole at the points of a sketch
  (`crates/model/src/hole.rs` beside your table, the Hole's panel, `layout.rs`,
  `actions.rs`, `commands.rs`): keep your change in `hole.rs` to the table and what reads
  it, and name every other file you share with them. One repairs sketch habits (the Line
  tool, the origin, sketch rows). One repairs Up to Next in the engine. One keeps edited
  profiles and Revolves exact. One makes patterns of cuts build in time.
- **Do not change anything under `vendor/`.** A change to the kernel or its facade is
  reviewed by the architect itself (decision N-085). If one of the above cannot be done
  without it, stop and say what is missing.

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- No kernel type appears in `app`, `crates/viewport` or `crates/model`.
- Start the app only with its window hidden and private folders:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` (or `crash`, for ruling 6 only) and confirm with
  pgrep that it has gone. Never use kill or pkill. Never press Open, Import STEP, Save As or
  an Export button on a window, and never Save a document that has no path. Export only
  from the command line: `./target/release/solid --export-step out.step part.solid`.
- A test waits for something it can observe, up to the seconds in `tools/gate/hang-seconds`
  (`GATE_WAIT`); a test called `tests::clocks` now fails the build's tests when a test waits
  on a deadline in literal seconds.
- Commit on `trueups` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it. A countersink's size is quoted by `demos/v0.26.sh`: its expected volume changes
  with the table, and you work the new one out by hand and say so.
- The changelog: bullets under the existing heading
  `## v0.30.7: the repairs for review E and the fourth by-hand session (2026-12-02)`, written
  for a person who uses the app. Leave `docs/` and `AGENTS.md` to the architect.
- Before you hand back, on a release build of the branch: every `demos/*.sh` once,
  `cargo test --release --offline --no-fail-fast`, and `tools/gate/volumes.sh` (a recorded
  table of the volume of every part we have: every line that differs is explained in your
  hand-back; do not write the table anew). Report honestly: a failure is a failure, a
  skipped check is skipped.
- Timebox: about ninety minutes. Order: 1 to 3, then 5, 4, 8, 7, 6, 9. When time runs
  short, stop at a clean commit and say exactly which are done.

## What to hand back

Your final message, at most 300 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then, per ruling: what is true now and which test
shows it; how older files keep their countersinks and the file version you took; the lines
of the table of volumes that differ and why; the files you share with the Hole's engineer;
the demo scripts you changed; what you did not do.
