# Review DX of `rebuildsay1` (`20f88467`, on the trial `45128299` against the batch `28e2667e`): the report (Opus), 2026-12-23

Saved by the architect from the reviewer's hand-back as written (a fresh Opus reviewer, 2026-12-23 01:12 to 01:58; the brief is `docs/notes/2026-12-23/review-dx-rebuildsay1-brief.md`). Its probes, tables and logs are in `review-dx-rebuildsay1-evidence/`. The architect's reading is decision N-731.

---

Clean

Review DX of `rebuildsay1` (`20f88467`), done on the trial `45128299` in `.worktrees/new/reviewQm` and compared with the base `28e2667e` in `.worktrees/new/trialB`. I worked from 01:12 to 01:58 PST on 2026-12-23 (times from `date`). Everything I made is in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dx/`, called "the folder" below.

I found no loss of work and no wrong part or number. Every take-out the engineer reported goes red again in the same place, and goes green once restored. Every probe one step to the side of the width and of the button holds. The guards miss four constructions, but none of them exists in today's code, so a person sees no panel move that the table says stands still. Those four are listed under item 3, and the points for the architect come after the findings.

## Findings against the branch
None.

## Faults the branch leaves as it found them (not findings against it)
- **A worker failure with no preview gives wrong advice in Properties.**
  - Where: a Fillet row (and, by the code, any Fillet, Chamfer, Hole, Shell or sketch row). The display worker stops before the row has a preview, so it gets the plain error "The display refinement worker panicked".
  - What Properties reads: "The display refinement worker panicked. Press Use Pick, then click the new edges. Shift-click to add a reference, then press Return or Use Pick".
  - Why: `may_be_lost_reference()` treats a plain error of unknown kind as a lost pick (`app/src/commands/repair.rs` lines 48-63 and 132).
  - Evidence: probe f in `item3-button.txt`.
  - The branch changes none of this code, so the base reads the same. I did not run it on the base.
  - A person reaches it only when the worker really stops, and no app command makes that happen.
- **The status line keeps "Rebuilding Part N" after a rebuild settles approximate again.**
  - Seen in a window after Rebuild beside Watchdog ("Rebuilding Part 2" stays), and in the probe after a second WorkerStart.
  - Time's Rebuild did the same before this branch. I did not run the base.

## Points for the architect (not findings)
- **The hooks are now compiled into the release binary.** `crates/engine/src/display_worker.rs` drops `#[cfg(test)]` from `panic_in`, `fail_start`, `fail_test_job` and the spawn wrapper, and adds two public `#[doc(hidden)]` functions. The brief allowed "the one question in crates/engine"; this goes past that. Details in item 5.
- **One constant is left behind in `readouts.rs`.** Frame 1 now reads the row's live `spacing`, but the check after drawing (`actual_state_slot_w`, about line 289) still uses the constant `REBUILD_SPACING`. The theme's spacing is 4, so both agree today; it is a latent second copy of the figure.
- **A press that arrives while the build is pending starts the build once more.** Builds revision goes 3 to 4; the document revision and its saved state do not change. Harmless.

## 1. First run, on the trial
- **Run**: started 01:12:45; app-test runs on the machine before it: 0; load 4.85 / 6.82 / 8.07 with 80% of the CPU idle.
  - Command: the 25 filters of `app-source-guards.txt` plus `mass_properties::`.
  - Result: exit 0, 187 passed, 0 failed, 786 s of test time, 842 s wall.
  - This includes 7 tests of `tests::new_features::` and 47 tests matching `mass_properties::`.
  - Log: `run1-guards-massprops.log`.
- **The join**: no guard went red. The batch changed `ops.rs` and the engine since the branch was cut, but no facade or engine sentence differs from its row. The batch's only new text literal in those files is `ShellCovered`, a feature refusal.
- **Engine**: `cargo test -p solid-engine --lib -- approximation display_worker`, started 01:31:49: exit 0, 9 passed, 19 s wall (`run4-engine.log`).

## 2. The engineer's take-outs, redone (each alone, restored with `git checkout`)
Logs: `takeout-*.log` and `guard-probes.txt`.

The guard take-outs (3a to 3e) need no build: the guard reads the sources when it runs, so I edited the source and ran the built test binary. Each took about 0.1 s and the runs on the machine were 0 before each. The script logged 1 because its own shell line holds the binary's path.

