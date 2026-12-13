# Review AS, second read of `smalls2` at `f631ccb7` (Codex): not clean, 2026-12-13

The reviewer's final message and its report, word for word, as they reached the architect at 06:34 (the read ran from 05:25 by its own first line; its log starts at 05:24). The prompt it answers: `review-as-smalls2-second-read-prompt.txt`. What followed: decision N-283. Paths in the report are relative to its folder `read2/` in the session folder `scratchpad/codex/review-smalls2/` (cleared by a reboot); its scripts, its tables and the frames of its findings are copied in `review-as-2-evidence/`.

---

## The final message

**Not clean.** [Full report and evidence](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-smalls2/report-2.md)

**Findings, worst first**

- **Code.** At 900×700 rename Box 1 to ten “Mounting” words plus “middle”, then pick its front. The tag shows “Selected the front of …”. Head puts the receipt offscreen and clips the hint. Fillet’s “Picked” disappears likewise.
- **Code, merge.** Four `seed_off` tests fail. The panel says “until Hole 1 is enabled.” The tests expect “enabled” without the period.
- **Code.** Reverse the bracket’s first extrusion, select Sketch 4. Five lines at 900 instead of the receipt and closing words. Selecting Linear Pattern after Count 9 gives seven. The synthetic 637-character test misses the actual selection path.
- **Code and rulings.** A 300-word rename loses its beginning. A long caption hides the sole mark. One-line text moved up three pixels.

**Checks**

1. Rename exits, Delete dependencies, numeric refusals and successful finish counts passed.
2. Private reversions produced content failures. The claimed five fitter failures were not reproduced as stated.
3. All 16 picks matched. Camera unchanged. Covered controls answered. Nine lines covered 146 points vertically at 900.
4. All 16 demos passed in 440s, including v0.20, v0.24, v0.30 and v0.34.
5. Diameter and tangent survived together. Mirror notice whole. Four failures reproduced in 39s.
6. Six volumes and saves identical. Volume gate 39/39 in 205s.
7. Changelog needs corrections above.

App 243 passed/1168s, model 15/15s, engine 459/365s.

Unverified floating tooltip, overlapping choice/dialog, absolute maximum, unchanged first-read cases and excluded suites. Hand-back 6 absent.

Detached clean at `f631ccb7`. All 61 direct windows confirmed gone. Nothing left running.

---

## The report

# Not clean — AS, second read at f631ccb7

1. **Code, visible receipt lost.** At 900×700 give Box 1 ten “Mounting” words plus “middle” and pick the front. The tag shows the selection. The head marks it offscreen, gives the hint the full width and cuts that too. The covered Fillet click succeeds but “Picked” disappears in the same way. See more900headhint vs more900taghint, v900-picked. A visible status must survive a long hint.
2. **Code, merge red.** Suppress the seed of a repeat and inspect the repeat. Four seed_off tests reject the new final period. The head reproduces all four on content. The panel itself is readable.
3. **Code, selected notices defeat the cap.** At 900×700 reverse the bracket’s first extrusion and select Sketch 4. Five lines instead of the short selection and closing words. Count 9, select another row then the Linear Pattern, seven lines. The test’s synthetic split does not match the real selection path.
4. **Code and rulings, visibility limits.** The rename of 300 words plus END loses its beginning at 900. A tip takes four lines, as can a three-line receipt plus closing. The only marked row can hide its mark behind the ellipsis, leaving a direction to no visibly marked row. The old narrow-window example in the record is obsolete.
5. **Code, one-line text moved up three pixels.** Same node origin and camera, different baseline. No observed lost work, changed file bytes, volume or wrong final pick.


Started Sun Dec 13 05:25:10 PST 2026. Detached and clean. Artifacts and date results in read2/.

## Window replay • item 1

