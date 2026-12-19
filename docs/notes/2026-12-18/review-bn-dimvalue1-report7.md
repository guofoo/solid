# Review BN, seventh read of dimvalue1 at d4650ac1 (Codex, 2026-12-18, 15:51 to 17:47)

The reviewer's report (`report7.md` in its folder), kept as it came. Its loose evidence files are in `review-bn-evidence-seventh/`; of its 448 windows only the finding's two folders are kept (no pictures, no locks; parts as `.solid.unchecked`).

---

Not clean — wrong saved diameter from input accepted during an ask’s solve (N-101, N-434).

## BN seventh read · `dimvalue1` at `d4650ac1`

**Hold the merge.** When Save or Cmd-S sends the ask’s value, a double-click and an accessibility change made during “Solving sketch” can start a second ask and change a different dimension. I saved **[44, 16]** where the law requires **[44, 2]**. Main kept **[44, 2]** in the distinguishing case.

I used hidden release windows with private data, locks and named files. I read whole fields and bars with `ui … json=1`, checked replacements before Return, used compact nodes only for selection offsets and read the saved JSON. **D** is 42.059482 mm, the distance to the origin from (20,37) on a vertical line fixed at (20,20). The window fixture has 200 curves. Pairs below are distance and diameter in mm.

## Finding 1 · Save leaves the worker unprotected

1. Choose Pick, double-click Distance 1 at (704,377), replace D with 44 in Value and click Save. I read “Solving sketch”.
2. Double-click Diameter 1 at (448,418) and send `ui act set_value node=<Size> t=16 json=1`. The remote said `handled`. The bar still read “Solving sketch” with no refusal.
3. Let the answer and write settle. The first file held [44, 2]. The bar now began “Diameter 1 = 2 mm. Type its value and press Return, or Escape to keep 2.” Value had focus and **both fields held 16**. Save wrote [44, 16]. Sending the second Cmd-S during the first solve also left [44, 16] on disk before any later Save.

Both first Save routes and both sending fields reproduced it. On main, starting in Value, the same accessibility sequence left Value 2, Size 16 and [44, 2]. Starting in Size on main never sent 44 to Distance 1. On the branch, Return as sender refused the click and text, kept 44 and left the diameter at 2. Tab also protected the edit. Save should give the same refusal, keep the first write and open no second ask.

Evidence under `seventh/` includes `repro7.py`, `actual7.py` and `windows/{seven,base}-independent-value-save/`. The private 64-curve test withheld delivery. In all three senders, replacing 44 with 34 and typing 5 grew the queue from 2 to 6 after Save or 3 to 7 after Cmd-S. A later Save wrote 345. Return and Tab added nothing and kept 44 (`private71.out:93–111`).

`app/src/save_hand.rs:83–90` starts the field edit through `panel_text.rs:241–242` and ends the ask. The worker starts with `ask: None` at `dimension_edit.rs:205`. The normal field exit attaches the ask at `commands.rs:113–114`. Save skips that step, so `ask_input.rs:49` treats the wait as ordinary. Keep the ask’s origin on the pending Save edit through delivery, even after the prompt closes. Cross the sending command with the input tables.

## What held

