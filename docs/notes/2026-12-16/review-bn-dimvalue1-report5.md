# Review BN, fifth read of `dimvalue1` (round 5 at `718de9eb`): the Codex reviewer's report, 2026-12-16, 10:13 to 11:24

The reviewer's last message, kept as it came (the Codex reviewer of rounds 1 to 4, who wrote none of the code). Its private tests, take-out outputs and scripts are in
`review-bn-evidence-fifth/`; the 913 windows' records stay in the session folder
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/fifth/`, which a reboot clears.

---

Not clean — wrong sketch geometry, edits to the wrong object and wrong saved numbers (N-101, law S(e)).

## BN fifth read · `dimvalue1` at `718de9eb`

Hold the merge. A wheel event can pass a queued mouse-down. A redraw can put a different object under the queued coordinates. The first queued click loses its tap history, and a drag already in progress can lose its selection. Each changed a saved file.

I used hidden 1320 × 820 release windows with private data, locks and named documents. I read whole fields and status with `ui … json=1`, verified typed replacements before Return, used compact node output only for selection metadata, and read saved JSON. Coordinates below are window-local. “Held” means input sent during the solve. In the private Rust pairs I explicitly withheld delivery of the answer. A remote observation alone cannot force delivery order.

## Findings

**1. Wrong point and constraint — wheel during a drag.** In the 200-curve sketch, use Pick, double-click Distance 1 at (704,377), enter 44 and Return. Press Point 58 at (489,316), move to (761,316), scroll `dy=120` there, move to (523,351), release at (533,362), then Fit and Save.

* Settled, the bar named Point 58. It moved from (−30,30) to (−30,20) and the file made 58 coincident with 49.
* Held, I read “Solving sketch”, then Point 57. The file moved 57 from (−40,30) to (−30,20), made **57** coincident with 49 and left 58 at (−30,30). Both files held [44, 2]. Refused 12 gave the same wrong point at [42.059482, 2].
* With a 100-point first move the settled drag put 58 at (−24,20). Held, the view orbited and the point stayed put. With 11 points both moved 58 to (−20,20). `main` and `28549000` kept the intended point. My withheld 64-curve test also moved 31 or 30 instead of 32.

`hold_ask_pointer` in `app/src/deferred_input.rs:764–792` queues the mouse events but lets the wheel change the view before the down is hit-tested.

**2. Wrong sketch renamed — wheel after a click.** In a long list without a pattern, double-click Diameter 1 at (571,335), replace 14 with 32 and Return. Click Sketch 5 at (139,307.5), then scroll `dy=151` there. Click Name, Cmd-A, type `Wanted5`, verify, Return, Fit, Save.

Settled, the bar selected Sketch 5 and the file renamed ID 7. Held, the bar selected Sketch 10 and the file renamed **ID 12**. Both contained [42.059482, 32]. This happened with Name entered immediately and after the answer. Without the wheel both renamed ID 7. `main` and `28549000` renamed ID 7 in all six cases each. I used the plain list to isolate scrolling because the initial pattern build could also move rows on the controls.

**3. Wrong sketch renamed — the answer moves a row.** No scrolling. Wait for the initial exact check of Linear Pattern 1 to finish. Edit its source circle from 14 to 32 as above. Click the visible Sketch 5 and immediately enter `Wanted5` in Name. Verify, Return, Fit, Save.

During “Solving sketch” the node for Sketch 5 started at y=386. I clicked (139,397.5). A new checking notice moved the row to y=449.4. Replay selected **Sketch 3** and renamed ID 5. Clicking the visible Sketch 5 after settling at (139,460.9) renamed ID 7. Both files held [42.059482, 32]. The same selection shift occurred at 16. `main` and `28549000` kept Sketch 5 when pressed during the solve.

Reusing the old pixel after settling selects Sketch 3 on all builds. A comparison of identical coordinates therefore passes even though the user pressed a different object. The before-click node snapshots are in `fifth/windows/renumber-tree-*/instant.tree`.

**4. Wrong number — fast second click across Return.** Fix the foot of a vertical line from (20,20) to (20,37), with 199 circles. Ask for the top point’s distance to the origin, 42.059482. Click the centre of Size (431.69,60) or Value (1232,373.4), Cmd-A, type 12, verify and Return. Click the same place again, type 40 and Save.

| Click times supplied to Makepad | Settled selection → file | Held selection → file |
|---|---|---|
| 100 and 100.1, either field | 0..2 → 40 | 2..2 → **1240** |
| 100 and 102, either field | 2..2 → 1240 | 2..2 → 1240 |

The refusal kept 12 in both fields. After typing, both displayed the number subsequently saved. Immediate digits gave the same split. Without supplied times I saw the split on 64 and 100 curves. At 200 both saved 1240. One 64-curve Value sample had already left “Solving sketch” by the read. The withheld test reproduced the split in both fields.

Makepad counts taps less than 0.5 seconds and five points apart. The first held down starts with `CxFingers::default()` at `deferred_input.rs:776`. `same_place_across_return` supplies **100.1 held and 102 settled**, so its settled side never makes that double-click. Keeping the tap count fails that test precisely because it expects 1240.

On `main` Size does not answer the dimension and both orders kept 42.059482. Value restored the old number, with a separate selection fault. Quick clicks saved 40 settled and 40.059482 held, slow clicks 42.0594824 and 4240.059482. I exclude that existing fault. The lost double-click in Size independently blocks this branch.

**5. Wrong number — drag starts before Return.** In Pick on the 200-curve file with the 2 mm circle, double-click Distance 1. Type 12 in either field. Hold the mouse down at its centre, press Return, move left and release. Type 40 and Save.

| Release offset from field left | Settled selection → distance | Held selection → distance |
|---|---|---|
| 5 points | 0..0 → 4012 | 0..2 → **40** |
| 14 points | 0..1 → 402 | 0..2 → **40** |

The diameter stayed 2. At the left, Size showed 2..0 during the solve before the refusal selected all. Sending 40 immediately also reproduced it. A down already delivered to the widget leaves its move and up outside the queue. The refusal then overwrites the selection. On `main` Size kept 42.059482. Value saved 40.059482 at the left and 440.059482 in the middle in both orders.

## What held

* All 30 original pairs matched. Left, middle and right insertions from both senders saved 4012, 1402 and 1240. Appending 5 saved 125. Select-all saved 40. Tree name and empty left panel followed by immediate or later 40 kept 42.059482. The Properties relation kept that number and gave the whole receipt below in both orders.
* The two fourth-read tests passed. They preserve my actions and loops but are **not literally unchanged**. The branch adds expected disk values, screen and selection comparisons and automatic frames, including on the row path without an explicit extra draw.
* Canvas −3 kept 10 by Return, Tab, blank, Save and Cmd-S. Deselecting and typing 8 left the next diameter at 2. Explicit replacement by 40 then circle or blank followed by circle saved [40, 2] at 64, 100 and 200 curves by Return and Tab. Insertion at the end saved [1240, 2].
* Earlier replays saved [12, 20], 14 by Return and Tab despite a later 9, 12 after Save and a later 3, and 24 after reselection. All three tester routes and 13 immediate placements saved 12. Both parallel routes gave a gap. Standing 18 survived before and after the pick, across Save and with picks first. From either field 0, −3, `abc` and `1/0` stayed selected on refusal, then saved 16 after correction. The impossible distance corrected to 40. Save and Cmd-S preserved 0.000000001 and 12.3456789 and named them in full.

> Distance 1 stays 42.059482 mm. Refused: the constraints cannot all hold. Conflicts with Vertical: Line 1, Fix: Point 1, Distance 1 = 12 mm. Sketch 1 has 597 degrees of freedom left. Circle 1 can still change radius. Vertical: Line 1

## Gestures, cost and limits

* Fresh double- and triple-clicks wholly during the wait selected the field text and saved 40 in both orders. On the same or another label, two or three taps followed by 35 saved [35, 14] or [42.059482, 35]. With a preceding nearby tap, a fourth tap wrapped to a single click in both orders.
* With delivery withheld, orbit and pan did not change the camera until replay. Three projected points then matched the settled camera. The hidden windows’ viewport pixels matched for ordinary orbit, pan and point drag. A wheel within orbit changed the result. Mouse and touch navigation could leave the navigation message instead of the refusal. Files matched without the wheel.
* Moving off Line before release did not start Line. Releasing on it did. Split releases, two targets, mouse and touch field presses, right-click then Fit, and close request then Cancel allowed the next ordinary click. The two-target field sequence saved 405 in both orders. I found no persistent capture on the following Fit or Size click.
* In the private focus test, losing and regaining focus while the whole press waited gave equal results. With down replayed, focus lost and regained, then up, only the settled bar appended “Fit to view”. Both saved 42.059482 and the next Size click worked. This is a synthetic difference. I did not reproduce native focus loss on `main`.
* On 200 curves the isolated worker’s edit used 869.1, 882.7 and 906.1 ms of thread CPU for refused 12 and 166.8, 165.4 and 176.0 ms for reached 44. This excludes waiting for display. All 113 consecutive remote readings before the refusal said “Solving sketch”. I cannot establish every displayed frame from polling. With the draw suppressed in the private test, the answer arrived but the press and 40 stayed queued behind it. Restoring draws released them and saved 1240.
* I did not obscure or minimise a native window, switch OS focus, or press real window chrome. I used remote close and synthetic focus events. I exercised a menu across redraw but could not establish a menu already removed by the answer before entry selection. I did not force a pattern to renumber or remove a row. I observed an actual row move. I did not externally suspend the worker in remote windows. Only the private tests control delivery. The whole app crate, volumes and full demo gate were outside this review.

## Shared behaviour and changelog

On `718de9eb`, `28549000` and `main`, Size by Return or drawing click saved Line 12, Circle diameter 12 and Rectangle 12 × 7 on 64 and 200 curves. A free Point 58 U entered during an ordinary solve saved 24. Constrained Point 2 stayed at 20 with an explanation.

On all three builds, sending Line and three clicks during an ordinary Value edit added **zero** segments versus two settled, for both 12 refused and 44 reached. This also happened on empty canvas at (336,695), (418,695), (418,738). Taking Line before the ordinary edit cleared the field. I exclude the shared loss under N-322.

The changelog describes the original corrections accurately but overstates ordering. Its rapid repeat double-click could leave [42.059482, 2] instead of [35, 2] on both builds. An intervening Value click fixed that sequence. The wheel could leave “Zoomed view” or the refusal on both. I reproduced the pending 40, Marks focus and “Finish the sketch first” on `main` after successful 44 and two Size/Tab entries. This head left 12 pending in my repeat series. Both saved 44. Demos and savehand have no diff from `28549000`.

## What the tables prove

`ask_ends/wait/press.rs` walks visible instantiated widgets, including list children. It recognises selected button IDs and texts, expands the fields to three offsets each, the list to three targets and the viewport to five. It asserts a count of 22. It does not enumerate every button, popup entry, scrolled-off row, scrollbar, splitter or window control. Menu checks opening only settled, then Escape and closure.

The 924 pairs cross 22 targets, three senders, refused 12 or reached 44 and seven hand-listed continuations. Mouse events go through drawn widgets and Makepad finger bookkeeping. `send` checks worker presence and the pending edit. `Win::after_input` draws but skips signal delivery while withheld. The general table releases after the continuation. Dedicated split-up and close cases deliberately release earlier.

Each pair compares both texts, available selection ranges, focus and its rectangle, picks, whole bar, ask ends and file bytes. The ranges lose direction. These are final readings before auxiliary Save or after explicit Save, not an assertion after every event. Both disk readings have hand expectations. The relation refusal with Stop has a hand sentence. Most screen expectations in the 924 are the settled reading. Earlier correction, gesture and sequence tables also use hand-built readings. The tap test’s unequal times and a redraw changing the object under a pixel are material gaps.

## Runs and take-outs

`T` means `cargo test --release --offline -p solid --`. `W` prefixes each filter with `ask_ends::wait::` and appends `--nocapture`. `P` adds `press::` to W. All runs used four build and test threads. Seconds are differences of `date` readings. Counts overlap.

| Command or isolated change | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 1 |
| `T dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::` | 0 | 519 | 0 | 0 | 1631 |
| `T visit::` | 0 | 29 | 0 | 0 | 847 |
| `T actions::tests:: refresh::tests::drafts:: sections::tests::` | 0 | 32 | 0 | 0 | 21 |
| `T tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 38 | 0 | 0 | 102 |
| `cargo test --release --offline -p solid-viewport` | 0 | 141 | 0 | 0 | 2 |
| `tools/gate/demos.sh demos/v0.5.sh demos/v0.8.sh demos/v0.10.sh demos/v0.12.sh demos/v0.22.sh demos/v0.30.sh demos/v0.31.sh` | 0 | 7 | 0 | 0 | 189 |
| `tools/gate/demos.sh demos/v0.3.sh demos/v0.4.sh demos/v0.7.sh demos/v0.11.sh demos/v0.14.sh demos/v0.15.sh demos/v0.16.sh demos/v0.17.sh demos/v0.19.sh demos/v0.21.sh demos/v0.24.sh demos/v0.25.sh demos/v0.28.sh demos/v0.33.sh` | 0 | 14 | 0 | 0 | 481 |
| `cargo build --release --offline -p solid` at `28549000` | 0 | — | — | — | 197 |
| Same at `3a4e2870` | 0 | — | — | — | 21 |
| Give presses through immediately, `T W bn_framed` | 101 | 0 | 2 | 0 | 62 |
| Omit replay frame, `T W bn_framed press::first press::second press::third` | 101 | 1 | 4 | 0 | 108 |
| Keep tap history, `T P same_place` | 101 | 0 | 1 | 0 | 10 |
| Omit finger swap on draw, `T P first second third` | 101 | 0 | 3 | 0 | 104 |
| Let move pass queued up, `T P move_to_save` | 101 | 0 | 1 | 0 | 11 |
| Private `T P bn_five` initial missing scroll imports | 101 | — | — | — | 5 |
| Private `T P bn_five` corrected imports | 101 | 3 | 3 | 0 | 17 |
| Private `T P bn_five` with Pick verified | 101 | 2 | 4 | 0 | 12 |
| Private `T P bn_five_cpu` twice | 0 each | 1 each | 0 | 0 | 6 each |

