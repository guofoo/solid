# barfit1: the engineer's hand-back (Codex, gpt-6.3-astra, high), 2026-12-14 00:30

Branch `barfit1`, head `8eedb9fa`, from main `179ec335`. Brief: `docs/notes/2026-12-13/barfit1-brief.md`.

## The last message

Committed locally on `barfit1` at `8eedb9fa`. The worktree is clean.

**Cases 1–4 and 6 are repaired.** The bar now fits the complete message before allocating hint space. Hover preserves the original row boundaries.

**Case 5 remains listed.** The selected row’s receipt retains the earlier failure description after the panel receives the edge name. The stale wording exists before fitting.

### Regression table

| Status maker | Before | After |
|---|---:|---:|
| Command | 17 | 0 |
| Field | 7 | 0 |
| Save | 8 | 0 |
| Selected row | 18 | 0 |
| Hover | 44 | 0 |
| Leave | 44 | 0 |
| Worker | 7 | 0 |
| **Failures in 1,575 cells** | **145** | **0** |

Removing the fit repair failed 89 cells. Removing the hover repair failed 60. Both rule-outs failed on content.

### Hidden-window results

- Long-path Save showed two lines.
- Count 7 showed all three missed copies in three lines.
- Rename showed all 200 Ws in three lines.
- Hover restored the original three-line notice.
- Linear Pattern Save showed the filename and open-tool warning in three lines.

Every repaired case matched before and after resizing. One-line ink remained on the requested rows.

### Verification

| Check | Result |
|---|---:|
| History table | 1,575 passed |
| Savehand | 6 passed, 265 recorded cells unchanged |
| Bar fit | 11 passed |
| App crate | 1,271 passed, 0 failed |
| Demos | 34 passed, 0 failed |

The requested filters excluded 72 tests. Four harness-ignored checks, separate model, engine, kernel and volume suites, and the additional case 5 variants were not run.

The untagged changelog is updated. Tagged entries are unchanged. All 14 manually started windows were confirmed gone.

[Full report](</private/tmp/claude-501/s/283008210176/scratchpad/codex/barfit1/report.md>) · [Failing cells](</private/tmp/claude-501/s/283008210176/scratchpad/codex/barfit1/failures.tsv>) · [Frames](</private/tmp/claude-501/s/283008210176/scratchpad/codex/barfit1/frames/>)
## The report file

# barfit1

The branch opened at 179ec335, the same code as 5d63584c with the brief and decisions added. I traced the original code first. See trace.diff, long1.app.txt and before{2,3,4,5,6}.app.txt for inputs and outputs at publish_answer, refit_status, fit_hint and part_hover, including each draw. long.txt and before.txt pair the frames with label rectangles. I removed the trace before testing.

## Causes on the merged build

1. At 640 the 108-character Save answer was whole in status_said. The previously drawn 381-point hint left a 237-point status_box. refit_status cached 230 in status_fitted, set the label to “Saved…” and fit_hint measured that label, keeping 381. At 900 the fit recovered the path and gave the hint 158.03. Back at 640 the path took two lines at 615 and the hint got zero. My shorter control path (89 characters including “Saved ”) already fit on one line, so I used a subfolder for the reproduction.
2. At 900 the pattern's 319 characters and notice boundary survived publication. The same 381 left 490 for text. The 84-character “There is more” result left 378.33 for the hint and just 492.67 for the next fit. After 1320 and back, 875 allowed all three misses.
3. At 1320 the 211 characters met the same 381, leaving 910. “Renamed to…” preserved that split. After 2200 and back, 1295 fit all 200 Ws. In all three the stale values were the hint's walk width, the resulting label rectangle and its cached width, then the label text read back by fit_hint. Even the sum of both widths plus spacing overcounts by four when the hint has given the spacing back.
4. At 640 in Edges the width stayed 615 and the hint zero. PickHover.base and shown held strings alone. show_status discarded the pieces on entry and leave. The same 407 characters came back as plain text. The 311-character display ending “select a marked row…” became 313 ending “Fillet 1: Extrude 1…”. At 900 it only looks right because the whole message fits.
5. The first selection already says “beside an edge” in status_said, on one line. State::with_row and split_row freeze that early failure in EditStatus.row. compose_status updates health and notices, leaving that selected row unchanged when the later build names Line 2 in the panel. Reselecting makes a new receipt. Left listed and unchanged.
6. In the Linear Pattern Save, publication actually fit 233 characters in 543.31 points first. A pending 381-point hint then left 230 and the next draw set “Spacing 65 mm. Saved…”. After widening and returning the same words took three lines. The reviewer's diagnoses hold.

## Local head and change

`barfit1` at `8eedb9faefa55a5fb558c95566335d7d383c81c1`. The layout gives the existing bar a name, with no new widget. On writing and after drawing, refit_bar reads the bar's inner width and the hint. fit_bar returns the label text, its lift and the hint's room together. It uses the full message and the current box allowance before offering any room to the hint. The status write invalidates the cached (width, hint) pair. The separate sketch readout still has its place. No camera, input or viewport code changed.

Makepad keeps the hint padding even at zero walk width. The status ground takes one point, and the label's own layout width already accounts for the way Makepad draws it. The old extra six-point deduction disagreed with drawn heights at wrap boundaries. In the calibration run, using the label width agreed in every draw, subtracting six disagreed 192 times (calibrate.txt, OFF). The table measures its reference directly on the bar with the hint walk and spacing returned.

