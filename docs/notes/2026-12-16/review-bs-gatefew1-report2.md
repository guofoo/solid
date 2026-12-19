# Review BS, second read: `gatefew1` stage 2, round 3 (`57b146fa`): the Codex reviewer's report, 2026-12-16, 12:18 to 14:40

The reviewer's last message, kept as it came (the Codex reviewer of the first read, who wrote none of the code). Its run outputs, scripts, private tests and the windows of its two findings (parts as `.solid.unchecked`) are in
`review-bs-evidence-second/`; the other windows, the frames and its two private builds stay in the session folder
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-gatefew1/round3/`, which a reboot clears.

---

Not clean

**Review BS · gatefew1 stage 2, round 3 · 57b146fa · 16 December 2026**

**1. Silent cancellation under Law E. 2. An extra projection on an unchanged part.** I found no lost edit, wrong saved figure or stuck request on this head. The old wrong-part case after cancellation and recovery is repaired. The first finding still breaks N-414 in a real window. The second is a cost regression.

## 1. Save can still hide the end at 483 points

Open a copy of the stair at 483 × 900 with this 181-character path.

`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-gatefew1/round3/w/step0 Factory mezzanine east handrail assembly third flight drawing 2026 December revised/part.solid`

Select Sketch 4, press Edit Sketch, then send Cmd-S (`key c=KeyS logo=1 wait=0`) and immediately Escape (`key c=Escape wait=1`). No held key. The whole bar went from “Checking support edges for Sketch 4. Esc cancels” to “Saving ... Edit Sketch cancelled” to the following text, with no intervening action.

> Saved /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-gatefew1/round3/w/step0 Factory mezzanine east handrail assembly third flight drawing 2026 December revised/part.solid. Edit…

Sketch 4 stayed selected in the part. The file matched all 54,715 original bytes. The reply should keep “Edit Sketch cancelled” whole until the next action. Shorten the path first if necessary.

I reproduced “Edit…” on the guide at the same width and path length (`next0` in place of `step0`). With “ after site measurement” added, 204 characters, the bar ended “2026 December revised after site…” with no cancellation at all. At 159 characters the end survived and the direction to Properties was shortened. These examples do not establish a universal character limit. Font and word breaks matter. With the longer `wraplong` folder names the cancellation disappeared at 483 and survived at 760, 1000 and 1320. Guide height saved as 22 mm.

`refresh.rs::bar_content` preserves the end in `parts.after`. `fit_status` drops whole row notices first. `bar_shows` then calls `cap_status` on what remains, including the end. My private `bs3_shown_end` failed at `editor_entry/tests.rs:717` with “Edit…” at the measured 461 points of text width even though `status_text()` ended correctly. The changelog promises the words until the next action. On `main` the guide was already in the editor, with the whole 181-character Saved path and no pending entry to cancel.

## 2. One ordinary opening costs an extra nested job

Use the guide with a separate visible Box 1, id 8, 5 × 5 × 5 at (15, 3, 1). The unchanged input is `round3/w/measuredhead-added/initial.solid`. Let the tree settle, select Sketch 3, press Edit Sketch. No edit or recovery intervenes.

I counted actual submissions at `refresh.rs`’s `submit_with_previous` and `submit` in private builds of both heads. Each load sent one root and one nested job. The following counts are additional jobs at entry.

| Document | 546a5611 | 57b146fa |
| --- | ---: | ---: |
| Guide | 0 | 0 |
| Stair, Sketch 4 | 0 | 0 |
| Guide with the box hidden | 0 | 0 |
| Guide with the box visible | 0 | 1 nested |
| Visible box resized from 5 to 7, build settled | 0 | 1 nested |

Both heads loaded sketch 6 with stock owners `[5]`. With the box visible, `57b146fa` sent sketch 6 alone again with `[5, 8]`. It showed “Checking support edges for Sketch 3. Esc cancels” followed by the two notices below, then “Pick: click an outline to edit it”. The uninstrumented branch did the same. Round 2 and `main` showed Pick immediately. Finish and enter again without editing cost zero more jobs. Release Reference saved (22.5, −6) and built 3,600 mm³ on both heads. Undo or Redo of the box resize also led to one extra job at opening on round 3.

`combine.rs:862` compares the full submitted and current recipes. Outside editing, `drawing_plane_in_history` uses the followed sources. At entry, `nested_recipe` adds visible projection candidates. The extra box is available to pick, but neither followed edge uses it. The source sets differ even when nothing has changed. My private `bs3_unchanged_stock` passed on round 2 and failed at `editor_entry/tests.rs:706` on round 3, one extra nested revision against zero. Preserve the recovery check while distinguishing new pick candidates from changed followed stock.

## What held

**Save and the bar.** I read both status nodes, fields, selection and editor controls with `solid-remote <pid> ui json=1`. I read replacements back before Return, inspected captured frames, parsed the saved files and read built volumes in Properties. In the following whole-bar readings `<path>` stands for the window’s private file. `<notices>` stands for these exact words.

> Sketch 3: The edge Extrude 1 edge (Line 1 / end) no longer ends at the side of Extrude 2 along Circle 1 where it was picked; the edge is 100 mm now. Edit Sketch, click its line, press Replace Reference and click the same edge to keep it as it is now. The edge Extrude 1 edge (Line 3 / end) has split; the line follows the piece nearer where it was, 55 mm now. Edit Sketch, click its line, press Replace Reference and click the piece it should follow

At 1320, 1000, 760 and 483, the ordinary stair paths all gave “Saving ... Edit Sketch cancelled” then “Saved <path>. Edit Sketch cancelled”. All four files matched the source. On the guide I changed Extrude 1 from 20 to 22, held J through “Checking support edges for Sketch 3. Esc cancels”, sent Cmd-S then Escape and released J. Sketch 3 stayed in the part. I repeated fast saves where the first read already showed cancellation alone.

| Width | Short guide receipt | After both edge notices |
| --- | --- | --- |
| 1320 | `Saved <path>. Edit Sketch cancelled` | `Saved <path>. <notices>. Edit Sketch cancelled` |
| 1000, 760, 483 | `Saved <path>. Edit Sketch cancelled` | `Saved <path>. Edit Sketch cancelled. The rest is in Properties` |

**Retirement and other writers.** Escape down and up, J up, idle motion, hovering Sketch 1 or Fit and moving away kept the end. Scrolling gave “Zoomed view”, an empty click “Nothing selected”, and unbound K cleared the end without a new receipt. A late build after K added only the notices. W actually chose Move, so I repeated with K. Asking again while J stayed down replaced the first end with the wait. The second Escape left one end. Selecting Sketch 1 on the second request left one “Edit Sketch cancelled. The selection changed”. Undo and Redo retired it and saved heights 20 and 22. Redo without history said “Nothing to redo”.

Measure gave “Pick the first point to measure. Edit Sketch cancelled. Another tool is active”. Fillet and Move kept the same reason. The Fillet hover added the face or edge and Select Other tip, then restored its base on leaving. Section gave “Checking support edges for Sketch 3. Esc cancels. Section on”. J up allowed entry, or Escape first kept the part. I also made the private recovery directory name a file. The real warning “Could not write the recovery copy. File exists (os error 17). You can still save your document.” retained cancellation at 1320 and 483. Both successful probes then saved 22.

I found no independent status-label writer bypassing composition. Exact display and history, health, recovery, hover, Section and Measure use the common paths. The 19 cases sample those paths. They do not enumerate every source of a reply or check what survives the final cut.

**Recovery and first edits.** I inserted a 200 mm all-edge Fillet on Cut 1, changed 20 to 22, asked for Sketch 3 and ended the wait by Escape or selecting Sketch 1. I let recovery arrive in the part. “Fillet 1 failed. The triangle model could not verify the 200 mm fillet. Showing Cut 1” and the notices appeared with “Edit Sketch cancelled”, adding “The selection changed” for selection. Asking again checked the edges and opened in Pick with “Length 2 = 100 mm (reference)”. Both ends crossed with Release Reference and Dimension gave four saves at (22.5, −6), 100 mm released or Ø75, all 3,600 mm³. The extra job here used the recovered stock. I also cancelled a double click on the name and retried through Extrude 3’s menu with Release. This pairing is absent from the 900. It saved the same correct point and volume.

| Change before entry | Observation and first Release |
| --- | --- |
| Height 20 → 22, pattern count 2 → 3, suppress and unsuppress Fillet | Each opened with 100 mm and saved 22.5 and 3,600, also after Undo and Redo. |
| Roll Back before Cut 1 and Roll Forward | Same results. These view changes alone gave “Nothing to undo” and “Nothing to redo”. With the height edit first, Undo and Redo across both views saved heights 20 and 22 and the correct release. |
| Failed Fillet, including Undo and Redo of height | Correct release before, during and after recovery. Chamfer and off-part Hole also passed after recovery. |
| Rename Sketch 1 to Base, select another row, edit then Undo to the original, resize a separate box | All opened and released correctly. Selection submitted nothing. Rename and height Undo already resubmitted sketch 6 during the change on this head. No additional job at opening for those cases. The visible box is finding 2. |

**Earlier replays.** All 21 stair saves at 760, 1000 and 1320 matched byte for byte. The second presses selected Sketch 3 or Cut 2 at the smaller widths and stayed in Sketch 4 at 1320. Fillet, Sketch on Face and Measure ended with the tool reason. Typed Name and menu each took one Escape before cancellation. Toolbar, row and name double clicks, sketch menu, feature menu and Hole Edit points each saved 22.5 on Release and Ø75 on Dimension after the guide change. All ten Extrude 3 readings were 3,600 mm³. Hole replaces that extrusion. Stair saved 150 then 151 on the first five routes and 125 then 126 for Hole after 300 → 302.

## Shared with main

I ran `main` from my `a975a274` build. The diff to `2f9b10ec` was empty for `app`, `crates`, `vendor`, `Cargo.toml` and `Cargo.lock`. With Finish or selection during recovery and re-entry, that build saved −5 and 1,620 on Release or Ø20 on Dimension. The branch repaired this.

On both builds a named-edge Fillet or Shell failure followed by recovery opened at 22.5 but Release answered “The edit changed more than this sketch, and was not made.” Both references and the original stored −5 and 45 remained in the unchanged sketch. The built volume stayed at 3,600. Changing the upstream height first let both releases through on the branch. The changelog accurately describes this explicit refusal.

## Take-outs and table coverage

Each change ran alone in a private `git archive` with its own target. I used `git apply`, reversed each diff and compared the files. All five failed on content.

| Change | Failing evidence |
| --- | --- |
| Hide end while file busy | `transition.rs:499` got “Saving ...” for “Saving ... Edit Sketch cancelled”. |
| Clear end on build report | `endings.rs:234` got “New document. The display worker stopped” without “Edit Sketch cancelled. The document changed”. 25 red. |
| Skip opening comparison | `editor_entry/tests.rs:686` saved −4.9999999999999964 against 22.5. |
| Restore live-request-only recovery in its place | Same line and wrong saved point. |
| Add viewport tap reader | `tests/sources.rs:349` counted 33 in `drag.rs` against 31. |

**190.** `End::ALL` × 19 × two orders. The three mailboxes come from `ANSWERS`, itself an explicit array. The test scans `FileOperation`, the two Rebuild command names and public functions in part of `refresh.rs` for three files, two rebuilds and eleven writers. A private writer or a method outside that range can escape the scan. Delivery and expected sentences are hand-written. It checks whole pre-fit words while busy, before the end where applicable, after it and after another signal, then absence after another key and answer. Save checks file existence. Open and Import use scripted failures. Some worker notices are injected and writers called directly. There is no saved-geometry or volume assertion here. The generic fit check permits an ellipsis.

**900.** The app lists six `Entry`, five `Answer` and five `End` variants. Tests choose three delivery positions, two retries, fixtures and a held J. They end before delivery, after nested delivery or after settlement. Same route uses Release. Toolbar retries by row, all other alternates by toolbar, with Dimension. Cells check unchanged document at entry, correct editor and checked state or rolled refusal. Solved checks the omitted feature, opening point (22.5, −6), 100 mm label, serialized snapshot after the first edit and 3,600 on the finished extrusion where present. Release checks saved point and detachment. Dimension checks the Ø75 constraint. These are hand figures. Free, Waiting, Lost and Rolled check their particular state or message without that full edit and volume check. Picks are supplied directly. No physical file write, whole fitted bar or job count is required. The neighboring 30 and stair 12 passed. The earlier table reported 276 applicable of 300. The held-exit change puts Saved before the cancellation for queued Undo and Save and retains the file and history assertions.

## Runs

I exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Seconds are differences of `date +%s`. A is `cargo test --release --offline -p solid --`, B is `cargo test --release --offline -p solid --bin solid --` and C is `cargo build --release --offline -p solid -p solid-remote-client`. Private tests used B with `--nocapture`. The full commands and timestamps are in `round3/ledger.tsv`.

| Command | Exit | Passed | Failed | Ignored | Seconds |
| --- | ---: | ---: | ---: | ---: | ---: |
| C on head, cached | 0 | — | — | — | 0 |
| B `editor_entry:: --nocapture` | 0 | 24 | 0 | 0 | 1015 |
| B `edit_gate:: --nocapture` | 0 | 21 | 0 | 0 | 913 |
| A `fields::` | 0 | 53 | 0 | 0 | 117 |
| A `bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::` | 0 | 43 | 0 | 0 | 682 |
| A `sketch_tools::` | 0 | 277 | 0 | 0 | 143 |
| A `tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 40 | 0 | 0 | 121 |
| `cargo test --release --offline -p solid-viewport` | 0 | 142 | 0 | 0 | 2 |
| `tools/gate/demos.sh demos/v0.{3,5,8,10,12,14,17,19,22,28,31,33,34}.sh` | 0 | 13 | 0 | — | 636 |
| B `bs_escape_while_save_owns_status`, busy | 101 | 0 | 1 | 0 | 316 |
| B `every_end_with_every_bar_reply`, report | 101 | 0 | 1 | 0 | 30 |
| B `bs_reenter_after_cancelled_recovery`, skip | 101 | 0 | 1 | 0 | 11 |
| B `bs_reenter_after_cancelled_recovery`, live only | 101 | 0 | 1 | 0 | 11 |
| B `every_reader_of_a_tap_count`, reader | 101 | 0 | 1 | 0 | 11 |
| C with submission counts, round 3 / round 2 | 0 / 0 | — | — | — | 17 / 233 |
| B `bs3_` on round 3, my two probes | 101 | 0 | 2 | 0 | 13 |
| B `bs3_` on round 2, job probe only | 0 | 1 | 0 | 0 | 46 |
| C with stock owners, round 3 / round 2 | 0 / 0 | — | — | — | 6 / 7 |

## Limits and end state

Two scripts tried to resize a hidden box. The app refused selection, so the scripts found no field. I repeated with a visible box and tested the hidden one unchanged. One 483-point warning probe missed the warning. I ended it by remote `quit` while its reader was polling, producing a JSON read error. I repeated with the private file created after cancellation and caught the warning.

I did not run the entire app crate, volumes, all demos, a merged head, the old pre-repair matrices for their red totals or every alternate route pair. I did not force a separate exact-only display arrival in a window, every autosave or recovery outcome, a worker crash, system panels or every path length and font. My counts cover display submissions only. I did not repeat the entire round 2 investigation beyond the requested replays.

Evidence is in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-gatefew1/round3/`. `readings.json` contains 954 snapshots. I counted 173 direct hidden windows, 108 on the worktree build, 41 on private round 3 builds, 17 on round 2 and 7 on `main`. All 173 had matching start and remote `quit` records, exit 0 and absence confirmed with `pgrep`. The unchanged demo gate managed its own windows separately. No review process remains. `git status --short` and `git diff --check 546a5611 HEAD` were empty at `57b146fa`. The round changed the changelog and 12 files under `app/`. The demo diff to the merge base was empty. I made no worktree edits or commits.