- **Round 6, both fields.** Send 12 with Return, then 13, Tab and Fit. Both fields stayed at 12, selected in the sender after refusal. No second solve started. Typing 1 then 40 afterward saved 140. Typing just 40 saved 40. With and without Fit, direct replacement or `ui type` to 34 followed by Key5 in the wait kept 12 in both fields and saved D. Outside the wait both showed and saved 345.
- **Rounds 4 and 5.** Early field insertions and early tree or panel clicks with digits kept D. Settled edits saved 4012, 1402, 1240 and 125. A wheel between down and up with first moves of 11, 100 and 272 points left points 57 and 58 at (−40,30) and (−30,30), with [D, 2] or [44, 2]. A retry at tap time 100.1 after 100 selected 0..2 and saved 40. At 102 it left 2..2 and saved 1240.
- **Ten changed files.** I checked the 1,031-row inventory and replayed the ten number changes. Three senders × two circle-click timings drop the early 40, so all six keep [D, 2]. In each field, dragging before send to 0..0 or 0..1 cannot insert the refused 40. All four keep D. With digits after delivery the same selections gave 4012 and 402. My extra diameter stayed 2.
- **Live gestures.** Field drags retained their selection. On a label, row, blank canvas or point, down itself blurred Value and started the solve before Return. The gesture continued across early, split and late release. Point 58 moved to (−22,24). The files kept [D, 2]. Hover, wheel, scroll, resize, redraw and synthetic position and DPI changes remained live. A new touch was refused. Releases, bare modifiers and held Return repeats were quiet. A second Return and Key5 with Return held got the typing note.
- **Private dispatch.** Paste metadata, composition updates and commit, range replacement, IME Done, handle phases, copy, cut, clipboard, menu Save, long press, drag/drop, pinch, mouse and touch added no queue entries on Return. I checked fields, selections, focus, picks, bar and disk. A 9 immediately before delivery was refused. With no intervening draw, 40 after delivery saved 40 from either field.
- **Earlier queue.** With the ordinary worker gated, I queued the next dimension, 13, Tab and 40. At the ask’s send nine entries remained. Fresh 9 and Tab added none. After an ordinary Value edit, 13 was refused and the earlier 40 saved 40. After drawing a circle at 12, a picks-first diameter reached 13 and disk held [D, 12, 13]. A separate second ask after delivery showed no old note and saved [D, 16] or [44, 16].
- **Accessibility.** On the protected wait all 16 returned `ActionResult::Disabled` (3) through the platform callback. Remote errors said typing for set value, replace text and set text selection. They said click for focus, press, toggle, expand, collapse, increment, decrement, select, add/remove selection, show menu, dismiss and custom. The tree handled scroll. Scroll into view was unsupported there without a refusal. Immediate retries handled press and the three text actions. Focus returned `fallback`.
- **Bar and Close.** At 1320, 760 and 483 points the note came first. At 483 the long refusal retained “Distance 1 stays 42.059482 mm. Refused: the constraints cannot all hold.” and shortened the tail at “Sketch 1 has 597…”. The 44 receipt fit. Hover, release, Shift and redraw kept the note. Wheel, Fit, Escape and focus cleared it. Even an unsupported increment or scroll on Fit cleared it, a notice-lifetime issue without a file change. Close during the wait deferred its prompt. Cancel and Save kept D or 44. Remote quit worked during the wait.

## Costs of the cut and shared behavior

**N-434.** After Return, early Cmd-S left all six files byte-identical, the title starred and Close asking. A later Save wrote D or 44. The bar said “Solving sketch — typing not taken, please type again.” then “What you typed while the sketch was solving was not taken.” It never claimed a save. The key injection’s `ok` only acknowledges delivery. The wording could name Save. A refused row click followed by 40 after delivery still edited the prior selection, as decided. The changelog describes this protected wait, retries and tap counting accurately but overstates coverage when Save starts the solve.

**N-322.** My main binary was `3a4e2870`, with no diff to `aecc0de5` under app, crates or the Cargo manifest and lockfile. Round 4 was `28549000`. All 22 ordinary drawing and edit files matched across the three builds. Line, Circle and Rectangle by Return and drawing click at 64 and 200 curves kept 12 or 12 × 7. Point U reached 24 and a constrained 20 stayed 20. Three Line clicks during an ordinary solve still left 200 curves against 202 settled. Main’s ordinary Value queue also accepted a second label plus keyboard digits, replacement plus 5 and Undo during Save. I exclude those shared outcomes. The Size accessibility action changing the second diameter distinguishes finding 1.

## Tables and take-outs

The 228 event and 192 accessibility cells use hand-listed 19 and 16 inputs, three senders, 12/44 and Fit or no Fit. They start with Return. The 924 press cells walk drawn targets and cross 22 targets with three senders, two values and seven continuations. The 252 corrections include 48 without a press. Save as a continuation misses Save as the sender.

The harness counts the worker, checks pending state and withholds signal delivery through the input. The control omits refused input while retaining platform tap counting where exercised. Notes, kept numbers, settled correction expectations and selected receipts are hand-written. Waited fields, normalized selection ranges, focus, picks, bar, ends and file bytes largely come from the omitted-input control. Equal mistakes, selection direction, intermediate writes, title and actual platform result can escape comparison. The queue counter covers Event, TextAction and Focus. The source guard checks spelling and order. A direct call failed it at `direct.out:42`. A helper passed it at `indirect.out:40`. The event table caught both with 36 red cells each.