All five removals failed on content and were individually reversed in the private archive.

* Immediate dispatch failed `wait.rs:928,965`. Both unselected insertions and four tree pairs saved 40.
* No frame failed `wait.rs:928` for Value and `ask_ends.rs:100` for 39 press pairs, including 40 for 4012.
* Preserving taps failed `ask_ends.rs:100` in all four same-position cases, 40 for 1240, with the timing caveat above.
* No draw swap failed `ask_ends.rs:100` in 162 pairs, including the missing relation suffix.
* Move past up failed `ask_ends.rs:100` in all six sender × Return/Tab cases, [40] for [40, 2].

My corrected private tests failed at appended `press.rs:529,637,686,723` for quick taps, split focus loss, pre-existing drag and wheel. The first wheel probe orbited because Pick was not active. I corrected that setup and verified Pick before the final run.

## End state

913 directly managed hidden windows, 491 on the head, 112 on `28549000` and 310 on main controls. The controls used `2e40edb0` and a fresh `3a4e2870`. App, crates and Cargo files were unchanged through `6106415a`. All 913 acknowledged remote `quit`, exited zero and were confirmed gone. The gate managed its own demo windows. The audit found 7,676 readings and 946 saved snapshots. Records are in `fifth/observations.tsv`, `fifth/windows`, `fifth/quits`, `fifth/audit.out` and the run outputs beside [report5.md](/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/report5.md). No job of mine remains. `git status --short` was empty at `718de9eb`. No commits.