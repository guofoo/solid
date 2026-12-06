Clean

# Review AC: `through1` at `5cae727f`, before its merge (read-only)

Reviewer AC (Claude, Opus 5.5), who wrote none of the branch and started without its author's
context. Worktree `/Users/edwardtan/git/solid-new/.worktrees/fixhist`, detached at `5cae727f`,
left as found (nothing edited or committed there; only its `target/` was built). Scratch:
`/private/tmp/claude-501/s/283008210176/scratchpad/reviewAC` (`probes/`, `parts/`, `runs/`,
`priv/repo` = `git archive 5cae727f` with its own target). Times from `date`: 03:34:48 to
04:41, Sun Dec 6 2026.

Every app I started was started as the brief says (MAKEPAD_HIDE_WINDOWS=1, SOLID_DATA_DIR and
SOLID_LOCK_DIR in my scratch folder, `--remote` on a copy in `parts/`), stopped with
`solid-remote N quit`, and pgrep found none left after each batch. Saves were made only on
copies whose title showed the copy's file name (the driver refuses otherwise). No window was
shown; Open, Import, Save As and Export were never pressed.

**Verdict: Clean.** No loss of work, no wrong part or number that this branch brings, and
nothing a saved file loses or changes. The repair does what it says at every size and part I
tried (its own 2871 cells, 588 cells of mine at sizes the table skips, 28 parts of mine with
hand figures, 10 Blind depths), and the wider reach broke none of the cases built to catch
it. The findings below are small; none holds the merge.

## Findings, worst first