Each cut compiled alone in the archive and was reversed and checked byte-for-byte. These were content failures.

| Cut | Evidence under `seventh/` |
|---|---|
| Allow Escape | `allowkey.out:167,214` queued 1 for 0, 12/228 red |
| Allow text | `allowtext.out:50,104,158,211` text/paste queued 1, composition 3, 36/228 red |
| Allow replacement | `allowreplace_text.out:49,120` queued 1 for 0, 12/192 red |
| Allow press | `allowpress.out:49,78` queued 1 for 0, 12/192 red |
| Announce held Return | `repeat.out:45–48` typing warning for plain “Solving sketch” |

## Runs

I exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Seconds come from `date`. `T` is `cargo test --release --offline -p solid --`. `I` expands to `ask_ends::wait::press::input::` joined to the following filter. `G` is `tests::sources::the_ask_filter_precedes`. Isolated tests used `--nocapture`.

| Command or isolated variant | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 1 |
| `T dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::` | 0 | 538 | 0 | 0 | 2381 |
| `T replies:: visit:: worker_failures:: working_files::` | 0 | 79 | 0 | 0 | 1665 |
| `T actions::tests:: refresh::tests::drafts:: sections::tests::` | 0 | 32 | 0 | 0 | 40 |
| `T tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 40 | 0 | 0 | 235 |
| `cargo test --release --offline -p solid-viewport` | 0 | 141 | 0 | 0 | 2 |
| `tools/gate/demos.sh demos/v0.5.sh demos/v0.8.sh demos/v0.10.sh demos/v0.12.sh demos/v0.22.sh demos/v0.30.sh demos/v0.31.sh` | 0 | 7 | 0 | 0 | 266 |
| `tools/gate/demos.sh demos/v0.3.sh demos/v0.4.sh demos/v0.7.sh demos/v0.11.sh demos/v0.14.sh demos/v0.15.sh demos/v0.16.sh demos/v0.17.sh demos/v0.19.sh demos/v0.21.sh demos/v0.24.sh demos/v0.25.sh demos/v0.28.sh demos/v0.33.sh` | 0 | 14 | 0 | 0 | 1337 |
| Escape · `T Iwindow_events` | 101 | 0 | 1 | 0 | 342 |
| Text · `T Iwindow_events` | 101 | 0 | 1 | 0 | 85 |
| Replacement · `T Iaccessibility_actions` | 101 | 0 | 1 | 0 | 67 |
| Press · `T Iaccessibility_actions` | 101 | 0 | 1 | 0 | 64 |
| Repeat · `T Iheld_return_repeats` | 101 | 0 | 1 | 0 | 11 |
| Direct · `T G` | 101 | 0 | 1 | 0 | 11 |
| Helper · `T G Iwindow_events` | 101 | 1 | 1 | 0 | 80 |
| Direct · `T Iwindow_events` | 101 | 0 | 1 | 0 | 90 |
| Private 71 · `T Ibn_seven` | 101 | 3 | 4 | 0 | 20 |
| Private 72 · same | 101 | 1 | 2 | 0 | 16 |
| Private 73 · same | 101 | 1 | 1 | 0 | 12 |
| Private 74 · same | 101 | 0 | 1 | 0 | 13 |
| Private 75 · same | 101 | 0 | 1 | 0 | 17 |
| Private 76 · same | 101 | 0 | 1 | 0 | 9 |
| Private 77 · same | 0 | 1 | 0 | 0 | 10 |

Private 71 includes the outstanding Save failure. The other reds were harness assumptions about an initially empty queue, signal bookkeeping or attempts that never established two waits. I compared queue growth per input and used a distinct large circle for the drawing transition. Private 77 reran only the backlog test.

## Limits and end state

I did not drive physical devices, a native IME, system clipboard, native menus, an external assistive client or a real monitor move. I used window events and synthetic geometry for those cases. I did not force a permanent worker hang, establish overlapping waits from a Line chain, or independently reproduce every older changelog limitation. The full crate, volumes and full merged demo gate were outside this read.

I started **448 private windows** across 366 head, 60 main and 22 round-4 runs. Each acknowledged remote `quit`, exited zero and was seen gone. The two quit-during-solve probes deliberately had no Save. `seventh/observations.tsv` contains 4,332 readings. Demo windows were managed separately by the gate. No review process remains. `git status --short` is empty. No commit or worktree edit.
