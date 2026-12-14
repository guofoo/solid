# Review BA of `areawait1` (Opus 5.5), 2026-12-14 04:07 to 04:33, on `085407b0`

Saved by the architect from the reviewer's hand-back message, unchanged. The reviewer could
not write a report file (the harness refused), so the message is the report. Its evidence
is in the session folder `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBA/`.

---

Clean by N-101. In the readout this branch repairs I found no wrong figure, no "updating..." that stays, and no loss of work.

# Review BA: areawait1, head 085407b0 (Opus 5.5, 04:07 to 04:33, 2026-12-14)

- **Where:** `/Users/edwardtan/git/solid-new/.worktrees/reviewA`, detached at `085407b0`. `git status --short` was empty before and after.
- **Evidence:** in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBA/`. The house tooling would not let me write `report.md`, so this message is the report.
- **Builds:** release app and remote client rebuilt at the head (04:08, 24 s), and again after the put-back (04:28, 4 s).
- **Windows:** all hidden, 1320x900, each with its own data and lock folders, each on a copy of the part.

## The change
`git diff 735e5d9c..085407b0` touches:
- five lines in `State::measure_readout` (`app/src/combine.rs`);
- `app/src/refresh/tests/sketch_area.rs` and its `mod` line;
- `CHANGELOG.md`.

The new check runs before the `sketch_readout` cache and before `display_profile`. `refresh_measure` is the only reader of `measure_readout`, and `sketch_area_note` is the only writer of "closed outline, area".

## Replay of the known fault (`replay.py`, `replay.txt`)
Nine starts: mixed, bothlong and bothsplit, three each. Each start:
1. Select Extrude 3 and wait for its exact volume (3600, 3600, 1980).
2. Select Sketch 3 and sample at once: at least 32 samples, and until it settles.
3. Go back to Extrude 3 and forward to Sketch 3 five times, sampling each from the click until it settles.

Every area figure anywhere in the UI dump was counted.
- **0 wrong figures** in 468 samples.
- 112 samples said "updating..." with no figure. All other samples gave the right figure (1200, 1200, 660).
- All 54 final readings were right: 9 first selections and 45 returns.
- Every first selection began with "updating...".

An earlier attempt of mine (3 windows) took only a fixed 32 samples. On bothsplit, all 32 still said "updating...". The next selection settled at 660, so this was a slow answer on a busy machine (load 27 to 31), not a stuck one. After that I sampled until it settled.

## Put-back
Done with no run and no window using the tree.
- `git apply -R` of the combine.rs hunk made the file identical to `735e5d9c`.
- `refresh::tests::sketch_area` then **failed on content**: "64 cells, 24 faults", 22 s (`ruleout-sketch_area.log`).
- The 24 are every "before" cell of the six referenced cases, for example:
  - "Mixed Open before: 1 closed outline, area 540 mm2"
  - "BothSplit Open before: … area 1200 mm2"
  - "Conflict Open before: … area 144 mm2", a figure where a failure is right.
- No fault came from a wait running out.
- I re-applied the change. `git status` and `git diff` were empty at 085407b0, and I rebuilt the app before the demos.

## Side steps
On every window, the right figure was taken from Extrude 3's built volume / 3, read after the probe.

**1. Does "updating..." ever stay?** No.
- **bothsplit** (`side-edits-bothsplit.txt`; 660 is right at open):
  - Extrude 2 depth 40 → 10: about 206 readings of "updating...", then 1200 (volume 3600).
  - Undo → 660 (volume 1980). Redo → 1200.
  - Undo and Redo pressed back to back → 1200.
  - Undo, Redo, Undo back to back → 660.
  - A superseded figure (660 or 1200) never showed.
- **mixed**, same sequence: 1200 throughout, never 540.
- **Hide and show Part 1**, the support part: "updating...", then 660.
- **Hide Part 2:** the sketch cannot be selected while hidden. Shown again: 660.
- **Delete Cut 1** (the "Delete 3" button): 1200, and the volume 3600 agrees. Undo → 660.
- **Failed support** (Extrude 1 draft 60°): 13 readings of "updating...", then "Sketch 3 waits for Extrude 1, which failed: …" with no figure. Undo: 15 readings of "updating...", then 660.
- **Roll back below the sketch** (to before Cut 1): selecting Sketch 3 ends the rollback and gives 660 at once.
- **Roll back above it:** refused ("There is no body before Sketch 3"). A rolled row returns RolledBack before the new check anyway.
- **Edit Sketch entered at once on open:**
  - mixed: 159 readings of "updating...", then 1200.
  - bothsplit: 127 readings, then 660.
  - After an upstream edit, with Edit Sketch entered at once again: right each time, and also after Finish Sketch.

**2. Is the pending test enough?** I found no moment out of pending with an older pose in hand. From reading:
- `refresh_document` calls `mark_pending` and submits the job before it refreshes the panels or `refresh_measure`.
- The sketch's OnPlane/OnFace recipe carries the revision, so every edit clears `finalized` for it.
- A job made by a selection keeps a sketch that is in flight.
- History rows hold a sketch only when it failed (`document/history.rs`, about line 125), and a failure is shown first.
- On windows, Undo and Redo pressed quickly showed only the right figure or "updating...".

One state I know only from reading: with `SOLID_ENGINE=mesh`, `refines()` is false, pending is never filled, and the readout is as before. That is off the demo path.

**3. The cache.** During pending the editor writes the file's figure into the cache, but the gate is read first (the table's Mixed/Open cell). When the answer comes:
- if `remember` takes a new pose, the cache is cleared;
- otherwise the exact answer sets `sketch_frame`, which calls `refresh_sketches` → `refresh_edited_sketch`. That rewrites the cache from the solved pose before `refresh_measure`.

The windows above showed no stale figure after Finish Sketch.

**4. The table's figures, by my own arithmetic.**
- Mixed Open: the edge is whole, 100 × 12 = 1200. The window volume 3600 / 3 agrees.
- BothSplit Open: an r5 notch at x = 10 cuts −50..50 into 55 and 35. The nearer piece gives 55 × 12 = 660 (1980 / 3).
- Conflict, the conflict case:
  - Plate 60: the edge is at x = 30, so a corner fixed at x = 20 cannot be 20 from it, and the solve fails.
  - Plate 80: 40 − 20 = 20 holds, so 12 × 12 = 144.
- All three agree with `area()` in the test.

**5. Other readers of the same slot.** There are none besides Properties.
- Edit Sketch's area slot is the same label.
- The bar for a selected sketch gives notices and no area.
- Measure, sections and patterns do not read it.
- In Edit Sketch the bar and Properties can say "Length 2 = 45 mm (reference)" while the area slot says "updating..." (`inv-label/0822,581`). That is a length, already listed and ruled as `editwait1` (N-323).

**6. The changelog lines against their evidence.**
- The first line matches my windows and the table.
- The lines on the 45 mm label, the label kept at 45, Width 45, and (−5, −6) match `inv-label/{0822,581,1ready,2822,581}` and `inv-width/{0566,527,1ready,2566,527}`, which I opened.
- I did not reopen the frames for the 5/22.5, 20/75 and 1620/3600 lines.
- Remark, not a wrong figure: the "volume 0 mm3" line rests on `marked.solid`, whose reference length was written into the file. The line does not say whether a person can reach that state with the app's commands. N-323 already asks `relzero1` to find out.

## Runs
All on 085407b0: serial, release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, times from `date`.

| Run | Result | Seconds |
|---|---|---|
| `refresh::tests::sketch_area` | 1 passed, 64 cells | 48 (incl. build) |
| `combine` | 31 passed, 1 ignored | 13 |
| `readout` | 4 passed | 2 |
| `measure` | 54 passed | 927 |
| `refresh::tests::bar_history` | 1 passed | 0 |
| `refresh::tests::bar_fit` | 11 passed | 9 |
| Put-back `sketch_area` | failed as expected, 24 of 64 cells, on content | 22 |
| `tools/gate/demos.sh demos/v0.21.sh demos/v0.34.sh` | "demos: 2 passed, 0 did not" | 238 |

## Windows
I started 19 hidden windows: 3 in the first replay, 9 in the replay, 1 to read `help`, 3 for edits and states, 1 driven by hand (rb1), 2 for the editor.
- Every one was ended with `solid-remote N quit` and confirmed gone with pgrep.
- The demo script ends its own windows, and no `solid` from this worktree is running.
- One helper shell script of mine crashed (exit 139: its wait loop read /dev/zero). The app it had started (pid 63084) was unaffected; I drove it by hand and quit it.
- Nothing was killed.

## Of main
Nothing new.

## Not run
- `health_table` (as the brief said), the whole suites, and the other demos.
- Selecting the sketch by keyboard: ArrowDown in the tree did not move the selection.
- Selecting it by a click in the view: not tried, because the sketch lies under Extrude 3's body.
- Two sketches following the same edge with the other one selected: reading only.
- A long upstream build: beyond this machine's load delays of up to about 250 readings.
- A referenced sketch whose support turns non-exact: reading only.
- Suppressing the support: Cut 1 has no Suppressed box. A failed support and a deleted one were tried instead.