**Not clean. Code, N-261(1c).** Open read2/parts/reverse.solid (by-hand 7 bracket with Extrude 1 reversed), wait for history, select Sketch 4. Full reference at 2550 has 637 characters. At 1320×900 it ends at “Mirror 1: The repeated feature leaves pieces that do not touch.” plus “There is more: select a marked row in the tree to read it” (914×58). At 900×700 the label is 494×97, **five lines**, including “The edge Extrude 1 edge (Line 4 / Line 5) no longer ends … keep it as it is now.” and the closing words. Expected “Selected Sketch 4. There is more: select a marked row in the tree to read it”. See read2/frames/{full,long-1320,long-900}.{png,txt}. In app/src/selection.rs gesture_status folds change_notice into the receipt and sets holds.notice. Failure text takes the same route. By refresh.rs:167 there is no separate selected notice for fit_status to drop. The 637 test supplies the desired split itself. The judge accepts any height with zero retained rows.

**Record and ruling.** In hub.solid pick Hole 1, Circular Pattern, first move (650,490) at 1320×900. Resizing to 900 keeps the entire “… or choose X, Y or Z. The right button offers Select Other, for a face or an edge behind it.” No spurious closing. That prompt alone occupies four lines at 900 and seven at 640 (hover*). The absolute “Only a receipt longer than three lines” needs to account for prompts and tips too if those are distinct, as N-261 requires them whole.

In s4-twofail select Linear Pattern 1. Count 5 shows “… count or plane.” in the panel. Count 9, rename to “West wing. Inner holes beyond mounting slots”, select Plane 1. At 1320, 900 and 640 the entire notice is omitted, never split inside the name. The tree hides the only mark, so the instruction “select a marked row” has no visible target (ruling 9, known). See count5*, name*, west*.

On normal Hole 1, s4-twofail Linear Pattern 1 after Count 4, and b-flange Circular Pattern 1, Return, Tab and clicking the Name label gave only “Renamed to Corner holes”, “… Upper holes” and “… Outer holes” respectively. A click on Sketch 1 commits Bottom holes and leaves “Selected Sketch 1”. On Plane 1, Delete then Escape says “That is all of Part 1. That is all of Part 2.” for twins, adds “and what other parts build on it” only for Part 1 in s4-twofail (Pin depends on it), and no clause for plain. Cylinder Radius and Box Width 12.34567 then -1 each say “it stays 12.34567”. On the link Fillet 1 at r4 (19598.262) and r11 (failed), also Chamfer 1 size 4 (18662.419) and 11, “1 edge picked: Extrude 1 edge (Line 1 / top)” and “4 edges in all”. Corresponding UI dumps and frames are beside one another in read2/frames. See replay.py and replay.txt.

## Window and camera • items 1, 3 and 7

**Code, receipt lost, regression from tag.** At 900×700 open box900.solid, select Box 1, Iso, Fit, wheel -600 at (440,390). Rename the box to ten “Mounting” words followed by “middle”. Wait for the exact body. Click the middle. Tag shows “Selected the front of Mounting … middle” at (11,669), 771×22. Head gives the entire row to “Flat face of Mounting … middle, 6000 mm2. Shell, Hole or Sketch on Face” (889×22, itself cut on the right). The selection receipt is **offscreen**. At 1320×820 use eighteen words and (650,450), same result. See more{900,1320}{head,tag}hint. At 900 even Fillet’s click through the 3-line tip at (352,651) leaves “Picked: … edge (bottom / front) …” offscreen, although the panel confirms “Picked: 1 edge, 100 mm in all”. v900-picked and v1320-picked. The Fill status_box competes with an unconstrained Fit hint (layout.rs:475ff). The demo checks UI text, which includes offscreen labels. The tag clips the hint too. Expected a visible whole receipt, and room for the hint.

**Code, selected notice reproduced on other rows.** With Count 9 select Plane 1 then Linear Pattern 1. Its own notice appears all the way through Copy 9, four lines at 1320 and seven at 900 (more*sel9), although the edit itself could omit this very notice. In reverse, click (110,605) through the painted text at 900. Fillet 1 selects, its own notice and closing take four lines, six at 765. See more900treeAfter and more900otherWidth. At 1320 the covered Fillet row likewise answers (more1320treeLong, treeClick). Even with the proper split, a three-line rename plus closing words can require four (Count 9, Plane 1 named with 19 “Mounting” words at 900, closed19). N-261 needs to allow for closing words or provide them elsewhere.