| Take-out | Started | Exit | Panic line |
| --- | --- | --- | --- |
| T1: padding back to 12 | 01:30:08 | 101, 6 of 1476 rows | `[win=1320 \| first-frame Rebuild padding=14] … position_heading f1=548.0 f3=605.6, expected 605.6` |
| T2: `exact_worker_failed` returns false | 01:30:32 | 101, 3 failed | `new_features.rs:129: assertion failed: mesh.exact_worker_failed()`, plus `[win=483 \| real WorkerStart] WorkerStart: rebuild button is hidden` |
| 3a: Watchdog reworded | 01:27:20 | 101 | `approximation.rs:70: Approximation::Watchdog text differs from SETTLE_OUTCOMES` |
| 3c: literal FinishDetail and WorkerStopped | 01:27:21 | 101 | `approximation.rs:81: Approximation::FinishDetail("probe literal finish detail")` and the WorkerStopped one |
| 3c: new facade sentence in `blend_failure` | 01:27:21 | 101 | `ops.rs:556: facade blend_failure FinishDetail "the {size} mm {what} hit a probe facade failure"` |
| 3b: reason in a binding | 01:27:22 | 101 | `Approximation::Explained(why) -> "a binding wrapped later for {n} sides"` |
| 3d: format with short words | 01:27:22 | 101 | `unsupported("more than {n} faces")` |
| 3e: Markdown | 01:30:59 | 101 | `left: [… "density_source", "probe_md"]` |
| 3e: template outside `layout.rs` | 01:31:13 | 101 | `[… "probe_ext"]` |

- **Green after restoring** (01:57:22, runs before: 1): exit 0, 6 passed, 27 s wall (`run6-restored.log`). The six are the settle table, the settle guard, the wrap guard and the three Rebuild tests of `new_features`.

## 3. One step to the side
Probe sources are in `probes/`; the probes exactly as run are in `probes/probes-as-run.diff`. Probe runs:
- started 01:27:45, runs before 0: exit 0, 3 passed, 53 s;
- started 01:29:38, runs before 0: exit 0, 2 passed, 10 s.

### The width
Table: `item3-width.tsv`.
- **Method.** For each case and each window width (483, 1320, 1600) I searched for the boundary where three lines grow past 74 px. I did it three ways: the truth (the button already measured before the text is set), a fresh panel's first frame, and its third frame.
- **Cases**: the theme, padding 0, padding 30, a fixed width of 90, a margin of 10 + 10, the label "Rebuild the part", and the label "Go".
- **Result**: truth, frame 1 and frame 3 are equal in all 21 rows. No text is clipped within 4 steps of any boundary.
- **Cost, in counts** (`item3-width-cost.txt`). `rebuild_width_now` runs on every draw: 10 calls in 10 draws. It takes its slow path (reading the padding and laying out the text) once, on the first draw, and never again, including after the button is hidden and shown. The width is cached for the life of the panel.

### The button
Files: `item3-button.txt` and `item3-button-rollback.txt`. The worker is the real `DisplayWorker`.
- **A second failure after the press**: the button comes back beside "the exact worker could not start". Pressed again, the build settles exact.
- **Pressed while pending**: no change to the document.
- **Document unchanged by the press**: across three presses the revision stays 56 and `is_modified` stays as it was.
- **Undo after the presses** undoes the creation of the Fillet, the last edit; the press added no undo step. Redo brings it back and it settles exact.
- **Rolled back above the Fillet**: no button, and Properties reads "Rolled back. Roll Forward to measure this feature". With Box 1 selected there is no button either.
- **The engineer's no-preview statement is confirmed**: no button in Properties, the tree row reads "Fillet 1 (failed)", and Ctrl+B replaces the stopped worker (`stopped()` goes from true to false) and settles exact. The menu offers Rebuild on every row of a part unconditionally (`tree_menu.rs:143`) and sends the same command. One correction to how the engineer worded it: Properties shows the refusal with the wrong Use Pick advice (see the faults above), not the refusal alone.

### The guards
Table: `item3-guards.tsv`.

| Step | Caught? |
| --- | --- |
| A new `Approximation` variant | Yes |
| A literal reason made in `shell.rs` | Yes, with its line |
| One word changed after `{size}`, `{at}` or `{what}` | Yes (the pieces are matched in order) |
| A reason passed into `Explained` through a function parameter | No |
| A facade sentence in a function the scan does not name | No |
| `Labelbold{width: Fill}` (a Label-derived widget of the platform; templates are only resolved inside `app/src`) | No |
| `PropertyNote{width: 120}` (fixed width, so it wraps but is not counted as full width) | No |

None of the four uncaught cases exists in today's code: the only non-literal reasons are traced bindings and ShellDetail. So none is a finding. One related thing, not part of this branch's law: Captions (`Label{width: 62}`) are fixed-width labels in `property_scroll` that are not in the table. I did not check whether any of them wraps.

## 4. The table against the panel
Table: `item4-table.tsv`. Documents built with the model's commands and the real engine, put into the app, and read at 483, 1320 and 1600.
- **FinishDetailChamferVarying is reached** by about.rs's flat Loft with a Fillet of 2 and a Chamfer of 1. Its text equals the row word for word, and it takes 4 rows against the row's 4 at all three widths.
- **The NoRoom sentence is reached only as a failed body**, never as "approximate:". The document is a 20 mm cube with a Fillet of 2 and a Chamfer of 3 on the tangent chain (also 1 and 1.5, and 3 and 4). It reads "The exact kernel reports that the 3 mm chamfer does not fit: …" in 8 rows inside the failed slot of 8 rows, so nothing moves. The table's FinishDetailNoRoom row is the "approximate:" form of that sentence; no document of mine made that form.
- **The corner-fillet cubes reached no row.** Fillets of 6, 9, 9.99 and 10.5 on a corner, and of 15 on an edge, all built exact. A fillet of 25 is refused as a finish width.
- A third new row was not reached in the time.

