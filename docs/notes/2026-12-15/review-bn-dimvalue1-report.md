# Review BN of dimvalue1 (Dimension asks for its value), by a fresh Codex reviewer, 2026-12-15, 17:06 to 17:41

The reviewer's last message, kept as it came. Its folder is
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/`; the records copied from it are in
`review-bn-evidence/`. Ruled in decision N-393.

---

Not clean — a Size entry can change another dimension, a closed prompt can take later digits, and new receipts can give a false number.

Review BN on `dimvalue1` at `87ea419a`. I would hold the merge under N-101. I used `5b57745f` as the control. Local `main` was at `3b2eab09` when I began. Only documentation differed on its side of the common base. I built the base app in a private archive and repeated the finding sequences there.

[Report and evidence folder](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/report.md) — `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/`

### Findings introduced by the branch

1. **Wrong dimension, laws 2 and 5.** Draw horizontal lines from (20,20) to (30,20) and (20,40) to (40,40). My fixture also has a separate circle. Place Length 1, click Size, type `12` and leave it without Return. Click Line 2 and empty space. The bar asks for Length 2 at 20. Value has 20 selected, Size still reads 12. Click Size again, press Return without retyping. The bar says “Length 2 = 12 mm” and the file holds **[10, 12]**. With one extra digit `3`, Size reads 123 and the file holds **[10, 123]**. Even a Save between placements allows the transfer. Return on the first Size instead gives [12, 20]. Base refuses the second Return with “Click the first point before entering a size” and keeps [10, 20]. `sketch_ui.rs:868–870` calls `ask_from_size` only on Return. `dimensions/ask.rs:179–184` assigns the surviving text to whichever label is selected then. Evidence in `branchsizecross`, `branchsizeMore`, `branchsizeHold` and their base controls.

2. **A completed edit still takes input, laws 1, 3 and 4.** In a 64-curve sketch (63 circles and one horizontal 10 mm line), place Length 1, type 14 and press Return or Tab. Wait for “Length 1 = 14 mm” and canvas focus. Type `9` on the canvas. The bar still says 14, Value now has 9 and Save writes **9**. A separate Escape after the completed Return says “Length 1 kept at 14 mm” and leaves Dimension active. Small-sketch controls keep **14** after the digit and cancel Dimension on Escape. Base also keeps 14 after Return and the digit. `commands.rs:97–98` returns when the worker takes the edit. `dimension_edit.rs:250–256` publishes the result without ending the ask. See `latent-bigret`, `latent-bigtab`, `latent-bigesc`, `bigbase-next`.

3. **Save and clicks leave a prompt active, laws 1, 5 and 6.** On a 10 mm line, type 12 in Value and click Save. Read “Length 1 = 12 mm” and “Saved”, canvas focused, file 12. Type 3 on the canvas and save again. Value takes 3 and the file changes to **3**. The base keeps **12** (`change-clicksave`, `oldchange-clicksave`).

   It can also happen after deselection. Place a diameter on a circle centred at (−30,−30), radius 10. Type 24, then click Pick or Save followed by Pick. Click empty space, verify no selection, then single-click the 24 label. The bar says only “Diameter 1 = 24 mm”, the canvas has focus and Value reads 24. Type `9` and Save. Both routes write **9**. With Return before Pick, exactly the same later steps save **24**. Base saves 24 in all three. `ask.rs:81–89,143–145,202–210` filters the stored ask by current selection without clearing it on deselection. The old ID matches again. See `latent-{blur,save,ret}` and `compare-{blur,save,ret}`.

4. **Wrong number in a new sentence, laws 1, 3 and 4.** Give a line `0.000000001`, Return, Pick, double-click the label. The prompt begins “Length 1 = 0 mm” and also says “Escape to keep 0.000000001.” Escape says “Length 1 kept at 0 mm”. The field and file hold **1e−9**. With `12.3456789`, the new Escape says 12.346. Refusing 0 on that reopened dimension says “Length 1 stays 12.346 mm”. The file holds **12.3456789**. Base already rounds an ordinary receipt, but Escape on the reopened value says “Edit cancelled”. The branch newly asserts what it kept and what it stays at using the rounded label. See `ask.rs:69–76,113–115,151–157`, `latent-{tiny,round,roundedBad}` and their controls.

### Replays and window checks

I drove hidden release windows by remote pointer and key events, using private paths, data and locks. I read the whole status, picks and field nodes with `ui json=1` and checked text after typing before Return. Only selection offsets came from compact metadata. I read the saved JSON and recomputed lengths, distances, radii, diameters and angles from the saved geometry. The per-window sentences, selected label, focus, ranges, field text and numbers are in `observations.tsv` and `windows/<case>/states`. The `labels-*.png` sheets are crops of real remote frames.

* The tester’s 10 mm line, Dimension, line, place, 1, 2, Return saved 12. Size then 1, 2, Return saved 12. Picks first then Dimension saved 12. Each of **13 separate windows** with no wait request between placement and the two digits read 12 before Return and saved 12. This proves the end result. The Rust pre-frame test controls the exact frame order.
* The placement bar read “Length 1 = 10 mm. Type its value and press Return, or Escape to keep 10. Sketch 1 has 2 degrees of freedom left. Point 1 can still move”. Length 1 alone, Value focused, 0..2 selected. Return reported 12, with canvas focus and 12 drawn. Both routes on parallel horizontals measured 20 and saved `distance_to_line` 12.
* Zero on the line left the file byte-identical at 10, Value focused with 0..1 selected. A retry reached 16. With a vertical line from (20,20) to (20,40), bottom fixed, distance of the top to the origin cannot reach 12. Return and Tab kept 12 selected and named Vertical and Fix. A click also reported refusal and acted. File **44.72136**, refusal **44.721**, Save added “Kept 44.72136”.
* The 560-case sweep crossed 35 routes in each of a plain sketch and a sketch on a face with immediate digits and Return, Size Return, typed Tab, typed click, typed Save, invalid `abc` and Return, plain Save, and typed Escape twice. Every placement check with a pretyping read had one picked label, Value focused and the full range selected. Immediate runs read after the digits. Four reads saw “Saving ...” after file publication. Fresh repeats through “Saved” confirmed the receipts. **All 560 checks of kind, saved number and geometry passed.** I repeated the 70 Escape cases for frames. These were single-prompt tests. The failures above needed other exits, extra input or different precision.

| Maker | Placed | Reached and saved |
|---|---|---|
| Line | Length 10 | 12 |
| Two points | Distance 20 | 12 |
| Point and line | Distance 20 | 12 |
| Parallel lines | Gap 20 | 12 |
| Point and centreline, near or picks | Radius 15 | 12 |
| Same, far label | Diameter 30 | 40, offset 20 |
| Arc | Radius 10 | 12 |
| Angled lines | 36.869898° | 12° |
| Circle | Diameter 20 | 12 |
| Horizontal axis | Distance 10 | 12 |
| Part edge | Distance 30 | 12 |
| Round rim | Centre distance 10 | 12 |

Each row used tool, picks and label double-click except the far label, which used tool and double-click. The tool explicitly says “Click to place the label, across the axis for Diameter or on the near side for Radius. Change it with Measure as.” A person can tell at that step. Picks have no placement prompt. The drawn labels showed 12, R12, Ø12, 12° or Ø40 as applicable. Untyped and refused cases kept the placed figure, with the angle displayed as 36.87°.

* A plate edge and round rim gave reference Length 120 and Diameter 60 across all 12 combinations of surface, route and shape. The labels showed (120) and (Ø60), the reference alone was picked and the canvas kept focus. No Value prompt. Digits and Return each said “it measures the part”. Files held 120 and 60.00000000000001. Raw nonparallel support edges were refused, and a support corner against the axis was redundant.
* Backspace on 12 gave 1. Left then 5 gave 152. Left then Delete gave 1 and kept the dimension. Cmd-Z in the field restored 10. `12,5` saved 12.5, `1+2` saved 3. Negative, letters, empty and radius 0 were refused. Angles 0, 180 and 360 saved as entered.
* Two quick lengths saved [12, 17]. A length and circle saved [12, 17]. Finish Sketch, Circle, Pick, tree row, Fit, Top, Roll Back and a canvas click took Value 12 and reported it. Roll Back also said to finish first. Resize kept the draft and Save wrote 12. After Return and after a click the saved sequence through two Undos and Redos was 12 → 10 → absent → 10 → 12. After Escape it was 10 → absent → 10. Undo clicked with 12 still typed took it and undid it, saving 10.
* Sketch Fillet gave radii 8 and 7 without asking. A Line entered via Size outside an ask saved length 25 once the open path was kept. Vertical on a horizontal line with picks held refused coincident endpoints, adding no dimension.

### Also present on the base

* Save and Cmd-S with 12 pending in Size write 10 and leave 12 in Size. Tab moves to Finish Sketch. Clicking away leaves the text, and Finish can discard it. These omissions predate the branch. The transfer into another dimension on a later Return is new. Size Escape on this branch takes three presses through clearing Size, keeping the value, and cancelling the tool.
* A click directly on a circle while a length has 12 or rejected 0 opens the next dimension without the first receipt. Files hold [12, 20] or [10, 20]. Both builds lose that receipt. On the branch `dimension_at` posts a status that consumes `ask_said`, then `open_ask` replaces it. The empty-click table misses this.
* With two 24 mm circles, double-click Diameter 1, type 27 and click or double-click the visible Diameter 2 label. Both builds say “No outline selected”. A subsequent 9 leaves [27, 24]. Return before the switch lets the same click select Diameter 2, or a double-click open it and save [27, 9] (`true-*`, `oldtrue-*`).
* Ordinary receipts already round 12.3456789 to 12.346 and 1e−9 to 0. The new keep and stays sentences are addressed above. Both builds also replace a refused zero on the 64-curve worker path with 10 and canvas focus. Clicking away there saved the accepted 14 without its receipt.

### Edit Sketch while support edges are checked

I used a private copy of the by-hand stair part, Sketch 4, with two 12 mm horizontal construction lines added for targeting. Line 8 had Length 2. I observed `part_ready` change from “Checking support edges” to “Pick a support edge or face”.

* **Placement during the check.** Tool and picks both said “Checking support edges: the sketch can be changed when they are checked”. No Value opened. Immediate 1, 4 changed nothing. Return after refused picks gave the Line sentence about three corners on both builds. Separate saves after the check had no new dimension. Retrying on empty space or by picks opened Length 3 at 12 and saved 14. My first tool retry hit a newly visible arc and saved a distance to the rim of 14. I repeated at (1010,620) for the length.
* **Check starts under an open prompt.** Set 14, then 16, reopen and Undo. During the new check, 1, 8 put 18 in Value while Length 2 showed 14. Return, Tab, canvas click and Cmd-S all refused with the check’s words and retained the text. After the answer Value still held 18 with focus. A fresh Return saved 18. The base left focus on Undo and saved 14.
* **Double-click and immediate digits during the check.** No prompt instructions. Value took 14 while the selection said 12. The same four exits were refused, the file stayed unchanged and the text survived the answer. Only a fresh Return applied 14. Same on the base. The three gate tests passed. The remote cannot establish which keys arrived before Draw.

### What the Rust table actually covers

* `app/src/dimensions/ask_table.rs:42–184,1047–1142` defines local Kind, KINDS, Shape, Route, ROUTES, STATES and KEYS. The exhaustive match on production Constraint forces a compiler decision for a new variant. Nothing forces the new kind into KINDS or a new gesture into the manually repeated test list. The size check compares local lists and fabricated constraints with one another. A new route to an existing relation can pass unnoticed. Double-click has one maker, Length. Point-origin and line-circle do not have separate rows.
* 21 × 5 × 15 gives 1,575. **195 are omitted.** Double-click Over contributes 15 because opening an existing label adds nothing. ToPartEdge Reference contributes 30 because its sketch point is local and the all-external analogue is PointLine. Five Reference shapes account for 30 each. Arc and Circle have no matching converted curve in the guide. The converted lines are parallel, so no angle between them. The sketch centreline and horizontal datum are local, so those relations fail the model's all-external test. Those are reasonable limits of this fixture. They do not establish impossibility on other parts. DistanceToRound is skipped before counting, outside the 195 despite the header. A disc makes this driving case accessible.
* `expected` writes the kind and name by hand, including the different radius and diameter. The checker compares them to the made constraint and its name. Over looks at the old highest ID on refusal. It checks conflict text except for the part edge. Unnamed also skips bar-name checks on reference picks and the two-point tool reference. Other checks include the prompt wording, 12, focus, selected ID, tool, Escape and reference wording. The target comes from the new ID or current selection. The initial number, units/sign, full text, freedoms, unchanged value and much of the refusal and label expectations come from the resulting document and production formatters. It does not independently check the full geometry, the actual cause of refusal or the exact label. A substring can satisfy a drawn-number check. No direct text selection assertion. Tab and Escape get unedited text. Size always ends in Return. ClickTyped hits empty space. SaveTyped drops faults containing “first” and tests containment.
* `Win::open` uses a widget tree without a window, real document and simulated turns. KeyDown, TextInput, KeyUp, focus/actions and Draw enter App::handle_event. The pre-frame row types before Draw. The view gets a synthetic down, then the test calls sketch_pick with supplied position, additive flag and label ID. Toolbar clicks inject Clicked and Size sets focus. These bypass real hit testing and parts of dispatch. Only SaveTyped and SaveUntyped read a real saved file. Other cells round-trip in memory. Drawn text comes from the test hook. The held-gate cases control ordering deterministically.

### Demo audit

`git diff main HEAD -- demos` changes **19 expectations**, 18 under law 1 and one under law 4. The hand-back grouped three v0.12 lines into one row. Only quoted expectations changed. No step, input or wait changed. The first eleven still compare the full sentence, including “Type its value and press Return, or Escape to keep” and the original freedom suffix.

| Script and line | New check |
|---|---|
| v0.5 466 | Length 1 = 60 mm, 1 freedom, Point 3 |
| v0.5 472 | Length 2 = 40 mm, fully constrained |
| v0.5 502 | Distance Point 6 to Line 4 = 15 mm, 1 freedom, Point 6 |
| v0.5 507 | Distance Point 6 to Line 1 = 15 mm, fully constrained |
| v0.8 531 | Length 1 = 40 mm, 5 freedoms, Arc 1 centre |
| v0.8 537 | Distance Point 1 to Line 2 = 60 mm, 4 freedoms, Arc 3 radius |
| v0.8 543 | Radius 3 = 3 mm, 3 freedoms, Arc 3 centre |
| v0.8 550 | Distance 1 = 20 mm, 2 freedoms, Arc 3 centre |
| v0.8 555 | Distance Point 17 to Line 4 = 20 mm, 1 freedom, Arc 3 centre |
| v0.8 560 | Distance Point 17 to Line 1 = 20 mm, fully constrained |
| v0.10 537 | Length 1 = 20 mm, Sketch 2 fully constrained |
| v0.12 344 | “Dimension added” becomes “Type its value and press Return” |
| v0.12 348 | Same ask-only substring |
| v0.12 368 | Same in the helper |
| v0.22 193 | “Added D” becomes that ask-only substring |
| v0.30 182 | “Dimension added” becomes that ask-only substring |
| v0.30 271 | “Dimension cancelled” becomes “Distance 1 kept at” |
| v0.30 372 | “Added Distance Point” becomes “Distance Point 1 to Line 2 = 30 mm. Type its value” |
| v0.31 179 | Same ask-only substring in an unused helper |

At v0.30 line 271 the first Escape no longer checks tool cancellation. Its check only establishes the keep receipt. Line 220 still checks cancellation without an ask. EscapeTwice checks cancellation and Pick on the second Escape in the tool cells. Line 376 remains a reference. These changes meet N-381 and N-385.

### Unmodified runs

All builds and tests were offline. I exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` for every run. Seconds are differences of `date` readings. Counts are passed / failed / ignored.