Hover keeps the base as text and pieces, prepends to the receipt and puts the first Select Other tip after the other pieces. A newer status discards the hover base. The public whole-message accessor is unchanged. The untagged changelog removes Save's old limit sentence and the three closed examples grouped under two bullets (Save, Count, Edges). The named-edge lag, paint over the fields and other limitations stay listed. Tagged text is untouched.

## The history table

`refresh::tests::bar_history` uses a built box, a real edge and Fillet. The entry points are status, field_answer, receipt (the Saved result), the selected row through receipt_row and split_row, part_hover on and off, and build_status after a receipt. It supplies generated words and notices at these seams to vary length independently of the model. The hint appears, changes from orbit to the picked edge, or goes away, or the width narrows or widens. For each of 640, 900 and 1320, zero, one and three rows, the label finds short, last fitting one line, first two, first three and first over three. Field and Save include unbroken strings. The first tip and a worker interrupting hover are exercised before the cross product.

The reference uses the complete pieces and the full width measured without a competing hint. The comparison reads the actual label, its lines at its drawn width and the drawn hint width after laying out the real bar with UiCheckTarget. There is no expected-string recording. The first baseline had just the widget ID and a wrapper for the existing pair of draw calls. The three rule-outs ran serially at rest with the final test, checking a clean tree after each restoration (ruleout.sh, ruleouts.txt, each diff and corresponding output). All three failed on content. Each row has 225 cells.

| Maker | Merged code | Old fit only | Old hover only | Head |
| --- | ---: | ---: | ---: | ---: |
| Command | 17 | 17 | 0 | 0 |
| Field | 7 | 7 | 0 | 0 |
| Save | 8 | 8 | 0 | 0 |
| Selected row | 18 | 18 | 0 | 0 |
| Hover | 44 | 15 | 30 | 0 |
| Leave | 44 | 17 | 30 | 0 |
| Worker | 7 | 7 | 0 | 0 |
| Failures in 1,575 | 145 | 89 | 60 | 0 |

See failures.tsv for every failing combination and count.txt for breakdowns. At 640, 900 and 1320 the baseline failed 57, 51 and 37. Four three-line cases with a changed hint failed only with the old fit alone. Preserving pieces lets the old fit hide a whole notice. Without boundaries the plain string can force the hint out, masking that fault. Thus the counts do not add.

## Hidden Metal windows

See replay.py, fixed.txt, frames/fixed*.png, the matching UI text and frame-check.txt. The original runs used copies in parts, with the longer path for case 1. All 14 manually started windows quit through the remote and were confirmed gone by pgrep. There are 21 final frames. Text, status rectangle and hint placement matched on every return.

| Case | Widths | Old lines before / return | Fixed lines before / wide / return | What the window showed |
| --- | --- | --- | --- | --- |
| 1 | 640 / 900 / 640 at 700 high | 1 / 2 | 2 / 1 / 2 | Saved and the whole long path |
| 2 | 900 / 1320 / 900 at 700 | 1 / 3 | 3 / 2 / 3 | 4 of 7 holes cut, Copies 5, 6 and 7 |
| 3 | 1320 / 2200 / 1320 at 820 | 1 / 3 | 3 / 3 / 3 | Renamed to and all 200 Ws |
| 4 | 640 / 900 / 640 at 700 | 3 / 3 | 3 / 3 / 3 | Three lines before, over and off. The last words on leave are again “There is more: select a marked row…” |
| 5 | 1320 at 900 | 1 | 1 | Early selection still generic, named on reselection |
| 6 | 640 / 900 / 640 at 900 | 1 / 3 | 3 / 2 / 3 | “Spacing 65 mm. Saved” with the path, “Linear Pattern is still open and is not in the file” and the direction cue |

Selected Sketch 1 ink spans 675–684 and 795–804, the tag's rows. The compared strip has zero changed pixels out of 4,550 at each width against review AS's pre-repair head. The tag differs in 828 pixels at each width from both that head and this one (ink.txt).

## Final runs

All commands were serial, release and offline, with CARGO_BUILD_JOBS=4 and RUST_TEST_THREADS=4. See check.sh and runs.txt for commands, head, exit codes and date output. The final run went from Dec 13 at 23:37:23 to Dec 14 at 00:29:55 PST.

- App and remote release build passed. The table passed 1,575/1,575. The app's pre-existing unused field warning in refresh/tests/field_numbers.rs remains.
- visit::tests::savehand passed 6/6. There were 265 CELL and 265 FIRST lines. No saved expectation changed. This suite checks the whole receipt. The history table and real windows check what is shown.
- refresh::tests::bar_fit passed 11/11.
- The app crate passed 1,264 unit and 7 integration tests, 1,271 total, zero failures. This includes all 31 approx1 tests.
- tools/gate/demos.sh ran all scripts because several read the status through the full UI listing. The verdict was “demos: 34 passed, 0 did not”, including v0.12, v0.21, v0.32 and v0.34. The latter exercises the rectangle, hover and picks beneath the paint.
- Not run were the 72 tests filtered by health_table, orders and meanings, the four harness-ignored checks (controller and replacement timing, manual sketch latency and reference solver demo parity), separate model, engine, kernel and volume suites, and manual repeats of case 5 on the flange or via Open Anyway. I reproduced case 5 on near.solid. The gate was the check for picks under paint. I did not redo the reviewer's separate 18-pick sweep.
- During test development the first draft used a private helper and did not compile. I switched to the picked hint through the selection API. Intermediate width probes used provisional padding assumptions and failed. The baseline and rule-out counts above all use the final test with an independently drawn reference. No outstanding failure in the requested runs.

The starting tree had one additional documentation commit after 5d63584c. No merge, push or edit outside the worktree and this report folder. The final head is clean.
