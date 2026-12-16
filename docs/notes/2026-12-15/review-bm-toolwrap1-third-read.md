# Review BM, third read of toolwrap1 (N-383, parts a to d), by the Codex reviewer, 2026-12-15, 15:50 to 16:41

The reviewer's last message, kept as it came. Its records are in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-toolwrap1/third/`; the outputs it cites are copied to
`review-bm-evidence/third/`. Ruled in decision N-390.

---

Clean by N-101

**BM · third read · toolwrap1 at `aa559682` · N-383(a)–(d)**

The named cases held, including the documented Recent exceptions and the repeated press. I saw no lost work, wrong command, wrong part or misdirected number. **Cut the changelog claim before merge.** There is a new case of unreachable Delete buttons outside the named selection. N-383 calls for limiting the sentence to the tested content and ending the rounds here.

## Findings and smallest true wording

1. **“The longest a tracked part asks” is false.** In a private copy of `docs/notes/2026-12-04/by-hand-9/parts/bushing-built.solid`, start at 1320 × 820 with the specified recovery offer, leave Recent closed, turn Section on, select Cut 1 and Shift-select Cut 2, Fillet 1 and Chamfer 1. Press Delete and narrow to 483. The question has 207 characters. Delete 9, Delete Cut 1, Cut 2, Fillet 1 and Chamfer 1 only, and Cancel all have bounds [0,0,0,0]. They stay gone through 489, have 5.90 of 22 points at 490 and are whole at 491. Cancel then said “Delete cancelled. Nothing was deleted”.

   Main at 483 showed all three at y=630.10, height 22, with x/width pairs 57.33/62.65, 123.99/294.08 and 422.07/52.93. On the branch they fit at 483 without recovery, or with recovery and Section off. Even Cut 1 plus Cut 2 asks 186 characters. Adding Circular Pattern 1 to the four makes 227 and loses all answers on **both** builds at 483. The long answer leaves little width for the label, and the buttons follow the vertical centre of that tall row. See `app/src/layout.rs:302–307`, `app/src/tests/toolbar_wrap.rs:89–90`, `third/extra.out`, `third/narrow.out` and `third/multinewoffer3.png`.

   **Replacement** — “At 820 points high including the title bar, from 483 wide the tested bars fit with Recent closed, including the Box 1/Mirror 1 and bushing Cut 1 Delete questions and the recovery offer for machined-cover-plate-revision-two.solid. Longer Delete questions can push every answer off the bottom. Ten Recent rows fit, with the losses listed below.”

2. **“Could not be reached” overstates the old loss at 760.** On main I clicked the visible pieces of Fit (19.02 points wide) and Union (1.13). They answered “Fit to view” and “Select two or more bodies: the first one selected is the base”, as on this branch. Front, Perspective, Section, the display controls, Cut, Intersect, Plane, Point, sketch Extrude through Hole and the last relation controls had zero bounds in their respective modes. Say **“At 760 several controls were cut or off the right edge.”** The new part takes five rows and both sketches seven before Section. Union starts at x=19 behind the separator, versus x=8 on the other feature rows. See `third/edges.out`.

3. **“At 1320 points the window is drawn as before” needs its exception inline.** I compared the seven states in `main_1320.txt` with both windows, accounting for the title. All 436 rectangles matched main. On the branch 429 matched at 1320. With “Pick a support edge or face”, Extrude through Hole moved left 2.958 points at 1320, 1.958 at 1321, 0.958 at 1322 and zero at 1323. At 1400 and 1501 all 436 matched. The table uses a shifted 1320 reference for right-aligned buttons, including a three-point allowance in that face sketch. It does not compare live main at each width.

   The two long support messages are outside the seven frames. At 1320 main had Extrude at x=1097.20 for “Part references need an exact support body” and 1125.53 for “Fixed sketch: no snaps or dimensions to the part”. Hole was gone. Both now have Extrude at 994.28 and Hole at 1279.37, width 32.63. “Checking support edges” also puts Extrude at 994.28. Say **“At 1320 the seven reference states keep their button positions except for the listed three-point face-sketch adjustment. Longer support messages now wrap.”** See `third/wide.out` and `third/finalcheck.out`.

## Windows, bounds and presses