| Command | Result | Seconds |
|---|---|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | Passed | 1 |
| `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: edit_gate::` | 202 / 0 / 0 | 795 |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 38 / 0 / 0 | 83 |
| `tools/gate/demos.sh demos/v0.5.sh demos/v0.8.sh demos/v0.10.sh demos/v0.12.sh demos/v0.22.sh demos/v0.30.sh demos/v0.31.sh` | 7 / 0 / 0, each PASS | 178 |
| Private base control, `cargo build --release --offline -p solid` | Passed | 207 |
| Hidden sweep, `sweep.py` and `verify.py` | 560 checked including four receipt rechecks | 739 for initial sweep |

### Taking repairs out one at a time

I used a private archive of HEAD and its own target directory. Each row ran `cargo test --release --offline -p solid -- dimensions::ask_table::` between `git apply` and `git apply -R`. I verified the restored app byte for byte and checked the worktree after each. All six failed on content. No cell depended on a panic or timeout. Counts here are Rust tests, then distinct failing cells.

| Cut | Passed / failed / ignored | Seconds | Cells and examples |
|---|---|---:|---|
| 8, common kind decision | 26 / 1 / 0 | 174 | 75 of 75 Gap Picks, all 15 keys in Free, Last, Over, Reference and Unreachable. Angle in place of DistanceToLine. Over named Parallel as the conflict. |
| 2, holding early keys | 5 / 22 / 0 | 174 | 63 DigitsBeforeFrame, 21 each in Free, Last and Unreachable. Saw 1 for 12. The separate gate test saw 12 for 14. |
| 2, Size transfer | 6 / 21 / 0 | 92 | 63 SizeReturn and 63 SizeAfterDigits, the same three states. Saw 40 for 12 and the first-point sentence. |
| 4, Escape handling | 5 / 22 / 0 | 92 | 63 Escape and 30 tool EscapeTwice. First Escape cancelled or deselected. The separate canvas test saw “Dimension cancelled”. |
| 5, putting the value first | 6 / 21 / 0 | 81 | 63 ClickTyped, all 21 makers in the same three states. “No outline selected” lost the value. |
| 7, reference key answer | 18 / 9 / 0 | 117 | 36 Reference cells, nine each for Digits, DigitsReturn, Return and DigitsBeforeFrame. The bar kept the label or gave the Line sentence about three corners. |

