# Review BM, second read of toolwrap1 (Codex, 2026-12-15, 13:52 to 14:25)

The reviewer's last message, kept as it came (it is fuller than its `report2.md`, which
stays in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/` with the evidence under `second/`). Ruled in decision N-383.

---

Not clean

**Classes under N-284 and N-376** — buttons cut or unreachable at a claimed width, and rows released with another button still down after a missed release.

I saw no wrong command, misdirected number or lost work. I would return `toolwrap1` at `d4835c00`.

[Full report2.md](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/report2.md>) · [Evidence and scripts](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/>)

## 1. Findings

### 1. Delete can lose every answer at 300 × 820

1. Open a private copy of `docs/notes/2026-12-04/by-hand-9/parts/bushing-built.solid`.
2. Turn on Section at 1320.
3. Select Cut 1, narrow to 300 and press Delete.

The status says “Nothing is deleted yet: answer Delete 4 or Cancel above”.

Delete 4, Delete Cut 1 only and Cancel all read **[0,0,0,0]**. Asking first and then narrowing did the same.

| Width | Section | Height of each answer |
|---:|---|---:|
| 300 | On | 0 |
| 314 | On | 7.30 of 22 |
| 315 | On | 22 |
| 300–303 | Off | 17.70 of 22 |
| 304 | Off | 22 |

At 315 with Section, Cancel worked and said “Delete cancelled. Nothing was deleted”.

The earlier main build at 300 with Section shows all three answers whole.

- Delete 4 — [53.23,468.30,62.65,22]
- Delete Cut 1 only — [119.88,468.30,115.19,22]
- Cancel — [239.07,468.30,52.93,22]

The question wraps in the width left by the answers. The controls are centred vertically in that tall row, below the added toolbar rows.

The table tests the shorter Box/Mirror question with two answers. The changelog’s statement that Delete keeps one row misses this loss.

Files: `app/src/layout.rs` lines 12–19 and 302–307, `app/src/delete_question.rs` lines 19–29 and `crates/model/src/document/delete_plan.rs` lines 523–537.

[Window at 300](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/new0w300.png>) · [Main’s rectangles](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/old0w300.json>) · [Boundary measurements](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/side2.out>)

### 2. Two omitted strips can hide Section’s chooser

I supplied private working-file data before launch, then added Box, picked its face, chose Sketch on Face and turned on Section.

**Recovery offer.** With an unanswered offer for `machined-cover-plate-revision-two.solid`, at 300 × 820 the recovery text was [11,251,107.13,134.20], Revolve Cut was [8,811.20,73.60,8.80] and the chooser was [0,0,0,0].

Even the shorter name `doc.solid` lost Offset, Flip and On Face.

**Recent.** In a separate run I seeded nine recent copies, opened the tenth by its launch path and clicked Recent at 300. All ten entries stood above the sketch. The chooser was gone through the 320 and 340 samples and back at 400.

Main’s chooser at 300 was [169.53,313.20,23,22] with the long recovery offer and [169.53,441,23,22] with Recent.

I left the recovery answers and recent document entries alone.

Files: `app/src/layout.rs` lines 157–162 and `app/src/working_files.rs` lines 774–798.

[Recovery window](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/trialwithoffer.png>) · [Recent window](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/trialwithrecent.png>) · [Comparison](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/extra_stacks.out>)

### 3. A repeated down forgets another held button

1. Press left on Box at (21.92,92).
2. Press right at (350,420).
3. Narrow from 1320 to 760.
4. Omit the first left release and send left down and up again.

With right still down, the view jumps from y 153 to 221 and Fit replaces Box at that point. The repeated left press added Box 1.

I also tried right down first, its release missing, left down on Box, shrink and another right click. The view moved before left up. No Fit fired.

At `app/src/layout.rs` lines 586–595 the duplicate-down case replaces the entire mask. A new press can account for that button’s missing release without proving any other button was released.

[Hold evidence](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/held2.out>) · [Repeated-button evidence](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/chord.out>)

## 2. Window checks and original findings

I used hidden release Metal windows with private paths, data and locks. Rectangles are window-local **[x,y,width,height]** in points.

I read complete nodes using `solid-remote PID ui json=1`, including paths, states, bounds, names, text and values. I checked the 32-point title bar in app grabs. No compact-tree values, field replacements or screen controls were used.

The main comparison used the preserved pre-wrap build at `3ef2c71c`. I checked that main’s layout, Delete question and plan, working-file, recovery and Recent sources still match it. I built nothing on main.

### Independent least widths

I compared each stack with its own 1320 draw, checking presence, natural width and height, bounds and pairwise overlap at every integer from 300 down through the stated limit and one below.

These are the lowest continuous passing ranges at height 820 for the fixtures.

| Stack | Whole from | One point below |
|---|---:|---|
| Part | 200 | Remote accepted 199, also whole |
| Part and Plane or Mirror | 205 | Cancel Plane or Right and Cancel Mirror only 5 high |
| Part and Section | 207 | On Face [8,803,52.02,17] |
| Box/Mirror Delete | 215 | Both answers 10.90 high |
| Section and Plane or Mirror | 226 | Same final buttons gone |
| Section and Box/Mirror Delete | 244 | Both answers 21.30 high |
| Sketch | 205 | Revolve Cut [8,789,73.60,31] |
| Sketch and Section | 228 | On Face [105.84,789,52.02,31] |
| Face sketch | 228 | Revolve Cut [8,795,73.60,25] |
| Face sketch and Section | 291 | On Face [64.45,789,52.02,31] |

All the engineer’s fixture limits agree with my measurements. Findings 1 and 2 prevent treating them as universal.

### Replays of findings 1 and 2 from the first read

With the native title bar and Section on:

- At 201–204 in a part, Offset had only 8 points and On Face was gone.
- At 200–209 in a sketch, the last row failed. At 200 the chooser was gone where main showed [169.53,161,23,22] and opened Front, Top, Right.
- At 240–261 in a face sketch, Flip and On Face were gone. At 240 the chooser had only 16 points.

Without Section at 200, Sketch Mirror and Revolve Cut each had 31 of 34 points.

I repeated all three ranges with the original default hidden backend, without native chrome. At 201 and 204 On Face was 15 high. At 200 in a sketch the chooser was gone and at 209 On Face was 7 high. At 240 on a face Offset had 20 points and the last pair was gone. At 261 Flip and On Face had 26 and 29.

These failures are outside the new claim. The changelog names the chooser regression correctly.

### Shorter windows

At 300 wide in the face sketch with Section, On Face ending at y 789 fit at height 789, lost one point at 788 and had five left at 760. Flip first lost a point at 785.

The changelog’s qualification to 820 high covers this.

### Centre presses and stack coverage

For the 18 stated cases I measured **1,199 width/state pairs** in the requested ranges.

At 300 I pressed **1,117 of 1,207 centres** across those cases. I excluded Open, Import STEP, Save As, Export STL and Export STEP in each.

I pressed ordinary buttons and released outside to preserve the stack, checking the receiving node.

- 1,076 focused targets.
- 18 Save buttons configured without focus. I separately clicked Save on 18 named private copies and saw “Saved…”.
- 19 check boxes. Marks went off ten times and Flip went on nine times.
- Four part plane fields opened lists.
- All nine chooser clicks gave Front, Top, Right. The sketch plane field itself took focus.

I did not execute every button’s command in every stack. The passing in-process click test checks actions separately.

I tried switching between Mirror, Plane, Delete and Sketch Front with Section on. I got replacement, cancellation or refusal. Row, Ring, Dimension, Sketch Fillet and Delete inside both sketch modes added no question bar. Row and Ring gave the size field’s place to “in the panel”.

I found no double question.

The test enumerates up to three commands from Section, Plane, Mirror and Delete and checks 12 bar sets. It cannot establish closure over variable Delete answers, Recent or recovery. Four texts in each face sketch make 18 states altogether.

[Measurement summary](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/summary.out>)

### Edit Sketch and the gate

I used a picked Box face, a mesh-only fixed face, mesh-only Edit Sketch 3 in `guide` and Undo/Redo of a Point in `large` from the areawait1 evidence. I repeated transient checks that finished early, including on private copies with extra construction lines.

All four sentences occupied **[11,381,167,34]** at 300.

- “Pick a support edge or face”
- “Fixed sketch: no snaps or dimensions to the part”
- “Part references need an exact support body”
- “Checking support edges”

Extrude stayed [8,415,50.95,34]. No control rectangle differed across the four sentences at corresponding widths.

An immediate Horizontal press after Undo gave “Checking support edges: the sketch can be changed when they are checked” in status, with and without Section. The toolbar kept the short text.

### Replay of finding 3 and other pointer checks

The original replay now passes.

Hold left on Box at (21.92,60), right down at (350,420), shrink to 760, release right. The default view stayed [231,121,278,658] until left up, then became [231,189,278,590] with “Added Box 1”.

With chrome the respective y values were 153 and 221. I tried both press orders, both release orders and the second press after shrinking. The view held until the last up. Right-first in the view panned or cleared selection.

Widening 760 to 1320 while holding Front did not add the Cylinder at the old point.

A fresh left down and up after a missing left up released the rows.

With a missing right up at (700,68), narrowing to 300 left **31 zero-size controls**, including Fit and Section. Three left clicks on Box, Sphere and Box left “Ready”. At 760 the 13 view/display buttons had only three points. Another right click restored the rows.

The changelog names focus loss and same-button recovery but omits this persistent clipping with other buttons.

The five-row test dispatches `WindowLostFocus` and passes. The remote has no focus-loss command, so I could not cause real window focus loss.

## 3. Also on main, excluded under N-322

- Holding Section and pressing Space twice with its keyboard focus showed and hid the strip. View y went 153 → 193 → 153 at 1320 on both builds, and 221 → 261 → 221 here at 760. At 300 Section’s On Face appeared at [64.45,585,52.02,34] and disappeared again.
- Main also ignored a left Box click after the missing right release at 760. The extra clipping comes from wrapping.
- At 300 the longer Delete questions for Cut 1 plus Cut 2, those plus Fillet 1, and Circular Pattern 1 alone lost their answers on both builds.

## 4. Tool lists

At 1320 I clicked Select, Move, Rotate, Measure and the sketch’s Line, Rectangle, Circle, Centreline, Slot, Path, Pick, Trim, Centre Rectangle, Point, Dimension and Arc on both `999069f9` and this head.

I compared node names, states, bounds and the background colour sampled inside each button from app grabs after moving the injected pointer away.

**All 208 comparisons agreed.** Arc lit alone. Dimension showed its instructions but no blue button on either build.

`Tool::ALL` and `SketchTool::ALL` now feed both syncs and the law table. Adding an unmapped variant fails compilation. The arrays are still handwritten. Exhaustive mapping alone does not force an already mapped variant into ALL.

The table asserts 15,704 changes and checks reached states. Arc, gestures, copy tools and selections are still listed separately.

For `CircleSelected(Line)`, I drew a circle, chose Pick and clicked its rim. “Selected Circle 1. Press Delete to remove it” became “Line: click the corners. Return closes the outline” on choosing Line. Clicking the rim again yielded “1 corner”.

This agrees with `sketch_ui.rs` lines 227–238 and 354–361 and `crates/viewport/src/view/drag.rs` lines 288–300. The removed state is unreachable by that route. The retained Pick case asserts Curve(1).

[Button comparisons](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/equal.out>)

## 5. Runs

All commands used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release and offline. Seconds came from `/bin/date`. Counts are passed / failed / ignored.

| Command at d4835c00 | Result | Seconds |
|---|---|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | Built with warnings | 0 |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: tests::toolbar_wrap::` | 43 / 0 / 0 | 246 |
| `cargo test --release --offline -p solid -- sketch_ui:: sketch_tools:: sketch_copies:: edit_gate::` | 325 / 0 / 0 | 1,080 |
| `tools/gate/demos.sh demos/v0.3.sh demos/v0.8.sh demos/v0.10.sh demos/v0.12.sh demos/v0.33.sh` | 5 / 0 / 0 | 79 |

