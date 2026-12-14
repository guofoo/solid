# barfit3: hand-back of the engineer (Codex, gpt-6.3-astra, session 01a27370), 2026-12-14 06:45 to 06:54, head `ae789ae5`

Saved by the architect from the engineer's last message and its report file, unchanged.

## Last message

**barfit3 is complete** on `ae789ae5`, with tests in `8b7cf050`. Both commits are local.

The status had the same whitespace fault as the readout. Both now keep numbers joined by U+00A0, U+2007 or U+202F whole. The changelog’s resolved item is removed.

All nine hand-written readout cases pass, covering the three “14” documents, three protected spaces, `22.5`, `-14` and `Bracket 14`.

The put-backs confirmed both repairs:

- Restoring the old whitespace rule produced “Load 1…” in all three grouped-number cases and failed the status check.
- Removing the immediate refit left all nine first-draw readouts blank and failed the existing Finish test. I retained that call and removed the redundant cache reset.

| Check | Result | Seconds |
|---|---|---:|
| Requested app tests | 147 passed, 1 ignored | 83 |
| Release build | Passed | 7 |
| Hidden windows | 2 passed, 6 frames | 1 |
| Three demos | 3 passed | 144 |

Both windows showed the complete grouped number at 640 and “Load…” at 390. Each return to 640 produced an identical frame. The capture helper needed one correction for the offscreen canvas at 390.

The worktree is clean. Nothing of mine remains running.

[Report, literal expectations, run details and frames](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/barfit3/report.md)

## Report

# barfit3 · 14 December 2026

Branch `barfit3` from `b7f5870d`. Local commits

- `8b7cf0503310613f77fe2eac9c8ac8d6fb828593` adds the first-draw and status checks.
- `ae789ae584225ed820761c02dff6b77d7aa43d52` protects the groups in both labels, removes the redundant reset at Finish and takes the resolved item out of v0.34.5’s “Still open”.

## Where the cut was made

Yes, the status had the same fault. Both the readout in `fit_bar` and the status in `cap_status` accepted every Unicode whitespace character. They now share a word boundary test that excludes no-break space (U+00A0), figure space (U+2007) and narrow no-break space (U+202F). The readout trims only breakable space at a cut. The status keeps its letter fallback for a long unbroken name. If the very first token contains a protected space and cannot fit, the status shows just “…” instead of a partial group. The status test checks “Load…” and this first-token case for all three spaces.

## The first draw after Finish

`sketch_status` writes the status before it has installed the readout. This clears any previous readout and fits the ordinary bar. Installing the readout hides the ordinary hint, which changes the fit key. If the hint was hidden for measurement, the readout changes the width allowance instead. I removed the second `self.status_fitted = None`. I kept `self.refit_bar(cx)` because the general draw handler refits only after the UI has drawn. Without the call, a bar of known width paints the status alone on that first draw.

## The nine literal readouts

Each row draws the bar to establish its width, finishes a real sketch, then inspects the next draw before a later refit. It requires a visible readout, the literal label below and two nonempty, untruncated runs. No expected text is derived from measurements, constants or a tokenizer. The first three rectangles have five added points and 14 degrees of freedom. The others are renamed rectangles. The Bracket document also has a sketch named “Bracket”. The protected characters in the document names are written as Rust escapes for clarity.

| Document or sketch | Points | Expected readout |
| --- | ---: | --- |
| `number640` | 640 | An under-constrained sketch can still be extruded. Top Rear adjustment retainer with centre holes… |
| `number900` | 900 | An under-constrained sketch can still be extruded. Forward Deck mounting plate, removable insert, Left adjustment retainer with upper holes… |
| `number1320` | 1320 | An under-constrained sketch can still be extruded. Removable front Deck mounting plate and removable insert with holes for two pins and a pair of stops in the long slot, Left adjustment support with centre holes… |
| `Load 1\u{a0}400 N` | 390 | An under-constrained sketch can still be extruded. Load… |
| `Load 1\u{2007}400 N` | 390 | An under-constrained sketch can still be extruded. Load… |
| `Load 1\u{202f}400 N` | 390 | An under-constrained sketch can still be extruded. Load… |
| `22.5` | 354 | An under-constrained sketch can still be extruded.… |
| `-14` | 354 | An under-constrained sketch can still be extruded.… |
| `Bracket 14` | 396 | An under-constrained sketch can still be extruded. Bracket… |

## Evidence with each change removed

