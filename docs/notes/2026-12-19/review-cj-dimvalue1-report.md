<!-- Review CJ of dimvalue1 round 9 (Opus reviewer's hand-back, its only copy), saved by the architect 2026-12-19 on arrival. -->

Clean

# Review CJ of dimvalue1, round 9: trial 125d6a1a (main 1e969ec2 + dimvalue1 3050d3aa)

**This message is the only copy of the report.** The write of `report.md` to my folder was refused ("Subagents should return findings as text"), and as the brief says, I did not work around it.

Reviewer: review CJ (Claude, Opus 5.5). I wrote none of this code. The brief is `docs/notes/2026-12-19/review-cj-dimvalue1-brief.md`.
Folder: /private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cj/
Private copies were made with `git archive`: `trial/` (untouched), `main/`, and `work/` (the trial plus one test I appended, used only for the take-outs). Nothing in the shared checkout, any worktree or ../mp was edited. Nothing was committed. Times below are from `date` (PST, 2026-12-19).

Verdict: no finding. I saw no stored number changed by a visit with no typed text, no typed text lost, and no input taken during a wait. Nothing I saw belongs to the N-519 class ("a number written or kept wrongly because of how Size and Value share a text").

## How the windows were driven

- Every window was the trial's (or main's) release `solid`, started with `MAKEPAD_HIDE_WINDOWS=1 --remote <file>.solid` and a private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` under my folder. Each was driven with `solid-remote` and ended with its `quit`.
- `quits.txt` has 458 lines: 413 trial windows and 45 main windows. Every one ended with remote quit, exit 0, and the process gone (pgrep). `pgrep -x solid` at the end: 0 of mine.
- The number on disk was read from the saved `.solid` file, written by the end itself (Save) or by a Save afterwards.
- How a worker was seen: by polling the bar for "Solving sketch" from the end key until settled. The thread pool's counters and `cpu` turned out not to count workers, so I did not use them.
- The harness's six exact specimens solve before my first poll. For the worker column I therefore used inflated copies: the same file with 140 free circles added. That takes the sketch past `dimension_edit::large` (64), so every write goes through `spawn_sketch_edit`. I got the specimens from a test I added to the work copy (`cj_dump_specimens` in numbers.rs), so they are byte for byte the harness's. The inflated copies differ only by the circles.
- Fixtures:
  - `fix/twofile.json`: the fifth read's two-dimension file.
  - `precision(n)`: that file with distance 42.059481736 and diameter 2.000000268, plus n = 2 or 200 free circles.
  - `fix/<Kind>.solid`, `fix/<Kind>-big.solid` and `own/*.solid`.
- Scripts in `scripts/`: `cj.py` (the driver), `replay.py`, `harness.py`, `side.py`, `own.py`, `changelog.py`, `refresh.py`, `twoasks.py`, `shell.py`, `owed.sh` and `takeouts.sh`. Every cell is a row in `results.tsv`.

## 1. The eighth read's two findings, replayed (trial, 11:43–11:44; 44 cells, all 44 as the law says)

**Finding 1** (12 cells): Back in Value, then Back in Size, then each end. The ends were Return, Tab, a click away, the Save button, Cmd-S and Escape, on n=200 and on n=2.
- Every cell kept 42.059481736 on disk, with "Solving" seen 0 times.

**Finding 1, variants** (12 cells): 7 typed in Value and taken out. Then, in Size: Back, Delete, a 7 typed and taken out, or a 44 typed and undone. Then Return, or Save on n=200.
- Every cell kept 42.059481736.

**Finding 2** (20 cells): the standing draft 42.059482. The bar offered it as `Size has “42.059482”. Press Return to use it, or Escape to keep 42.059482.`
- Return, Tab, click, Save and Cmd-S each wrote 42.059482. On n=200, "Solving" was seen 7–8 times per cell.
- Escape kept 42.059481736.
- Draft 44 wrote 44 (Return and Save).
- The full draft "42.059481736" (Return or Save) kept 42.059481736, with "Solving" seen 0 times: an equal number, so no worker.

**Main** (16 windows; all agree with what report8 says main does):
- Finding 1 (Back-Back and the remove-Delete variant, Return and Save, n=2 and n=200): kept.
- Finding 2: main offers no draft. The shown draft and draft 44 both keep 42.059481736 (Return and Save).

## 2. The engineer's table against windows

The table is `docs/notes/2026-12-19/dimvalue1-round9-evidence/round9_numbers.tsv` (6,762 rows).

**Trial, inflated specimens (84 cells).**
- Layout: 14 templates × 6 kinds (Distance, Length, Angle, Negative angle, Radius, Diameter). The ends rotate over Return, Tab, Click, Save, Shortcut and Escape.
- The templates: no draft, the shown draft or another draft, crossed with the operations. Those are Back, Delete, a digit typed and taken out, other text, Undo, Back-Back, and Size-only operations.
- The number in the file: **84 of 84 agree** with the table's `change` column, and each is what N-519 gives.
- Whether a worker started: **80 of 84 agree**.
  - The 4 that do not are Diameter cells that wrote a number with "Solving" seen 0 times: `hb-Diameter-7-None-Return`, `-8-Shown-Tab`, `-9-Shown-Click` and `-13-Other-Return`.
  - The Diameter solve on this specimen finishes before my first poll even with 140 circles. In a large sketch the worker is the code's only path to a write, and the numbers written are right.
  - So I read this as a limit of how I observed, not a disagreement in behaviour. The worker column for Diameter was not observed.
- For Distance, Length, Angle, Negative and Radius (70 cells), workers were seen to start or not, and all agree with the table.

**Trial, exact Distance specimen, not inflated (14 cells).**
- Numbers: **14 of 14 agree**.
- Workers: could not be seen, because the solve finishes before the first poll. That is the only reason these rows say DISAGREE, in the worker column of `results.tsv`.

**Main (28 cells).** Distance and Angle, inflated, against the table's `main` column: **28 of 28 agree**.

**In all:** 126 cells were done in windows, 98 on the trial and 28 on main. The number agrees in 126 of 126. The worker column could be observed in 84 trial cells and agrees in 80; the 4 others are explained above.

**Not done in windows:**
- The Cut and Paste rows: they use the owner's system clipboard.
- The Close-then-Cancel rows: on an untouched document Close ends the app, which is an end other than remote `quit`.

## 3. Take-outs, each put back alone in `work/` and restored

How each was run: `cargo test --release --offline -p solid` with the ask-ends filters, after `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Log: `takeouts.times`, where `NOT RESTORED` occurs 0 times. After the last restore, `diff -q` of every .rs in `work/` against `trial/` shows only my appended test in numbers.rs.

**t1-touch (round 9, repair a).** Puts back `self.s.panel_text.touch(key);` in the Size branch of `ask_exit`. Exit 101, 255 s, 2 passed, 7 failed.
- `empty_deletions_keep_the_distance` panicked at numbers.rs:351:5: left `(42.059482, 1)`, right `(42.059481736, 0)`.
- Each of the six tables panicked at numbers.rs:315:5 with "180 red of 1127". First red row, for example: `Distance None [(Value, Back), (Size, Back)] Some(Return): saved 42.059482, expected 42.059481736, workers 1`.

**t2-adopt (round 9, repair b).** Puts `adopt_size` back to `value.change(&value.given, draft, false)`, without `offered`. Exit 101, 245 s, 2 passed, 7 failed.
- `offered_size_writes_the_distance` panicked at numbers.rs:364:5: left 42.059481736, right 42.059482.
- Each table: "180 red of 1127". First red row, for example: `Distance Shown [] Some(Return): saved 42.059481736, expected 42.059482, workers 0`.

**t3-noowner (round 8).** The eighth read's `noowner.diff`, which stops Save from owning the ask. Exit 101, 11 s.
- `bn_seven_save` panicked at ask_ends.rs:100:5: "BN seven Save: 8 of 8 cells red".
- Its first lines: `RED Value Save second=false: wait was "Solving sketch", expected "Solving sketch — click and typing not taken, please try again."`, then `second ask was true, expected false`, then `first write kept was false, expected true`.

**t4-norecord (second merge).** The eighth read's `norecord2.diff`, which bypasses the record and exempts "0". Exit 101, 9 s.
- `untouched_ask_preserves_the_stored_digits_on_disk` panicked at ask_ends.rs:689:17 with "AtOnce Some(Return)": left `Some(12.345679)`, right `Some(12.3456789)`.

**Restored run:** exit 0, 11 passed, 0 failed, 240 s (12:43:36–12:47:36).

Each repair's test fails with that repair taken out.

## 4. One step to the side (what I added; all on the trial, all as the law says)

**What counts as typed, across the two fields (26 cells, plus 2 drag cells)**
- Wrote the number:
  - An a11y replace with the same digits, in Value and in Size: 42.059482.
  - `ui type` of the same digits: 42.059482.
  - The same digits typed by keys, then Return or Save: 42.059482.
  - `set_value` with the same digits: 42.059482.
  - `set_value 44`: 44.
- Kept 42.059481736:
  - Replace by 44, then Undo.
  - Focus hops (Return, Tab, Save, Click) ending in Size.
  - 7 typed in Size and taken out in Value; 7 typed in Value and taken out in Size.
  - Drag selections, then Delete or Back.
- Refused, stored number kept: 7 typed only in Size, then Value emptied.

**Drafts (27 cells)**

| Draft, and what was done | Result |
| --- | --- |
| "abc" (Return, Escape, Save) | refused, kept |
| "44 ", "44 mm", "44mm", " 44" | wrote 44 |
| "42.059482 ", "42.059482 mm" | wrote 42.059482 |
| "42.059481736 ", "42.0594817360" | kept, no worker seen |
| "1 in" | wrote 25.4 |
| "42.05948173600001" | wrote it |
| draft 44, then 45 in Value | wrote 45 |
| draft 44, then "4" | refused (constraint conflict, "Conflicts with Vertical…"), kept |
| Value emptied with Back, each draft | wrote the draft |
| draft 44, then the shown digits typed | wrote 42.059482 |
| shown draft, then the full digits typed | nothing written |
| shown draft, then 77 typed and undone | wrote 42.059482 |
| draft 44, then Cmd-Z in Size | Size stayed 44, wrote 44 |
| draft 44, Size cleared | kept |
| Escape, then the ask reopened (both drafts, Return and Save) | kept; the reopened ask offers no draft |

In the "draft 44, then 4" cell my own expectation was wrong: the constraint conflict makes keeping the stored number right. It is not a finding.

**The wait (10 cells)**
- The seventh finding (6 cells): Value or Size × the button or Cmd-S, plus a second Cmd-S.
  - On disk: [44, 2.000000268]; the first write stands.
  - An a11y `set_value` during the wait was refused with "Solving sketch — typing not taken…".
  - The reply was "Your click and typing while the sketch was solving were not taken. Distance 1 = 44 mm…", and no second ask was offered.
- Press across the wait (4 cells): Fit or the field pressed before Return and released during the wait. On disk: [44, 2.000000268].

**My own numbers (81 windows, files I made)**
- The files: Len7 7.000000449; Ang0 4e-07; Ang12u 1.23e-05; Ang180 179.9999996; Neg0 -4e-07; Neg180 -179.9999996; Rad3 3.3333333333; and Pair, a distance of 99.9999995 with a diameter of 6.6666666666, each worked in turn with the other untouched.
- Each file had 6 untouched ends, the shown text typed, and Back-Back with Return and with Save.
- Every untouched end kept the digits. Typed text was written, including 0, 180 and -180. The second dimension always kept its digits.

**Two asks in a row (18 windows).** Text typed in the first ask went into Distance with the click. The second ask was never offered it, and its Size was empty.

**A refresh between typing and Return (12 cells).** Wheel, hover, the Marks toggle, Fit and Shaded, in Size and in Value. The typed 44 was written in 12 of 12.

**shellmesh1 (2 windows).** A Shell with two faces open: a box 40×20×30, thickness 2, top and right open. Volume 6216 mm³ on both trial and main. Hand figure: 24000 − 38·18·26 = 6216.

**Counts:** 26 typed, 2 drag, 27 drafts, 10 wait, 81 own numbers, 18 two-asks, 12 refresh, 2 shell, and 10 calibration windows. Two probes were reworked and rerun OK (size7-valueback and drag-nothing-delete); their first ERROR rows stay in `results.tsv`.

## 5. The changelog's sentences, each tried in a window (12:03–12:04; 19 cells, all as written)

- **Keeping digits (12.3456789), 11 cells:**
  - Kept: untouched; Back or Delete in either field; a digit taken out; Undo.
  - Typing 12.345679 in either field wrote 12.345679.
- **Taking Size, "Size has 18"** (placing Length 2 = 20):
  - Return wrote 18, Escape kept 20, Tab wrote 18.
  - The other dimension, Length 1, kept 10.12345678.
  - Changing tools clears Size.
- **Escape lets go:** Size is emptied and Value shows the stored value. A later Return in Size carries nothing.
- **One text:** text typed in Value shows in Size, and Tab takes it.
- **A refused value:** -3 stays in both fields, selected in the field that sent it.
- **The still-open sentences, both seen:** clearing Size shows the stored number in Value; clearing Value empties both.

## "main has it too", kept apart

There are no findings, so nothing is shared with main. For the record, main differs from the trial where report8 says: it has no rule for the second field's draft, so it offers none and keeps the stored number. That is what round 9 adds, not a fault of the trial.

## Owed runs (trial copy; release, offline, CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4; one at a time)

| Run | Exit | Passed | Failed | Ignored | Seconds | Started |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| the seven guards | 0 | 47 | 0 | 0 | 101 | 11:50:37 |
| `dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: deferred_input::` | 0 | 542 | 0 | 0 | 975 | 11:52:18 |
| `editor_entry:: edit_gate::` | 0 | 54 | 0 | 0 | 1381 | 12:08:33 |
| viewport crate | 0 | 143 | 0 | 0 | 8 | 12:31:34 |
| `tools/gate/demos.sh` v0.5, v0.8, v0.10, v0.12, v0.22, v0.30, v0.31 | 0 | 7 | 0 | — | 167 | 12:31:57 |

Builds, all exit 0:
- Trial app: 11:34:35–11:38:45.
- Main app: 11:38:56–11:43:12.
- Work copy test build and dump: 11:44:56–11:49:37.

## Timebox (N-519)

No fault was found, so nothing of the class "a number written or kept wrongly because of how Size and Value share a text".

## Probes not run

- The table's Cut and Paste rows (they use the system clipboard).
- The Close-then-Cancel rows (they end the app by something other than remote quit).
- IME composition, physical keys through the OS, and Save from the native menu bar. All input went through the remote client's `key`, `ui type` and `ui act`.
- The worker column for Diameter and for the 14 exact-specimen cells: the solve finishes before the bar can be read. Their numbers were checked.
- The table's other 6,636 rows.
- Whole crates beyond those listed above, the volumes table, and demos other than the seven changed ones (not owed by this brief).
- The `cj_dump_specimens` test exists only in my private `work/` copy. It is not part of the branch.
- `report.md` was not written: the write was refused.