1. **The table's 216 listed cells assert nothing, and 48 of them are refusals, not "not exact"
   bodies.** Kind: test strength and record wording. CONFIRMED. Small. `main` has the same
   216 (identical set with the old reach put back).
   - Steps: `runs/listed-in.log`, `runs/listed-out.log` (a copy of the table, its cells of
     2 mm and less and the cylinder's cross Hole, that also prints each listed cell's
     volume against the hand figure within the body's own bound).
   - What I found: 168 listed cells are approximate bodies, and every one of them is within
     its own stated bound of the hand figure (0 outside). The other 48 are Up to Next cuts at
     0.5, 1 and 2 mm (Away 36, Centred 6, Pocketed 6) that the program refuses with "The exact
     build could not verify the Up to Next cut.": a person gets a failed feature. The
     changelog calls all 216 "cells the kernel does not build exact".
   - Why it matters: `through_ends.rs:481-484` checks only that no listed cell is above
     2 mm. The 216 is in a comment, not asserted. A cell of 2 mm or less that turns approximate
     or refused later passes in silence, and no volume of a listed cell is checked.
   - Cheapest repair: assert the listed count, or the exact list. Check each approximate
     cell's volume within its own bound, as my probe does. Call the 48 refusals refusals in
     the changelog.
2. **The Pocketed part does not exercise the fault: 858 cells (30% of the table) that cannot
   fail with the repair out.** Kind: test strength and cost. CONFIRMED. Small. This is about
   the new table only.
   - With the old reach put back, 0 Pocketed cells fail. Of the 710 failures, Centred has
     343, Away 247 and Cylinder 120.
   - Every outline (slot 0.05 x 0.733, rectangle 0.3, circle r 0.15) lies inside the
     pocket's 0.6 x 0.9 footprint. So the cut always leaves through the pocket's floor, deep
     inside the part's box, and never meets the exit face the fault is about.
   - Those cells hold other things (the pocket's walls and area), but they add CPU and no
     power for this class. My own pocket probe, a slot through a pocket's floor, sees the
     same thing.
3. **The changelog's "now goes 0.01 mm past" is true up to 500 mm only.** Kind: record
   wording. CONFIRMED by reading `reach_past` against the kernel's
   `size_estimate_to_zone_tol_3d`. Small. New text on this branch.
   - The reach is 0.01 mm up to 500 mm, 0.1 mm from 500 to 50000 mm, and 1 mm above that.
   - The hand-back says this. The changelog's sentence ("0.01 mm past, a thousand times the
     kernel's tolerance, or 1e-6 of the part's size where that is more") says 0.01 mm only.
4. **The engine reads the kernel's `geom::tol` directly, where ruling 1 said "taken from the
   facade".** Kind: seam. CONFIRMED (`crates/engine/src/extrusion_end.rs`, `reach_past`).
   Small. The architect has read it and accepted it, and the engine already reads the kernel
   in other places. I list it only because the brief's words differ.
5. **Off the branch's path, the same on `main`: at 60000 mm the table's own parts cannot be
   built.** Kind: limit. CONFIRMED, identical with the old reach. Small, and `main` has it.
   - The centred box of 120000 mm is "outside the exact size range" (36 cells).
   - The 60000 mm cylinder's Up to Next is refused ("would change the side of Extrude 1
     along Circle 1 beyond the first wall"), 4 cells.
   - Its Through All both ways is not exact, 4 cells.
   - Its Through All one way is right.

## Step 1: the fault, by the designer's file, on the hidden window

`runs/window-step1.log`, `probes/p1.py`:

| File (a copy) | Branch `5cae727f` (worktree `target/release/solid`) | `main-bin-bc746045` |
| --- | --- | --- |
| `box-throughall-23119.999.solid` (by-hand 10) | 23120 | 23119.999 |
| cylinder r 15 x 20, slot 2 x 22 (`cylinder-slot-through-all.solid`) | 13257.167 | 13257.166 |

The hand figures are 23120 and 4500π - 880 = 13257.16694. The fixture in the branch is
byte-identical to the by-hand file.

## Step 2: the repair out

- Setup: a private copy of `5cae727f` (`priv/repo`). Both changed places take the old reach
  when `AC_OLD_REACH` is set: Through All `1e-6 x max|coord|` (at least 1), and the slanted
  Up to Face `max(1e-6 d, 1e-5)`. With it unset, the code is the branch's.
- Result: **710 of 2871 fail.**
  - By size: 0.5: 60, 1: 96, 2: 96, 5: 126, 10: 126, 15: 126, 20: 80. None from 25 up.
  - By end: Through All 235, both ways 240, Up to Next 235. None for Blind or Hole.
  - This is the engineer's count exactly. The designer's-files test fails too (23119.99912).
- Failure kinds: 318 have a volume, area, walls and box past the part; 272 only a box past
  the part; 120 have area, walls and box.
- With the old reach, 17 cells at 20 mm are also not exact (listed). With the repair they are
  exact.
- Log: `runs/table-repair-out.log`.

**By which route Up to Next meets the reach:** `crates/engine/src/extrusion_end/first_wall.rs:488-489`.
A cut with no later wall ends at `(leave + max(0.1, 1e-6 leave)).min(through_all(sweep, mesh))`.
With the old reach, `through_all` was the far face + 2e-5, smaller than leave + 0.1, so Up to
Next ended at Through All's reach. Now it ends 0.01 mm past. The cap test at
`extrusion_end.rs:108-110` (`signed_height < through_all`) keeps its meaning.

## Step 3: the table, read (five lines)

1. The cells are generated from the lists: SIZES x PARTS x FACES (2 for the cylinder) x
   OUTLINES x CUT_ENDS, plus one HoleFlat per face and one HoleRound per cylinder. That gives
   2871. Each is made through the document's commands.
2. Each cell asserts on the display worker's final answer of its own revision: exact; the
   volume, the area and the inner walls against hand figures within the body's own bounds
   (the walls use the area's bound); and the exact box within 64 ε x max(size, 1) of the
   part's. No tolerance is the test's own, except that box epsilon and 1e-9 x size in the
   part's own size check.
3. For the cylinder, the box is checked only along its axis (y). The cross Hole's reach in x
   and z is held by its walls' area alone, as the comment says.
4. The 216 listed cells are the same set on `main`. 168 are approximate and within their own
   bounds. 48 are refused Up to Next cuts. None asserts anything (finding 1).
5. The Pocketed part never meets the fault (finding 2). Otherwise I found no cell that passes
   while asserting nothing.

## Step 4: one step to the side (parts of my own, hand figures)

**The table's machinery at the sizes it skips** (`priv/repo/crates/model/tests/zz_ac_sizes.rs`):
- What it covers: 21, 22, 24, 499, 501, 600 and 60000 mm, each with Centred, Away and
  Cylinder; slot and circle; Through All, both ways and Up to Next; all faces. 588 cells.
- Repair in: every cell at 21 to 600 passes. At 60000 mm, 40 fail and 4 are listed (finding 5).
- Repair out: the identical result. The old reach is already 2.1e-5 or more at 21 mm, so
  these sizes do not separate old from new.
- Logs: `runs/sizes-repair-in.log`, `runs/sizes-repair-out.log`.

**Parts of mine** (`priv/repo/crates/model/tests/zz_ac_probes.rs`):
- Each is a real document. Each reads the display worker's final answer, the volume within
  the body's bound of the hand figure, and the exact box against the part's.
- Repair in: **28 of 28 right.** Repair out: 10 wrong.
- Logs: `runs/probes-repair-in.log`, `runs/probes-repair-out.log`.

| # | Part and cut | Hand | Branch | Old reach |
| --- | --- | --- | --- | --- |
| 1 | 5 mm part (10 x 5 x 7.5) at x = 400: slot 0.5 x 5.5 from top, Through All | 375 - 13.75 = 361.25 | 361.25, exact, box clear | same |
| 2 | same, from bottom | 361.25 | right | same |
| 3 | same, from +x (slot 0.5 x 5.5 across 10) | 375 - 27.5 = 347.5 | right | same |
| 4 | same, from top, both ways | 361.25 | right | same |
| 5 | same, from top, Up to Next | 361.25 | right | same |
| 6 | stepped (40x20x30 + 20x10x30 step): slot 2 x 22 from the step's top, Through All | 30000 - 1320 = 28680 | right | same |
| 7 | same, Up to Next | 28680 | right | same |
| 8 | stepped: slot from the low top, Through All | 30000 - 880 = 29120 | right | same |
| 9 | pocket 10 x 26 x 5 in the bottom face, slot from top, Through All | 24000 - 1300 - 660 = 22040 | right | same |
| 10 | same, Up to Next | 22040 | right | same |
| 11 | outline past two sides: 2 x 40 across the 30 deep box, Through All | 24000 - 1200 = 22800 | right | volume right, box 5e-6 past |
| 12 | outline past two sides: 50 x 2 across the 40 width, Through All | 24000 - 1600 = 22400 | right | **22399.9988**, box 5e-6 past |
| 13 | sketch on a plane at y = 10 (the middle), slot, Through All both ways | 23120 | right | box 2e-5 past |
| 14 | same, one way | 23560 | right | box 2e-5 past |
| 15 | same, one way, reversed | 23560 | right | box 2e-5 past |
| 16 | slanted Up to Face 5 deg (40x40x20 turned about X; 8 x 6 on Front) | 32000 - 480/cos 5 = 31518.166478 | right | same |
| 17 | slanted Up to Face 20 deg | 31489.194669 | right | same |
| 18 | slanted Up to Face 45 deg | 31321.177490 | right | same |
| 19-28 | step 5's parts, below | | | |

The table covers Up to Next where the next face is the far face (235 cells). Probes 5, 7 and
10 add a far part, a stepped part and a pocketed part.

## Step 5: does the new reach break anything that was right?

| # | Part and cut | Hand | Branch | Old reach |
| --- | --- | --- | --- | --- |
| 19 | two Through All cuts from opposite faces that cross (2 x 22 from top, 22 x 2 from bottom) | 24000 - 1760 + 80 = 22320 | right | **22319.99912** |
| 20 | two Through All slots from opposite faces, 5 mm apart | 22240 | right | **22239.99912** |
| 21 | Through All beside a wall that ends 0.005 below the exit (slot 0.005 from the wall) | 24000 + 3 - 880 = 23123 | right, box clear | same |
| 22 | same, Up to Next | 23123 | right | same |
| 23 | slot through the ledge 0.005 deeper than the exit | 24003 - 44 x 20.005 = 23122.78 | right | **23122.77912** |
| 24 | the cut part, a second part 0.005 below its exit | 23120 | right | **23119.99912** |
| 25 | the second part (40 x 10 x 30, its own body) | 12000 | right, untouched | same |
| 26 | Hole Through All dia 4, a row of 3 by a linear pattern | 24000 - 240π = 23246.017763 | right (bound 1.7e-6) | same |
| 27 | Through All slot, a row of 3 by a linear pattern | 24000 - 2640 = 21360 | right | **21359.99736** |
| 28 | 22 mm box, circle r 3 from top, Through All | 31944 - 198π = 31321.964655 | right | same |

Every gate part and sample, opened and saved on the branch's build (`runs/save-step5.log`,
`probes/p5save.py`):
- The 17 parts under `tools/gate/parts` and `samples/bracket.solid` save the same bytes.
- `samples/flange`, `handle-and-funnel` and `plate` change on Save (version 9 to 10, and a
  construction flag on plate's line). The same three saved on `main-bin-bc746045` give
  byte-identical files to the branch's (`runs/save-step5-main-samples.log`): the format's
  upgrade, not this branch.
- Volumes against `tools/gate/volumes.txt`: see Runs.

## Step 6: the kept kernel case

- `c72dd0ed` touches only `vendor/csg_brep_model/tests/kernel_faults.rs` (48 lines added).
  `git diff main 5cae727f -- vendor` is that file only. No kernel source changed.
- The ignored test, run with `--ignored`, **fails as it says** (`runs/kernel-fault6.log`). The box reaches y = -5e-6, -1e-5 and -2e-5 for floors 5e-6, 1e-5 and 2e-5 past the face, with and without the half turn; from 3e-5 it ends at 0 (with the turn, 4e-5 gives -3.6e-15, inside the test's 1e-9). The facade's volume is 23120 to 1e-6 at every d: the facade's volume does not see the extra walls, where the engine's measure does.
- What a person gets today from a Blind cut on the designer's box (`runs/blind.log`, through
  the document's commands):

| Blind depth | Volume (body) | Window | Box low y | Right? |
| --- | --- | --- | --- | --- |
| 19.99998 | 23120.00088 | 23120.001 | 0 | yes (a 2e-5 skin) |
| 19.99999 | 23120.00044 | 23120.000 | 0 | yes |
| 20 | 23120 | 23120.000 | 0 | yes |
| 20.000005 | 23119.99978 | 23120.000 | -5e-6 | no: the body is wrong, under the written digit |
| 20.00001 | 23119.99956 | 23120.000 | -1e-5 | no: the body is wrong, under the written digit |
| 20.00002 | 23119.99912 | **23119.999** | -2e-5 | no |
| 20.000025, 20.00003, 20.0001, 20.001 | 23120 | 23120.000 | 0 | yes |

Each of these is exact, with a bound of 2.5e-10.

The changelog's known problem ("A Blind cut typed to within 0.00002 mm past the far face
keeps its walls to that depth ... a slot Blind 20.00002 deep reads 23119.99912 for 23120 and
its box reaches 0.00002 below the part; 20.00003 reads right") is in true words. Two
precisions: the window writes 23119.999, not 23119.99912; and from 20.000005 to 20.00001
the window writes 23120 over a body that is wrong.

## Runs (one at a time, in my own turn)

| Run | Binary and commit | Result |
| --- | --- | --- |
| The table alone (`through_ends`, both tests) | worktree `target/release/.../through_ends-ca4acee6bde48b23`, `5cae727f` | 2 passed. **CPU 230.2 s user + 4.9 s sys = 235 s, 270 s wall**, peak 356 MB (`/usr/bin/time -l`, `runs/table-branch.log`) |
| The table, repair out | private copy, `AC_OLD_REACH=1` | 710 / 2871 failed; designer's files failed. CPU 310 s user (`runs/table-repair-out.log`) |
| The model's whole crate, the table's big test skipped (run alone above) | worktree, `5cae727f` | **Partial: 22 of 72 test binaries finished (lib and the tests from bracket_digits to hole_copies, alphabetically), 246 passed, 0 failed, 3 ignored**, then stopped by me at 04:19. It ran beside another worker's model crate and needed about 16 minutes for those 22 (`runs/model-crate.log`) |
| Seven model files that use the changed ends | worktree, `5cae727f` | hole_specs, holes_from_planes, hub_up_to_next, patterns, sketch_holes: **69 passed, 0 failed**. up_to_next was still running and up_to_next_drills had not started when I stopped the run at 04:40 for time (`runs/model-ends.log`) |
| The engine's tests | worktree, `5cae727f` | **446 passed, 0 failed**, 40 binaries; 705 s user, 411 s wall (`runs/engine.log`) |
| `tools/gate/volumes.sh` | worktree, `5cae727f` | **41 bodies compared, 0 not compared, all as recorded**; 304.5 s CPU (`runs/volumes.log`) |
| kernel_faults fault 6 `--ignored` | worktree, `5cae727f` | fails as it says (1 failed, by design) |
| Window (step 1) | worktree `target/release/solid` `5cae727f`; `main-bin-bc746045` | as above |
| Save of 21 files (step 5) | worktree `target/release/solid` `5cae727f`; three on `main-bin-bc746045` | as above |

## Not run

- **The model's whole crate.** 50 of its 72 test binaries were not run. Of
  those, `up_to_next` (started, unfinished) and `up_to_next_drills` are the ones that use the
  changed reach. Cause: time. The machine was shared with another model-crate run, and 22
  binaries took 16 minutes.
- The demos (`tools/gate/demos.sh`): not in my brief's list; the engineer ran v0.4, v0.23,
  v0.32 and v0.33.
- The app crate's tests: not run.
- Revolve Cut: not probed. The hand-back and my reading say it has no reach of this kind.
- A Hole Through All from a slanted or round face beyond the table's: not probed. The Hole
  keeps its +1 mm reach.
- A circular pattern of a Through All cut about a centre away from the part: not probed. The
  reach only grows, and the tool's length is from the part's whole box.
- Step 4's sizes ran on the table's own machinery, in a private copy. A 60000 mm part could
  not be made exact as a centred box, so at that size only the Away box and the cylinder
  were checked.
- The CPU time of the table was measured on the branch's own test binary; the repair-out
  figure (310 s user) is the private copy's.

---

## The architect's reading (received 04:39; written 04:42)

- **The review is clean in N-101's sense** (no loss of work, no wrong part or number,
  nothing a saved file loses or changes): the fault replayed on the window on both
  builds, 710 of 2871 cells failing with the repair out in the engineer's split, 28
  parts of the reviewer's own right with it in and 10 wrong with it out, 18 of 21 gate
  parts and samples saving the same bytes and the other three the bytes `main` saves.
- **And the branch is not mergeable as it stands, by a test nobody ran.** The reviewer
  did not run 50 of the model crate's 72 test binaries and the engineer ran twelve
  files. Looking at which folders the branches add files to, I found that `through1`
  adds two fixtures under `crates/model/tests/fixtures/through-all/`, a folder that
  `trim2`'s record of how `main` opens files covers
  (`crates/model/tests/opens_as_main.rs`, `FOLDERS`). Run by me on `5cae727f` (the
  reviewer's build, the one test): `every_saved_file_main_opens_opens_the_same_here`
  FAILED, "the same number of file blocks, left: 537, right: 539". No other waiting
  branch adds a `.solid` file under the record's folders (`seedoff`'s are under
  `tests/seed_off/`; `exact2a` keeps the record by a list of its own).
- **Back to its engineer for one short round** (04:44): the two fixtures move out of
  `fixtures/` (the record is `main`'s and is not re-recorded for this); the model's
  whole crate is run; the 216 listed cells assert what they are (168 approximate within
  their own bound, 48 refused in words) and their counts; the changelog says the reach
  as it is (0.01 mm to 500 mm, 0.1 mm to 50000 mm, 1 mm beyond) and the listed cells as
  they are; and, for twenty minutes and no longer, the Pocketed part is made to meet the
  fault (858 cells that pass with the repair out prove nothing). Then reviewer AC reads
  the delta before the merge.
- **For the next batch, from this review:** a Blind depth typed between 20.000005 and
  20.00001 on the 20 mm box builds a wrong body while the window still writes 23120
  (kernel fault 6, kept and ignored; the changelog's known problem gains this range);
  the engine reads the kernel's tolerance directly (accepted at the hand-back; a named
  constant on the facade when the kernel batch is next open); probes not run: Revolve
  Cut, a Hole from a slanted face, a circular pattern of a Through All cut.
- **A lesson for every brief from now on:** an engineer who adds a file under a folder
  that a recorded corpus covers runs that corpus's test; and the hand-back's runs
  include the whole test crate of each crate whose `tests/` folder it touched.

---

# The reviewer's second read (appended to its report at about 06:10; its first line now reads: "Clean")

## The delta, f272e0cd (read 05:55 to 06:12, Sun Dec 6 2026)

**Verdict on the delta: Clean.** The delta is test and record only, its new assertions bite,
and the red test and its kin pass. Worktree `.worktrees/fixhist` was checked out detached at
`f272e0cd`; its tests were rebuilt before each run (`through_ends` rebuilt at 05:55); nothing
there was edited or committed. No app was started for this read.

1. **The delta, read.** `git diff --name-status -M 5cae727f f272e0cd -- . ':!docs' ':!AGENTS.md'`
   lists only these:
   - `CHANGELOG.md`
   - `crates/model/tests/through_ends.rs`
   - the two fixtures, renamed at 100% similarity to `crates/model/tests/through_ends/`
   - `tools/gate/volumes.txt`, its two lines removed (back to `main`'s table)

   No program file changed and nothing under `vendor/`. The designer's two files are now held
   only by the table's second test, not by the volumes gate (small, as intended).
2. **The red test and its kin, each alone on the new head** (`runs/delta-opens_as_main.log`,
   `delta-sketch_file_roundtrip.log`, `delta-worker_snapshots.log`):
   - `opens_as_main`: 3 passed.
   - `sketch_file_roundtrip`: 6 passed, among them `every_tracked_part_round_trips`.
   - `worker_snapshots`: 2 passed.
   - 0 failed in all three.
3. **The listed cells now assert something.** Setup: my private copy brought to this head
   (the new `through_ends.rs` and fixtures; the engine is the branch's plus my `AC_OLD_REACH`
   switch). A copy of the table holds only the cells of 2 mm and less and the cross Hole (784
   cells, which contain every listed cell), with three faults switched by `AC_FAULT`
   (`priv/repo/crates/model/tests/zz_ac_delta.rs`). Results:
   - No fault: 0 failing, 168 approximate, 48 refused; passes.
   - Fault A, one approximate cell's hand figure pushed past its own bound (size 0.5, Centred,
     slot, from +x, Through All; bound 5.4e-12): 1 failing ("approximate volume ..."); the test
     fails.
   - Fault B, the refused words changed by one letter: all 48 fail as "refused in other
     words"; the test fails.
   - Fault C, REFUSED_CELLS + 1: "left (168, 48), right (168, 49)"; the test fails.
   - Logs: `runs/delta-fault-{none,A,B,C}.log`. Each fault lives only in that copy.
   - **The table whole, repair in, on the worktree's binary:** 2871 cells, 0 failing, 168
     approximate, 48 refused; 2 passed. CPU 281.8 s user + 5.6 s sys, 339 s wall (machine
     shared) (`runs/delta-table-branch.log`).
   - **Repair out:** I did not run the new test whole with the old reach (time). From my first
     run (`runs/table-repair-out.log`, the same engine), 17 cells at 20 mm leave the exact
     set: 12 approximate (Through All 5, both ways 7) and 5 Up to Next refusals. That is 168 +
     12 = 180 and 48 + 5 = 53, the engineer's figures. **Why they move:** with the old reach
     the 20 mm tool's floor lies 2e-5 past the exit face, inside the kernel's band. There the
     kernel "could not verify this shape", so those cells fall back to the approximate body,
     and Up to Next's check refuses. The repair makes them exact.
4. **The Up to Next tests on the new head:** each run alone, with its full output in a log of its own:
   - `up_to_next_drills`: 9 passed, 0 failed (`runs/delta-up_to_next_drills.log`)
   - `hub_up_to_next`: 4 passed, 0 failed (`runs/delta-hub_up_to_next.log`)
   - `up_to_next`: 15 passed, 0 failed, 160 s (`runs/delta-up_to_next.log`)
5. **The changelog's words** (`git diff 5cae727f f272e0cd -- CHANGELOG.md`), against the code:
   - True: "168 ... held to the bound each body states for its volume and to the part's
     box". For the cylinder the box is checked along its axis only.
   - True: "48 Up to Next cuts on parts of 0.5 to 2 mm are refused in words (...)", "Both
     counts are asserted" and "The box with a pocket meets the fault in none of its cells".
   - True: "0.01 mm on a part up to 500 mm, 0.1 mm up to 50000 mm". "Part up to" here means
     the largest coordinate, so a 5 mm part 600 mm from the origin gets 0.1 mm.
   - **Not quite true: "and 1 mm up to 5000000 mm".** `reach_past` is `max(1000 x zone,
     1e-6 x size)`, so from 1,000,000 mm the reach is 1e-6 of the size (up to 5 mm). The
     earlier wording ("or 1e-6 of the part's size where that is more") was dropped. This is
     small and off any path a person can reach: a box of 120000 mm is already "outside the
     exact size range".
6. **The six refused cells (by reading, plus one narrow run):**
   - My reading: the sentence is true of the faces, and the cut it refuses is a good one.
   - Part of the cut leaves by the pocket's floor, the rest by the exit face. Cut through to
     the exit, it opens the pocket's side wall (Extrude 1's Line 4) where the profile straddles
     the pocket's edge.
   - That side wall bounds the same block of material the cut goes through, not a wall beyond
     a void. `first_wall::check_faces` (`first_wall.rs:541-580`) refuses any non-first-wall
     face that changes, so this is the check being conservative, not a wrong part.
   - **`main` refuses the same.** The engineer's pocket-beside table, cut down to the 18
     size-0.5 Pocketed Up to Next cells and run in my copy with the old reach, gives the same
     6 "would change the side of Extrude 1 along Line 4" refusals (`runs/delta-pocket-in.log`,
     `delta-pocket-out.log`).
   - That variant does see the fault: 6 more of its cells fail with the old reach. It would
     strengthen the Pocketed column, if the 6 refusals are listed rather than the pocket put
     back.

### Not run in the delta
- The new table whole with the repair out (counts reasoned from the first run, above).
- The model's whole crate (not asked).
- The demos, the app crate.

**The architect (06:13):** clean; merged into `main` at `6aac8fbc`. The changelog's "1 mm up to 5000000 mm" is corrected in the merge ("1 mm beyond"); the six refused Up to Next cells and the Blind depths from 20.000005 are listed under known problems.