**Code and limit of N-277.** At 900 a 65-word “Mounting” rename takes nine lines. Eight rise above the last. Opaque ground begins at y=513, covering the bottom 146 points of the 538-high view from x=231 to 505, plus the lower tree and Roll Back. At 1320 it takes five lines and covers 69 points vertically. A 2,703-character name (300 words plus END) is accepted, with no observed cap. v900-300 shows 36 rows of ink, missing “Renamed to” and the start of the name. The ground covers the full 538-point height of the left 274 points of canvas, the tree, and toolbar controls. This is beyond the listed strip and breaks “receipt whole”. At 640×700 with 65 words the canvas is 158×538 (v900-65at640), so the changelog’s old 137-point figure needs retiring. At 1×1 the bar really is offscreen. Item 9 and the lack of a minimum (11) are listed.

**Code, one-line paint.** s3-rect-return, Sketch 1. The label starts at (11,789) or (11,669), as on the tag. Its ink moved **up 3 pixels**, y=795–804 to 792–801 at 1320 and 675–684 to 672–681 at 900 (ground.txt, threshold red < 180 on the text). The label changed from 114×22 to 914×20 at 1320. Measure keeps the height of the view with no hint. The seven tag comparisons in pixels.txt and *.diff have no differing toolbar or canvas pixels. The linear pattern loses the old horizontal scrollbar and gains the stop, Count stays put. The fillet’s extra run line pushes later properties down in the scrolling panel.

view2.txt (the first view.txt read before exact geometry, superseded) records the face at (650,450)/(440,390) and the bottom/front edge at (372,771)/(352,651). All 16 picks matched after settling. Canvas (231,121) 838×658 or 418×538. All common camera pixels matched across 1/2/3/5 or 1/2/3/9 lines, respectively. The repeated move, move 40 right and move back named edge, face, same edge. Right-click Select Other draws on top (v900-menu). Wheel and drag from the covered strip gave “Zoomed view” and “Orbited view” (more*headbefore/after for a drag starting covered). StatusGround forwards to its inner View with no hit handling. The ordinary hint remains to the right. Choose axis opens its X/Y/Z menu while three lines remain. Delete replaces three lines with a confirmation and “Nothing is deleted yet …”. Those two controls do not geometrically overlap the ground. No separate widget tooltip surfaced on Fillet hover. No tooltip definition found in app/src. The status hover itself clears on moving off. See side.py, view.py, layout.py and accompanying frames.

## Merge • item 5

Both sides survived in relations.rs at slots 3 and 9. Sketch Front, circle at (-60,-12), type 100, line from origin to (30,0), Arc, click (30,20). “Outline added: 1 diameter dimension”, “Arc tangent to Line 1: click its end”, “Arc radius 10 mm, joined and tangent to Line 1”. arcmerge.solid stores diameter 100 and tangent on curves 2 and 3. In s4-twofail Mirror Linear Pattern 1 about Right plane, suppress Hole 1. “Hole 1 suppressed. Linear Pattern 1 and Mirror 1 repeat nothing while it is”. Select Mirror 1. “Selected Mirror 1” in bar, “The repeated feature, Hole 1, is suppressed: Mirror 1 makes nothing until Hole 1 is enabled.” in 227×57 panel at both sizes. Linear Pattern likewise. These are one-line bars. The creation receipt includes 3 of 6 and all three misses in four lines at 1320×900 (seed-on). Also made the circular pattern directly from hub, Y axis, waited for 6 of 6, Return gave only “Renamed to Corner holes” (circ6-return).

## Results so far

The targeted head app run passed 243 in 1168 seconds by date, including 233 sketch_tools, six bar_fit, rename_exits, field_numbers, the missing-copy stop and converted angles. field_numbers was the last to finish. No individual worker wait failed or reported a limit. The model’s delete_with_dependents 13 and fillet_runs_on 2 passed in 15 seconds together. git diff v0.34.3 HEAD --stat -- vendor is empty. The app looks up engine FinishRun data on current and nested meshes, with the model using the input for a failed finish. No kernel import in the new app code.

