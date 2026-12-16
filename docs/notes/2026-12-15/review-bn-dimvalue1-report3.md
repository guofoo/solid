# Review BN, third read of `dimvalue1` at `c71a3c8a`: the Codex reviewer's report, 2026-12-15 23:29 to 2026-12-16 00:25

The reviewer's last message, kept as it came (the Codex reviewer of rounds 1 and 2, who wrote none of the code). Its index of readings and its scripts are in
`review-bn-evidence/third/`; the windows' own records (518 MB) stay in the session folder
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/third/`, which a reboot clears.

---

Not clean — wrong number, text sent to another dimension, and loss of a correction.

Review BN, third read of `dimvalue1` at `c71a3c8a`. **Hold the merge under N-101.** The three round-two replays pass when each answer settles. I found three failures by changing the focus or the order of input. I compared the same steps with `main` at `3a925bed` and round two at `bbd29610`.

[Report and local evidence](/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/report3.md) are in the review folder. `third/windows/<case>` contains remote events, full readings, saved files and selected frames. `third/observations.tsv` indexes the readings. I used hidden release windows, private paths, data and locks, and remote pointer and key events. I read both fields, focus, picks and status with `ui json=1`, including the full text before Return. Only selection offsets came from compact node metadata. I read numbers from the saved JSON.

## Findings

**1. Wrong number when the first character is a minus or letter.** Draw a 10 mm horizontal line. Pick the line, press Dimension, then single-click its label. Only Length 1 is selected and the viewport has focus. Press Minus, 3, Return, Save. Minus leaves Value at 10 and Size empty. The 3 moves focus to Value. Both fields read `3` before Return. The bar says “Length 1 = 3 mm.” The file holds **3**. The same keys directly in either field give `-3`, a refusal and **10** on disk.

I got **3** for both `-3` and `a3` on one and 64 curves through Return, Tab, empty click, Save, Cmd-S and close followed by Cancel. I saved after the non-save exits. Fit also reproduced it with Return. `abc` alone never started an edit and left 10. Main saved **10** for all three sequences across the six exits on both sizes. Round two already saved **3** for `-3`. In `app/src/dimensions/ask.rs:495–503` only a digit or dot starts the canvas edit. The next digit can therefore become a valid positive number after the leading character is lost. See `r3-canvas-*-label-*` and `main-canvas-*-label-*`.

**2. A digit after deselection changes the next diameter.** In a sketch with a vertical line from (20,20) to (20,37), its foot fixed, and 199 small circles, dimension the tip to the origin. In Size type 12, read it back, press Return and click blank space during “Solving sketch”. Wait for “Nothing to dimension here.” No pick or Value remains, yet Size has focus with selection `0..0`. Type 8 without clicking a field, then dimension a circle of radius 1 and Save. The new ask says ‘Diameter 1 = 2 mm. Size has “8”.’ Save writes **[42.059482, 8]**.

With the same click after the refusal, focus goes to the viewport and the file holds **[42.059482, 2]**. Starting in Value also gave 2. Both main and round two gave 2. On main the original 12 remains pending in Size. The fault reproduced at 64 curves too. Sending the click and 8 together during the wait also reproduced it with Return and Tab at 100 and 200 curves. See `r3-queue200-size-after`, `serial-queue200-size-after` and `r3-repeat64-size-after`. Law O correctly names the 8 once it is there. The error is restoring Size focus across the click that ended the ask.

**3. A correction disappears before the next click.** On the same 200-curve distance, send 12 from Size. While it solves, click Size, press Cmd-A, type 4 then 0 and click the circle. The next ask starts at Diameter 1 = 2, Size is empty, and there is no answer for 40. Save writes **[42.059482, 2]**. Clicking blank space before placing the circle gives the same loss. With the final click omitted, both fields show 40 after the refusal and Save writes **40**. Waiting for the refusal before correcting gives “Distance 1 = 40 mm. Diameter 1 = 2 mm…” and **[40, 2]**. Main saves **[42.059482, 2]** but keeps **40 visible in Size through Save**. Round two loses it as well. See `{r3,serial,main,second}-all-fieldcircle`, `-all-fieldspace` and `-all-field`.

The last two failures share a timing boundary. `dimension_edit.rs:257–270` delivers the answer, `dimensions/ask.rs:325–337,397–403` restores the sender’s focus, and `ask_exit` at lines 447–463 relies on a field losing focus. A click already queued while the viewport had focus can change the selection without a fresh field exit. `ask_check` and `end_ask` then clear the text. Both failures need tests that send the next input before draining the worker.

## What held

- **Opening.** 18 before the line pick, after the pick, across Save and with picks first appeared in both fields, selected in Value. The bar began ‘Length 1 = 10 mm. Size has “18”. Press Return to use it, or Escape to keep 10.’ The intervening file had no length. Return, Save or an empty click took 18. Escape kept 10. Changing tools cleared Size as on main. A second circle placed immediately saved [18, 20]. An immediate 7 replaced the draft. Zero, `abc`, `1/0` and the unreachable distance opened with their drafts and were refused. The long draft and instructions wrapped at 760 and 483 points. The entered `12.3456789012345678` was displayed after submission and stored as `12.345678901234567`, the same floating-point value.
- **Other kinds.** Circle and angle by tool and picks saved 18. A centreline diameter saved 40. Reference length 120 and round diameter about 60 left Size at 18 without asking. Both reference picks reported the named measurement in my fixtures, so the changelog’s generic “Dimension added (reference)” wording does not describe every route.
- **Refusal.** On 64 curves, Return and Tab from both fields on 0, `-3`, `abc` and `1/0` kept the entire text selected in the sender and mirrored in the other field. The bar said 10 stayed. The fixed-line 12 named Vertical and Fix and stayed at 42.059482. Tab then Save confirmed those stored numbers. After Return, clicking Size, selecting all and correcting saved 16 or 40. Repeated refusal, then correction, worked. After a settled refusal I also checked empty space, Line, another circle, another label once and twice, Save, Undo and Redo. The single label click kept [24, 24], the double click then 9 gave [24, 9], and Redo restored 10.
- **Receipts.** Both fields × Save and Cmd-S × `0.000000001` and `12.3456789` on 64 curves gave the full stored number in the bar and Value. Return and click agreed. Ordinary single-label edits on both sizes saved both numbers through Return, Tab, click, Save and Cmd-S. A part’s sketch diameter edited from the face reported and saved 12.3456789.
- **Earlier checks.** The tester’s three routes and all 13 placements with no wait before the digits saved 12. Both gap routes saved a distance of 12. Successive lengths saved [12, 20]. Return and Tab on 64 curves kept 14 through a later 9. Save kept 12 through a later 3. Deselect and reselect kept 24. With 64 curves, Line 12, Circle diameter 12 and Rectangle 12 × 7 by Return and drawing click produced byte-identical files on all three builds.

## Limits and shared behavior

- **N-322.** Main also loses bare follow-up digits sent from the viewport during a Value refusal. I count the explicit Size correction in finding 3 because main retains it. An ordinary click away can leave just “No outline selected” on both builds. Depth edited from the face said 12.345679 for a stored 12.3456789 on both. These shared behaviors do not decide the verdict.
- **Other observations.** Clearing rejected Size with Backspace restores 10 in Value while Size is blank. Clicking at the end of that 10 and typing 9 visibly produces and saves 109. Clearing Value instead blanks both. On main and round two Backspace after that worker refusal removed the dimension because the field lacked focus. I did not count the visible insertion as a silent numerical change.
- The changelog is accurate for settled opening, correction and Save. Its remaining limits include nearby constraints versus the actual blocker, the round-rim fixture, axis and semicircle cases, drawing-tool and Finish Sketch feedback, pending Size outside an ask, other rounded receipts and centreline placement. It does not cover the three failures above. `git diff bbd29610 HEAD -- demos app/src/visit/tests/savehand` was empty.

## What the tables prove

1. **Lists answered.** `choices!` generates the production `AskEnd`, `EditPath`, `Source` and `Click` enums and their test iterators. A new variant breaks exhaustive matches until handled and joins `ALL`. This forces a decision, not a useful cell for every future variant. A match can return no sends or filter a source. `Before`, `SendBy`, the eight inputs and the placement fixtures remain test lists.
2. **Ends and targets answered.** The 80 end cells cover ten gestures, both fields, typed and untouched, on both paths. A typed blur can record TakenByClick instead of the nominal gesture. The untouched close is cancelled then escaped. AnotherAsk gets Escape before 4. SketchLeft reopens. The second Size Return reaches disk. Some bar checks remain prefixes or empty prefixes. All 24 click cells now check independent picks, both fields, focus, whole bar and disk after 4, including the new prompts. Button is Fit.
3. **Numbers and sentences answered for the product.** The eight small number cases now read both fields, focus, the full bar and disk. The 456 product cases check opening selection and in-memory baseline, both typed texts, recorded ends, worker observation, the whole answer with only the path normalized, both fields, focus, retry selection and exact disk numbers. Numbers, refusal text, freedoms and tails are hand-written. Retry is inferred from input differing from the expected stored spelling, valid for these inputs. A retry is refocused and saved before disk inspection. The separate 84 opening cases include tool change and Escape. The tool-change submission checks the file without the full submission assertions.
4. **Omissions not answered.** Of 576 combinations, 96 assume a standing 18 and subsequent canvas entry. On these fixtures a settled blur takes 18 first. This does not generalize to a draft equal to the stored value. With 10 standing on 10, clicking the same label left Size at 10 and the canvas able to start another edit. The other 24 exclusions in `ask_ends/product.rs:306` are possible key sequences. I ran both sizes, both strings and all six sends. `abc` leaves 10, `-3` writes 3. The skip hides finding 1.
5. **Placement partly answered.** 1,695 of 1,890 combinations. Kind, name, figure, sign, unit, freedoms, driving prompt and final target value now have independent expectations. Target IDs still come from selection or the document delta. Unchanged sets use previous snapshots. Most intermediate values come from memory, some answers use prefixes and drawn checks use substrings. The final comparison reads disk within 0.000001. The 195 omissions remain 15 double-click Over cases that cannot add a dimension, 30 duplicate part-edge references and 150 reference cases limited by the guide. Round-rim distance remains outside. Double-click covers Length only.
6. **Worker and dispatch partly answered.** All 228 Worker product cells prove a pending worker edit, including refusals. Click and end rows check presence or expected absence. Of 42 Worker opening rows, 30 call the submission checks. Seven LineTool and five other Escape cases do not prove a solve. Placement asserts the worker for six keys per maker, 126 of 315. Digits alone can solve at a later Save after the counter was copied. `Win::after_input` drains the worker before another input. The tests use key and text events and some physical label presses. Other picks supply the hit, toolbar and tree inject actions, Size gets focus directly and the product forces canvas focus after Fit. They miss the ordering in findings 2 and 3.

## Take-outs

I used a private `git archive HEAD` with its own target, `git apply` for one change at a time and `git apply -R` after each. I compared the restored app and crate bytes and checked worktree status each time. The only panics were the table’s final assertion at `ask_ends.rs:100` after reporting mismatches. No cell panic, compilation error or timeout accounted for a failure.

| Removed | Failing cells and lines in `third/` |
|---|---|
| O, adoption of standing Size | 70 of 84 openings and 192 of 456 product cells, all standing drafts. `no-O.out:50,690` show Value 10 instead of 18 before the pick and in AtOnce Value 14 Return. |
| R2, worker retry | 46 product cells, 23 Return and 23 Tab. `no-R2.out:96,132` show Size submissions with Value 10 instead of 0 and 42.059482 instead of 12. |
| C2, accepted-number receipt | 120 product cells, 60 per number and 20 per send. `no-C2.out:130,137` show worker Size Save saying 0 and Cmd-S saying 12.346. |

## Runs

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` throughout. `T` means `cargo test --release --offline -p solid --`. Seconds are differences of `date +%s` readings. The cached build finished within one second.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 0 |
| `T dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate::` | 0 | 503 | 0 | 0 | 1404 |
| `T visit::` | 0 | 29 | 0 | 0 | 832 |
| `T actions::tests:: refresh::tests::drafts:: sections::tests:: deferred_input::` | 0 | 34 | 0 | 0 | 25 |
| `T tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 38 | 0 | 0 | 114 |
| `cargo test --release --offline -p solid-viewport` | 0 | 141 | 0 | 0 | 2 |
| `tools/gate/demos.sh demos/v0.5.sh demos/v0.8.sh demos/v0.10.sh demos/v0.12.sh demos/v0.22.sh demos/v0.30.sh demos/v0.31.sh` | 0 | 7 | 0 | 0 | 158 |
| Main control `cargo build --release --offline -p solid` | 0 | — | — | — | 218 |
| Round-two control `cargo build --release --offline -p solid` | 0 | — | — | — | 21 |
| Without O, `T dimensions::ask_ends::product:: --nocapture` | 101 | 0 | 2 | 0 | 63 |
| Without R2, same command | 101 | 1 | 1 | 0 | 39 |
| Without C2, same command | 101 | 1 | 1 | 0 | 40 |

## Scope and cleanup

I did not repeat the earlier 560-case sweep, all older take-outs or histories, the full app, model or engine suites, volumes or other demos. I did not test a constraints-only threshold, every possible overlapping input, all makers under each new refusal, or every old changelog limitation. I read the exhaustive matches without adding a dummy enum variant. I did not force all 96 standing-18 canvas combinations past the blur that ends them.

Two pilot clicks selected a line instead of its label. Two control probes could not click Value after Backspace removed the dimension. I reran the label checks and saved the deletion controls. I repeated the narrow frames after an unsupported resize parameter and resumed the comparison driver after fixing a missing import. Fast zero refusals alone did not demonstrate overlap. The fixed-line runs recorded “Solving sketch” after the later input.

**603 directly managed hidden windows** across 408 head, 87 main, 67 round-two and 41 earlier merge-base runs. All returned success to remote `quit`, exited zero and were confirmed gone with `pgrep`. One PID was reused. The audit found 675 saved snapshots and no remaining PID. The seven gated demos managed their own windows separately. `git status --short` was empty at `c71a3c8a`. No commits, outstanding changes or review processes remain.