I used private file copies, data and locks, hidden `--remote` windows and whole nodes from `solid-remote PID ui json=1`. I read `bounds` as [x,y,width,height] in points, plus full `name`, `value`, `states` and toggle state. No compact-tree values. Metal windows were 820 high. The dense sweep used the same 788-point body without the 32-point title. I compared sizes with the wide window, checked containment and pairwise intersections to 0.01 point and checked the Metal coordinates after subtracting 32 from y. The main comparison used the preserved `3ef2c71c` release that supplied the fixture. The layout, Delete prompt and plan, Recent, working files and recovery sources match the merge parent `b63f97fd`. I did not build main.

**483.** Objects 230 + divider 1 + divider 1 + Properties 250 leaves width minus 482 for the view (`app/src/layout.rs:315–339`). At 482 the plain part returned [0,0,0,0]. At 483 it returned [231,357,1,422], a sketch [231,391,1,388] and a face sketch [231,425,1,354]. This is a first drawable width. Recent can still consume the height.

I opened a part, Plane, Mirror, Box 1 with Mirror 1 then Delete, the bushing question, a front sketch and each of the four face-sketch messages. Section off/on gives 20 cases. I used an exact box face, a mesh face, Edit Sketch on the guide and large parts, and point undo/redo to catch the support check. Each case ran bare, with recovery, with ten recent files and with both. At and above 483 I read 391,216 rectangles in 5,160 width/state pairs, including every integer 483–580 for Recent and samples through 1501. No resting controls overlapped. All bare and recovery-only cases fit.

**Centre presses.** At 483, 603 and 1001 on Metal I covered all 80 cases, including the controls beneath each strip. Of 5,408 permitted targets per width, 5,405 had area at 483 and all did at both wider widths. I used the visible centre for clipped controls. At 483 I saw 5,185 focus responses, 80 toggles and 60 menus. At each wider width the counts were 5,188, 80 and 60. Save deliberately takes no focus. I pressed its 80 instances per width and separately completed Save on named private copies in all four strip conditions at each width. All 12 reported Saved.

I released ordinary buttons away from the target after reading focus, and completed clicks for fields, toggles and choosers. This checks hit targets separately from executing commands. All 400 Recent row presses and 80 recovery presses per width took focus. All 40 Section arrows opened the list. I repeated transient probes until the node still read “Checking support edges” on all 580 permitted presses per width. See `third/finalcheck.out`, `third/p-*.jsonl` and `third/arrow.out`.

**Delete.** Cut 1 alone asked “Delete Cut 1 and what is built on it: Hole 2? Revolve 2 and Sketch 2 go with them. Hole 2 is measured from an end of a round face that what goes may make”. That is 153 characters, under 155 as published. At 483 the three x/width pairs were 236.23/62.65, 302.88/115.19 and 422.07/52.93. Height was 22 at y=401.90 without Section and 469.90 with it. On separate copies I completed all three clicks with Section both ways, bare, with recovery, and with Recent alone. All 18 receipts matched. Delete 4 named Cut 1, Revolve 2, Sketch 2 and Hole 2. Delete Cut 1 only removed the cut with Revolve 2 and Sketch 2. Cancel deleted nothing. See `third/deleteclick.out`.

**Recovery.** I populated private recovery and recent records before launch. “Recover machined-cover-plate-revision-two.solid from less than a minute ago (hh:mm:ss)?” stood above every case. At 483 Open Recovered and Discard were [302.13,200.70,111.23,22] and [417.36,200.70,57.64,22] without Recent. In the Section face sketch the chooser was [169.53,505.40,23,22] and opened Front, Top and Right. At 300 it had zero bounds where main showed it.

### Published lower widths against the window

Each cell gives published / observed first whole width. I checked the boundary and one below where possible. The platform floor is 200 × 120 (`platform/src/screen.rs:7`).

| Bare state | Section off | Section on |
|---|---:|---:|
| Part | 200 / 200 | 207 / 207 |
| Plane or Mirror | 205 / 205 | 226 / 226 |
| Two-answer Delete | 215 / 215 | 244 / 244 |
| Cut 1 Delete | 304 / 304 | 315 / 315 |
| Sketch | 205 / 205 | 228 / 228 |
| Face sketch, all four messages | 228 / 228 | 291 / 291 |