### Limits and cleanup

* I did not use the system clipboard, IME, owner’s desktop, physical keyboard, OS focus switching or native file panels. Source at `deferred_input.rs:710–733` refuses clipboard events while focus is moving. I did not verify paste on a window. I read text before Return, so I did not send an unread Return before the first frame. I did not force every gate timing or retry N-373’s historical double-click races.
* The window sweep covered the listed driving makers in ordinary sketches and on a face, with separate conflict and reference probes. I did not cross every key with Last, Over, Reference and Unreachable on every shape, or cover every datum, vertical-axis and line-to-circle variant, mirrored support orientation or minimum positive float. I did not independently redraw every Rust fixture. Exploratory misses included an unfinished Line, pending support, a redundant circle, and a two-length double-click that selected Line 2 instead of its label. I retried the line, supports, and label switching with the cases above. Some setup windows ended before Save.
* I skipped the five other cuts (law 1 placement and sentence, law 3 Tab, retained text and wording), the base’s full red table, whole app and model/engine suites, volumes and demos outside the seven requested. Build warnings included `makepad_os` and an unused test variable.
* **916 direct hidden launches**, including base controls, retries and setup windows. All ended by remote `quit`, exited 0 and were checked gone with `pgrep`. My first private stair fixture had a duplicate Line 6 and failed to open. I sent remote `quit` to PID 91573 directly, so its cleanup retry found no endpoint. I corrected the fixture and reran. Gate-managed demo windows are separate. No review task remains running. HEAD is `87ea419a`, `git status --short` is empty, and I made no commit.