## Parts • item 6

In 62 seconds, all six exact displayed volumes matched the frozen tag, each pair of saves had equal hashes and cmp exit 0. See files.py, files.txt, *-save.solid and frames. Numbers are displayed mm³ and bytes.

| Part | Volume | Bytes |
|---|---:|---:|
|a-shaft|28279.78|3583|
|b-flange|103329.314|2665|
|c-link|20318.584|3730|
|pad|7875|1509|
|disk|114039.813|865|
|round|19910.692|3837|

## Rule-outs • items 2 and 3

Archive of f631ccb7 in read2/archive with a private target, restored files between groups. See revert.py, revert.sh and date records in times.txt. Intentionally failing tests below failed on content. Engine on the unchanged head passed 459, no ignored tests, in 365 seconds.

* out1model 199 s, two failures. Treat any other deleted part as dependent and both the generated Alone/Attachment/PlaneSupport cases and s4-twofail reject the extra clauses.
* out1app 1302 s, six failures and three passes. Drop the note floor, Fixed(0) vs Fixed(42). Remove ellipsis, “Item: the caption is cut with no ellipsis drawn”. Blank edges_said, r4 Some(""). Remove the final stop, n4_inspecting… ends in “count or plane”. Revert field_own in commands.rs to Some(id), all nine row/exit combinations append the cut count (4/4, 3/3, 6/6). Use show_number on refusal, 101 fields across 13 row kinds checked, Box “40.012” vs “40.012346” and Cylinder “15.012” vs “15.012346” among the failures.
* out2model 18 s, one failure, one pass. Clear the exact mesh run metadata. Expected owner 9, picked 1, edges 4, got []. out2app 21 s, four failures, two passes. The r4 label stopped at “1 edge picked: Extrude 1 edge (Line 1 / top)”. In the same build return all text without fitting. The three direct fit tests failed, including 637. The tree and panel sizing checks remained green.
* outsplit 23 s with the old punctuation splitter adapted to the new signature. Three failed, three passed. The tip, whole-piece check and r11 panel path failed. The synthetic 637 case passed this variant. I did not reproduce five failures solely from ignoring pieces, as reported for round 2. Different inputs and mutations are recorded here.
* oldbuild 13 s and demoout 13 s. Replaced only layout.rs with 005e67e9. Ran the v034-status-over-view step in three starts, skipping earlier assertions to reach b and c. Replaced the final positive wait with an assertion on the settled result. At 1320×900 (a) 838×721 vs 838×738, (b) moving 40 right kept “edge (bottom / front)” instead of front face, (c) click (338,851) left “Under the pointer …”, no “Picked:”. All three quit and pgrep checks passed. The harness catches the expected assertions, see demoout.txt.

## Additional checks of the record

last.txt and clear.txt confirm the three-line hover returning to “Fillet: click the edges. Return takes every edge of Part 1” with no residue. At 900 through the 300-word receipt both Box (85,218) and Select (484,21) answered, although the words obscured them. tip900-19 shows the 19-word receipt alone in three lines. seed-extra-900 gives the two-line suppression over the unchanged view, and the 227×134 notice on the Mirror is complete. Selecting the last repeat gives “Picked: Part 2” for both Fillet and Chamfer. Linear Pattern defaults to “2 copies of Hole 1” and 3 of 3, Count 2 gives 2 of 2. Depth 19.9996 mm, typed circle at origin “1 coincident with the origin, 1 diameter dimension”, unsnapped two-click circle “Added closed outline”, typed slot “2 vertical, 4 tangent, 1 parallel, 1 diameter dimension”. Projected edge says “Selected Line 4. Press Delete to remove it”. The listed examples Angle 1 = 89° and Length 3 = 32 mm remain.

## Merge failure • code, tests

The engineer's merged/app.txt at f631ccb7 finished with **1215 passed, 4 failed, 2 ignored**. I ran the four failures separately (seedcheck.txt, 39 seconds). All four fail again. In app/src/refresh/tests/seed_off.rs:93,157,308, idle_panel ends “until Hole 1 is enabled” or “until Cut 1 is enabled”. selection/panel.rs now adds the terminal period. The generated repeat chain, flange Circular Pattern, link Mirror and shaft Linear Pattern all receive “enabled.” This is a conflict in expectations with the new single-missing-copy stop, not a hang. Keep the stop and align the seed assertions. Suppressing the seed and selecting the repeat reproduces the actual words on the window.