At 303 and 314 the respective Cut 1 answers had 17.70 and 7.30 points of height. With Section at 300 all three were gone, while main showed 22. Recovery’s worst case matched 346, with only 13.90 points at 345. Recent alone matched the hand-back’s 425 for controls, failing at 424. The lower cuts included the last relation controls, On Face and prompt answers. The Section chooser was gone in a 200-point sketch.

### Ten Recent rows

The first and last rows at 483 were [0,177,483,22] and [0,429,483,22]. All ten stayed whole. Recent alone took the view with Section and two-answer Delete through **514 / 514**, and Cut 1 through **555 / 555**. The first restored heights were 17.80 at 515 and 7.40 at 556.

With recovery, **17 / 17 of 20** lost the view, through **579 / 579** at worst. It returned 4.40 high at 580. Last affected widths by state were 491 for part with Section, Mirror or two-answer Delete without Section and all four face sketches without Section, 530 for sketch with Section, 555 for Plane, Mirror and all face sketches with Section, 563 for two-answer Delete with Section and Cut 1 without it, and 579 for Cut 1 with Section.

| Both strips and Section | Published / observed last cut | Branch at 483 | Main at the affected widths |
|---|---|---|---|
| Cut 1 answers | 501 / 501 | All gone | All whole |
| Two-answer Delete | Within 501 / 491 | 13.90 of 22 high | Both whole |
| Cancel Mirror | 491 / 491 | 3.60 of 22 high | Side cut, 82.15–90.15 of 92.76 wide |
| Face sketch Flip | 497 / 497 | 6.60 of 28 high | Side cut through 489, whole at 490–497 |
| Face sketch On Face | 515 / 515 | 9.60 of 34 high | Gone through 495, side cut at 496–515 |

Main still drew the view in all 913 matching width/state pairs. Thus the view losses, the Delete cuts and Flip at 490–497 are new. The other affected controls already had side losses on main. I pressed Recent again at 483, 491, 497, 501, 514, 515, 555 and 579 in all 40 Recent cases. All 320 closures restored the controls and view, preserving recovery when present. At 483 the Cut 1 answers returned at y=545.30 and Cancel Mirror at y=536.40. Flip and On Face returned at y=533.40 and 530.40. See `third/gridtrial*.jsonl`, `third/matched.out` and `third/narrow.out`.

## What the tables protect

`app/src/tests/toolbar_wrap.rs:137–152,307–320,609–635,1172ff` joins six wrapping bars, two working-file strips and three prompts. The layout check reads the live column in both directions. The unnamed line is excused only as a leaf. The state list is still enumerated. The route test compares 12 distinct base sets reached by up to three Section, Plane, Mirror and Delete commands. Two Delete forms and four support messages expand the cases to 20, then four strip combinations to 80. That closes the present child list, not every possible sentence or popup.

Each geometry table uses 20 × 158 cells, every integer 483–600 then every 20 through 1400. It also measures below 483. For Recent it asserts the strips’ own controls, the overall last loss at 555 or 579, and a new drawing without either strip. It prints the individual losses. It does not lock each individual cutoff or close Recent in that same window. The click test uses the event handler for bare bars at 483 and 760, and the strips’ own controls at 483. The hidden-window presses above cover the other controls with the strips up.

**Popup and N-322.** At 483 turn Section on, ask for Plane and open Section’s chooser. Right [111.53,431,51,22] covered Front plane’s centre (130.27,444). The click said “Section Plane Right” and left the Plane question up. Main put Top there and chose Top. These transient menus can cover controls, and Escape dismissed them. In either sketch the arrow opened the list, but choosing Right at 483 or Top at 1320 left the field “Front” on **both** builds. In a part the field changed. See `app/src/tree_menu.rs:40`, `app/src/inspect_view.rs:67`, `third/menu.out` and `third/other.out`. The changelog correctly excludes the lower conflict, destination, close and status bars from this table. The question and offer keep their answers beside the wrapping label.

## Press and release