The three focused tests were `first_draw_keeps_numbers_whole`, `the_status_keeps_grouped_numbers_whole` and `the_sketch_toolbar_rows_panel_buttons_and_finish_status_drive_the_real_commands`. Times include the build. Each put-back started and ended with a clean worktree and ran alone.

| Run | Seconds | Tests passed / failed | Literal cells failed | What appeared |
| --- | ---: | ---: | ---: | --- |
| Original code with the new checks | 40 | 1 / 2 | 3 of 9 | Every grouped name at 390 ended in “Load 1…”. The status also returned “Load 1…” on the first space tested. |
| Both changes in place | 9 | 3 / 0 | 0 of 9 | All three grouped names ended in “Load…”. |
| Restore the original refresh.rs only | 8 | 1 / 2 | 3 of 9 | U+00A0, U+2007 and U+202F again ended in “Load 1…”. The status assertion again got “Load 1…”. |
| Remove only the immediate refit from the repaired Finish | 8 | 1 / 2 | 9 of 9 | Every readout was hidden with empty text. The dimensions test also found the immediate Finish message missing. |

The failed runs exited 101 on assertions. The original run preceded a test cleanup that passed the number directly to the fallback assertion instead of slicing the same text from the message. See `baseline.err`, `fixed.err`, `space.err`, `no-refit.err`, the corresponding stdout files and both diffs.

## Final head checks

Four build jobs and four test threads, offline, one run at a time. Elapsed whole seconds come from `date +%s` in `times`.

`cargo test --release --offline -p solid --bin solid -- refresh::tests::bar_fit refresh::tests::bar_history combine savehand part_sketch::tests dimensions::tests --nocapture` took 83 seconds including the build. 147 passed, 0 failed, 1 ignored, 1201 filtered out. The ignored controller timing probe is `combine::time_row_selection_and_one_box_edit`. There was an existing unused variable warning for `field` in `field_numbers.rs`.

| Group | Passed | Details from tests.err |
| --- | ---: | --- |
| refresh::tests::bar_fit | 16 | 9 first draws, 9 digit checks, 132 readout fits, no failures |
| refresh::tests::bar_history | 2 | 1575 ordinary and 180 readout histories, no failures |
| combine | 30 | One additional timing probe ignored |
| visit::tests::savehand | 6 | 265 CELL records |
| part_sketch::tests | 15 | |
| dimensions::tests | 73 | |
| Other substring matches | 5 | Four feature_dimensions tests and one health_table combine test |

`cargo build --release --offline -p solid -p solid-remote-client` passed in 7 seconds.

### Hidden release windows

Both copies in `parts/` were opened privately, their sketch selected, edited and finished. Each window went from 640 × 900 to 390 × 900 and back. In each pair the first and last PNG files compared byte for byte equal with `cmp`. Frame links have matching UI dumps in `frames/`.

| Space | Frames in order | Status at all three widths | Readout at 640 both times |
| --- | --- | --- | --- |
| U+00A0 | [640](frames/nbsp-640.png) · [390](frames/nbsp-390.png) · [640 again](frames/nbsp-back.png) | Load 1 400 N: 1 closed outline. Extrude makes a body from it | An under-constrained sketch can still be extruded. Load 1 400 N has 4 degrees of freedom left. Point… |
| U+202F | [640](frames/narrow-640.png) · [390](frames/narrow-390.png) · [640 again](frames/narrow-back.png) | Load 1 400 N: 1 closed outline. Extrude makes a body from it | An under-constrained sketch can still be extruded. Load 1 400 N has 4 degrees of freedom left. Point… |

Both readouts at 390 said “An under-constrained sketch can still be extruded. Load…”. At that extra width the side panels occupy the window and the canvas reports offscreen. The initial capture script expected a canvas rectangle and failed there after 1 second. I changed the report helper to record the canvas reply directly. The rerun passed both windows and all six captures in 1 second. Remote quit and pgrep confirmed exit of 82856 on the first attempt and 83222 and 83287 on the rerun. See `windows.err`, `windows.out` and `frames.out`.

### Demos and close

`tools/gate/demos.sh demos/v0.11.sh demos/v0.21.sh demos/v0.34.sh` reported PASS for each, 3 passed and 0 failed in 144 seconds. See `demos.out`. I did not run the remaining app tests, ignored timing probe, other demos, other crates’ suites or volume scripts.

`git diff --check b7f5870d HEAD` passed. `git status --short --branch` showed only `## barfit3`. All foreground commands exited and the final pgrep for this worktree’s release app found no process. Both commits are local.