Extra isolated layout reversions in the archive: the status floor alone changed to Fit fails against Fixed(28) in 12 s. The first note command matched no text, a positive control only (outnote, 1 pass, 6 s). Restoring the actual note_row to a fixed 42 fails with “3 lines do not show” in 5 s (outwrap). All archive sources were restored to head after the private runs.

## Gates, coverage and close

All 16 requested demos passed together through tools/gate/demos.sh in 440 seconds, including the v0.34 step. The old v0.12 status function applied to my saved static nodes sees Selected Sketch 1 on one line but returns empty for two, three and five lines (oldreader.txt). The current gate reads by widget path. The volume gate took 205 seconds, 39 bodies compared, 0 not compared, all as recorded.

- PASS v0.1.1-checks
- PASS v0.1
- PASS v0.10
- PASS v0.11
- PASS v0.12
- PASS v0.2
- PASS v0.3
- PASS v0.4
- PASS v0.5
- PASS v0.7
- PASS v0.8
- PASS v0.9
- PASS v0.20
- PASS v0.24
- PASS v0.30
- PASS v0.34
demos: 16 passed, 0 did not

Date results follow. Each run’s full command and timestamps are in read2/times.txt and its output in read2/<run>.txt. Nonzero exits are the expected mutation failures and the unexpected seedcheck. The first view harness caught a parsing error on offscreen nodes and used an early approximate response. Only view2 is used for picks. The private demoout script catches its three failed assertions individually.
- build exit=0 elapsed=25 s
- replay exit=0 elapsed=51 s
- view exit=0 elapsed=8 s
- view2 exit=0 elapsed=25 s
- layout exit=0 elapsed=14 s
- side exit=0 elapsed=44 s
- merge exit=0 elapsed=25 s
- files exit=0 elapsed=62 s
- app exit=0 elapsed=1168 s
- model exit=0 elapsed=15 s
- engine exit=0 elapsed=365 s
- out1model exit=101 elapsed=199 s
- last exit=0 elapsed=22 s
- clear exit=0 elapsed=2 s
- out1app exit=101 elapsed=1302 s
- out2model exit=101 elapsed=18 s
- out2app exit=101 elapsed=21 s
- outsplit exit=101 elapsed=23 s
- oldbuild exit=0 elapsed=13 s
- demoout exit=0 elapsed=13 s
- seedcheck exit=101 elapsed=39 s
- outstatus exit=101 elapsed=12 s
- outnote exit=0 elapsed=6 s
- outwrap exit=101 elapsed=5 s
- demos exit=0 elapsed=440 s
- volumes exit=0 elapsed=205 s

**Limits and skips.** No separate floating tooltip could be elicited. Hover-in-status, menu overlap, choice-list opening, and Delete confirmation were exercised. The choice list is outside the painted strip and the confirmation replaces the status, so no overlapping-frame proof for those two. I measured the 65-word case and a longer accepted input, not an absolute maximum. The old demo reader was checked against captured nodes, without restoring every old demo expectation or rerunning the gate on the old scripts. I did not re-run the first read's independent D and engine edge-name mutations, all previous unchanged modeling edge cases (including both approx1 paths, all trim/every-edge variants, all angle examples and rollback Sketch on Face), the whole app, status tables, whole model or other demos. Those unchanged limitations are not newly certified. The aggregate field test passed, without tracing the length of each successful internal wait. No wait failure was observed. The engineer's hand-back 6 was absent at close. I checked the available merged app log directly. I did not wait for or certify their unfinished runs.

No source changes, no commit. At close f631ccb7 is clean and detached. All 58 direct starts and three isolated old-layout starts have remote quit and pgrep confirmations. No surviving reviewed PID or remote path in read2. Gate finished and its private demo output directory is empty. No review process left running.