At 1320 × 820 I used left on Box (21.92,92) and right at (350,420), then narrowed to 760. I tried both press orders and both release orders. I also repeated left while right stayed down and repeated right while left stayed down. In each case the first release left Box under the pointer and the view at [231,153,278,626]. The last release put Fit there and the view at [231,221,278,558]. Left-up in the repeated-left case said “Added Box 1”. Widening while Front was held did not activate the Cylinder that later occupied its old position.

With an up event omitted, the other button’s click left Fit 3 points high at 760. At 483, 17 controls had zero size, and at 300, 31 did. Clicking the original button again restored all controls. The warning is accurate. The hold fixes row heights, not every x position or visible button during a resize. The six-row test also injects focus loss. See `app/src/layout.rs:586–594`, `third/hold3.out` and `third/other.out`.

## Runs

Offline release, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, elapsed seconds from `date`. Counts are passed / failed / ignored.

| Command | Result | Seconds |
|---|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | exit 0, no tests | 30 |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: tests::toolbar_wrap::` | 49 / 0 / 0 | 608 |
| `cargo test --release --offline -p solid -- working_files:: delete_question::` | 49 / 0 / 0 | 83 |
| `tools/gate/demos.sh demos/v0.3.sh demos/v0.8.sh demos/v0.10.sh demos/v0.12.sh demos/v0.33.sh` | 5 / 0 / 0 | 104 |

**Isolated changes.** I used an archive of HEAD in `third/trial` with `third/target`, applied one change with `git apply`, reversed it and checked source bytes. Commands used `cargo test --release --offline -p solid --` followed by the indicated filters, each prefixed with `tests::toolbar_wrap::`.

- **W** — `every_toolbar_button_is_whole_on_the_window_from_the_least_width`
- **C** — `every_child_of_the_column_above_the_view_is_a_bar_of_the_table`
- **H** — `the_view_does_not_move_until_the_last_button_is_up`

| Change and filter | Counts | Seconds | Observed |
|---|---:|---:|---|
| Intact W C H | 3 / 0 / 0 | 277 | Private build included |
| 483 → 463, W | 0 / 1 / 0 | 14 | 400 of 3,560 cells, no view in all 20 states at 463–482 |
| Omit `recovery_offer` from strips, C | 0 / 1 / 0 | 7 | Unlisted recovery_offer above view |
| Restore replacement on repeat, H | 0 / 1 / 0 | 8 | 1 of 6, PressedAgainRightHeld moved y=189 to 223 on left-up |
| Add bar and button, C | 0 / 1 / 0 | 7 | Unlisted review_bar |
| Add child to line, C | 0 / 1 / 0 | 10 | Unlisted child ID 0 |
| Remove Recent from layout, C | 0 / 1 / 0 | 7 | Table bar `00002b9240c868f0` missing from column |
| Restored W C H | 3 / 0 / 0 | 17 | All green |

All six failures were content assertions. Commands, diffs and outputs are in `third/times`, `third/*.diff` and `third/*.out`.

## Limits and end state

I did not press Open, Import STEP, Save As, Export STL or Export STEP in a window. I did not activate a Recent file or Open Recovered, discard recovery, test closing Recent by opening a file, force native focus loss, or execute every command to completion at every width. I did not sweep every width above 580 on real windows, all possible document names or selections, or retest the earlier rounds outside (a)–(d). No whole app, model, engine, volumes or other demos. An initial probe used `10` for the tenth Recent row, corrected to `a`. The old toolbar path defeated my Undo lookup in eight cases and one wide check. I reran them via remote Undo/Redo keys. Escape after the Section menu also cancelled Mirror on both builds, interrupting four 1001 checks. Fresh windows covered those four and all 12 Mirror/chooser combinations (`third/keygate.out`, `third/mirrorfix.out`, `third/arrow.out`).

**End state.** I recorded 648 direct hidden launches, each with a remote quit acknowledgement, exit 0 and a negative PID check by `pgrep`. Two PIDs were reused on later launches. The five stock demos used their own quit routines. I observed 15 demo PIDs and verified all gone, without independent per-demo quit logs. All 663 observed launches are accounted for in `third/pids`, `third/observe.out` and `third/end3.out`. Nothing of mine remains running. `git status --short` and `git diff main HEAD -- demos` were empty. No branch edits or commits. The report is `review-toolwrap1/report3.md`.