## 5. The two hooks on `DisplayWorker` (for the architect to rule)
- **Who can call them**: any code holding a `DisplayWorker`, since both are public. Today only the app's tests do (`new_features.rs` and `settle.rs` 2150-2151); no production code, remote command or document reaches them. The remote drives only the UI.
- **When nobody calls them**, behaviour is unchanged. What changes is what the production binary contains:
  - one atomic compare-exchange per body per stage (`fail_test_job(1)` and `(2)`), and one swap per refiner start;
  - the `panic!("test: display build panicked")` code itself.
- **Could the engine's own tests have held it?** They already reach the private atomics under `cfg(test)` (`a_failed_refiner_start_marks_the_batch_and_allows_the_next_start` and others). The app's tests cannot, because the engine is compiled for them without `cfg(test)`. A cargo feature, like the existing `testtime`, enabled only for the app's tests, would have kept the hooks out of the release binary.

## 6. Windows, hidden
All windows ran on the trial's release build. Build started 01:32:16: exit 0, 9 s (`run5-build.log`). Log: `win/windows.txt`; output: `win-run2.out`.
- **Watchdog document** (`s2-shell-5row-all`, `SOLID_TEST_HANG_SECONDS=1`, row Shell 1), at 483, 1320 and 1600:
  - The Watchdog text sits beside Rebuild, which is 58.17 px wide.
  - At 1320 and 1600, the first poll that saw Rebuild already had the position heading at its settled 605.6 (it moved from 548, three rows), and three later reads stayed at 605.6.
  - At 483 the heading leaves the visible area once the text grows, so its y could not be read after the settle.
  - The Rebuild button was pressed with the remote's `click`. Each time the button went, the text read "checking exact geometry …", the status read "Rebuilding Part 2", and the panel settled again beside the button.
  - The Properties area of `watchdog-1320-settled.png` differs from the engineer's `r2-time-rebuild-settled.png` by 0 px. Before and after Rebuild, the only differing pixels are the button's own (x 1242-1299, y 462-483).
- **Ordinary document** (`s2-ordinary`, row Part 1), at three widths: settled with an empty `build_state` and no button. The Properties area of `ordinary-1320` differs from the engineer's `r2-law1-ordinary-settled.png` and `law1-ordinary-settled.png` by 0 px.
- **How each window was ended**: watchdog-483 (pid 79934), -1320 (83149) and -1600 (85621), and ordinary-483 (86881), -1320 (87089) and -1600 (87298) were each ended by the remote's `quit` (rc 0, process exit 0, pgrep empty afterwards).
- **A first attempt hung, and how I ended it.** Window pid 28117 opened at 01:32:39. My script misread the remote's JSON, so the settle it waited for was never seen and it polled for 20 minutes, with no wait bound low enough. I did not kill anything. I moved `target/release/solid-remote` aside for a moment so the script failed out by itself, moved it back (both done at 01:53), grabbed the window and ended it with the remote's `quit` (rc 0, gone). The script is now fixed and bounded at 1500 polls.
- **Failing the worker in a real window**: not done. No environment variable, command or document reaches the hooks. `SOLID_ENGINE=mesh` gives MeshOnly, not a worker failure. A user-wide `ulimit` would reach beyond the app. The tests and the probe's real-`DisplayWorker` runs stand for it.

## 7. For the changelog
- **What a person sees.** When the exact build ends because its worker could not start or stopped ("approximate: the exact worker could not start", "… The display refinement worker panicked/stopped"), Properties now offers Rebuild beside the reason; pressing it starts the build again without changing the document. The Rebuild button's width is now taken from the button itself, so the panel's first frame is the settled one under any padding, margin, fixed width or label.
- **What is still open.** When the worker stops before a row has any preview, the row is failed ("Fillet 1 (failed)") and Properties offers no Rebuild. It also tells the person to "Press Use Pick, then click the new edges", which is wrong for this failure. Rebuild in the row's menu, or Ctrl+B, does build it again.
- The trial's `CHANGELOG.md` entry "Still open, as before this version — … offers no Rebuild button beside it" (`workersay1`) is repaired by this branch and should be rewritten.

## Probes not run
- The app's `refresh::` module: left to the node's whole run, as the brief says.
- The engine's whole crate: only the two filters were run.
- Anything on the base: the no-preview advice and the status line are judged by reading unchanged code.
- A third new FinishDetail row from a document; for example the CornerMeet sentence of `link.solid` after an edit of Sketch 2, which the model's `refgone` test makes, as a failure.
- The width probes at a narrower panel: the panel is a fixed 224 px.
- Whether any Caption wraps.
- A frame-by-frame recording in the windows: the window comparison is by polls of the remote and pictures, not by every frame.

## State at the end (01:58:25)
- Trial `45128299`: `git status --short` is empty.
- Base `28e2667e`: `git status --short` is empty. I did not change or build anything there.
- Nothing of mine is still running: no window, no cargo, no script, and the monitor is stopped. The trial's `target/release/solid-remote` is back in its place.