All seven toolbar tests passed. All five demos passed unchanged.

## 6. Take-outs

I used private archives and a private target. The same build command at `999069f9` succeeded in 229 seconds.

My first private test attempts reused that build’s viewport, missing `forget_tap` and other methods. All six attempts and the restored check failed compilation in 10, 8, 7, 11, 9, 7 and 6 seconds respectively. I excluded them.

After verifying and refreshing the six changed viewport files in the archive, Cargo rebuilt the viewport. Each change below was applied alone with `git apply` and reversed with `git apply -R`. I verified restored source bytes against HEAD.

Each filter follows `cargo test --release --offline -p solid -- tests::toolbar_wrap::` with the name appended directly after the final double colon.

Running the three fully prefixed filters together passed 3 / 0 / 0 before and after in 52 and 26 seconds.

| Private change | Filter | Failure on content | Seconds |
|---|---|---|---:|
| Free on any up | `the_view_does_not_move_until` | 2/5, RightPressAndRelease and LeftUpFirst, view y 223 instead of 189 | 7 |
| LEAST 290 | `every_toolbar_button_is_whole` | 4/2,898, all four face texts with Section at 290, On Face [64.45,757,52.02,34] past body height 788 | 10 |
| TITLE_BAR 0 | `every_toolbar_button_is_whole` | 0/2,718 bad cells, separate margin assertion failed because the measured maximum fell to 262 | 8 |
| Omit Section with Delete | `the_stacks_are_every_set` | 12 reached versus 11 drawn, missing exactly the part bars with Section and Delete | 27 |
| Add Tool variant | `the_stacks_are_every_set` | E0004 at `measurement.rs:27`, refresh, picks and tests. No tests ran | 3 |
| Add SketchTool variant | `the_stacks_are_every_set` | E0004 at `sketch_ui.rs:85`, drawing, next and tests. No tests ran | 4 |

Each of the first four cuts returned 101 with 0 / 1 / 0. All four failed on content.

[Take-out results](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/retry.out>) · [Run times](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/times>)

## 7. Limits and end state

I did not run:

- The whole app crate, volumes, other demos, model or engine suites.
- A current-main build.
- A real window focus change.
- The five prohibited file actions.
- Every possible history, filename, question, height or button sequence.
- The first read’s unrelated numeric and modelling probes.

Two early large-document probes and a retry missed a changing Sketch 3 row name. I corrected the lookup and reran them. My first old-build helper expected the newer node path. I quit that window directly by client, so its cleanup retry found it gone. The corrected replay succeeded.

**The tree is clean at `d4835c00`.** The demo diff was zero bytes and there were no branch changes under crates or vendor. No commit or branch edit.

Of **147 hidden launches**, all 132 direct windows logged remote quit and were checked gone with `pgrep`. The five stock scripts owned the other 15, used their quit paths and passed. I confirmed those PIDs gone too. The gate removes passing logs, so I did not independently read each demo quit acknowledgement. PID 16665 was reused in a later demo.

[Complete PID list and final checks](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/end.out>) · [Direct quit records](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/pids>) · [Demo process records](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/second/observe.out>)

Nothing of mine remains running.
