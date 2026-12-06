# `through1`: hand-back at `5cae727f` (received about 03:34)

## The hand-back, as received

Can this be merged: Yes

**Commits on `through1`, in .worktrees/v017:**
- c72dd0ed: kernel fault 6, a test only.
- eff55749: a merge of `main`, which brought in only the notes and the changelog.
- 5cae727f: the repair, the table, the fixtures, the volumes and the changelog.

No kernel source changed. `git log -S` found nothing that needs the reach to be small, and the commit message says so.

**Margin:** `reach_past(size)` = max(1000 × the kernel's zone tolerance for that size, 1e-6 × size). That is 0.01 mm up to 500 mm and 0.1 mm up to 50000. I chose 1000 zones because it is five times the kernel's widest known misjudging band (2e-3 mm, fault 5) and still well inside Up to Next's 0.1 mm and a Hole's 1 mm.

**Ruling 2 (13 places):**
- Changed: extrusion_end.rs:135 (Through All) and :175 (slanted Up to Face, which was max(1e-6·d, 1e-5)).
- Left, each with its reason:
  - first_wall 0.1 mm
  - hole +1 mm
  - span+2
  - LEAN_CLEARANCE 1e-3 (50 zones)
  - clip box +1
  - the drill's entry at 0 (coincident by design)
  - rib inset 1e-6 (a slice plane, not a tool end)
  - ROUND_ENTRY_LIFT 0.5
  - parallel.rs reach
  - Revolve Cut and Shell have no clearance of this kind.

**Ruling 3 table:** 2871 cells, 0 failing. 216 cells are listed as not exact: parts of 2 mm or less, and the Hole across the cylinder at 0.5 and 5000 mm. Any other cell that is not exact fails the test. With the repair out, 710 cells fail:
- By size: 0.5: 60; 1: 96; 2: 96; 5, 10 and 15: 126 each; 20: 80; 25 and up: 0.
- By end: Through All 235, both ways 240, Up to Next 235; Blind and Hole 0.
- The test on the designer's files also fails. With the repair in they read 23120 and 13257.167.
- I believe all six directions take digits3's half turn, since every cut into the part has a negative height. I did not confirm this with a log.

**Kernel fault 6:** floors 5e-6 to 2e-5 past the face leave the walls down to the floor. Blind on the 40×20×30 box today:
- 20.00002 deep: exact, 23119.99912, box 2e-5 below the part (wrong).
- 19.99998 deep: exact, 23120.00088 (right, a 2e-5 skin).
- 20.00003 deep: 23120 (right).

This is listed in the changelog as a known problem.

**What moved:**
- volumes.txt: two new lines, 23120.000000 and 13257.166941 (hand figure 4500π−880). No other line changed.
- Gate parts: 17 of 17 save the same bytes.
- No existing test expectation changed.

**Runs:**
- The table: passes.
- The 12 named model tests: 87 passed.
- Engine: 446 passed, 0 failed.
- App: 933 passed, 4 ignored.
- volumes.sh: 41 bodies as recorded.
- kernel_faults: 2 passed, 4 ignored.
- Demos v0.4, v0.23, v0.32, v0.33: PASS.

**Not run:** the other demos, the full workspace suite, and the app by hand.

## The architect's reading

- **The engine's change** (`crates/engine/src/extrusion_end.rs`, 35 lines) read by me: a
  named factor (`REACH_PAST_ZONES` = 1000) on the kernel's zone tolerance for the part's
  size, taken from the kernel's own `geom::tol` (the engine reads the kernel directly in
  several places already; the app and the view do not), used at Through All and at the
  slanted Up to Face. It is the rule of the brief.
- **The kept kernel case** (`c72dd0ed`, one test file of the facade, no kernel source:
  read by me, N-085): a slot whose floor lies 5e-6 to 2e-5 mm past the block's bottom
  keeps its walls down to the floor "with or without the half turn". So the kernel's
  fault does not need `digits3`'s turn; v0.34 escaped it by building the tool another
  way. That is the kernel batch's.
- **"Up to Next 235" cells fail with the repair out**, where the hand-back lists only two
  places changed (Through All and the slanted Up to Face): the reviewer says by which
  route an Up to Next cut meets the changed reach.
- **For the reviewer:** the sizes between 20 and 25; a small part far from the origin; a
  part of 600 mm (the zone changes at 500); the 216 cells listed as not exact (are they
  the same on `main`, and are their volumes right as far as they claim); whether any
  cell asserts within a tolerance of its own; what the table costs in CPU (2871 cells in
  the suite); the model's whole crate, which the engineer did not run.
- The engineer's process was noted as still having background work when it handed back;
  the branch head is `5cae727f` and the review is of that commit.

## Second hand-back, at `f272e0cd` (received 05:54), after review AC and the red test

through1 after review AC: Can this be merged: Yes

**Commits on `through1`:**
- 45c353c3: this round's work.
- f272e0cd: merge of `main` at 4d3d2aeb. No CHANGELOG conflict.
- Unchanged: c72dd0ed, 5cae727f. No change to `extrusion_end.rs` or anything under `vendor/`.

**Fixtures:** moved to `crates/model/tests/through_ends/`, and `volumes.txt` is main's again. Other folder walkers: `worker_snapshots` walks all of `crates/model/tests` (2 passed); `named_files` and `src/tests.rs` walk only folders they are given.

**Listed cells:**
- 168 approximate bodies: volume within the body's own stated bound; triangles inside the part's box, in f32 as drawn.
- 48 Up to Next refusals: held to "The exact build could not verify the Up to Next cut."
- Both counts are asserted.

**Pocket part: put back.** A pocket beside the cut failed 6 cells with the repair in. All are size 0.5, Up to Next, from +y and −y, every outline. Part 1×0.5×0.75; pocket 0.45×0.675×0.1 from 0.01 past the middle. Words: "Up to Next would change the side of Extrude 1 along Line 4 beyond the first wall. Choose Blind or Up to Face." All its other cells passed. That version is kept at `/private/tmp/claude-501/s/283008210176/scratchpad/triage10/probes/through_ends.pocket-beside.rs`.

**Changelog:**
- The reach as it is: 0.01 mm up to 500 mm, 0.1 mm up to 50000, 1 mm up to 5000000.
- 168 approximate within their bounds, 48 refused in words.
- The pocketed part never meets the fault.

**Runs:**
- Table, repair in: 2871 cells, 0 failing, 168 and 48.
- Table, repair out: 710 failing, 180 approximate, 53 refused; the designer's test fails too.
- `opens_as_main`: 3 passed.
- Whole model crate: run before the merge, because it was already running when your message came. 795 passed, 1 failed, 4 ignored. The one failure was `every_tracked_part_round_trips` on main's four damaged notes files. After the merge it passes alone (6 passed).
- `volumes.sh`: 39 bodies, all as recorded. It is 39, not 41, because my two lines left with the fixtures.

**Not run:** the engine and app suites (nothing they build changed), the demos, and the whole crate again after the merge.

**The architect:** the volumes table is 39 lines again (the two parts are held by the
table's own tests instead of by the gate's list: accepted). The six cells of the pocket
beside the cut (0.5 mm part, Up to Next, refused with words about a side "beyond the
first wall") are a refusal in words on a part half a millimetre across: listed for the
next batch with the kept test. To reviewer AC for the delta at 05:54.
