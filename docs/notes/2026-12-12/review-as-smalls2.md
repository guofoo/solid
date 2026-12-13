# Review AS of `smalls2` (Codex, fresh), 2026-12-12, at `b2dd2bd4`: not clean; five demos red, three false sentences, two repairs with no cell

The reviewer's final message, then its whole report, as they reached the architect at 22:44. The prompt: `review-as-smalls2-prompt.txt`. Frames, parts and scripts: `review-as-evidence/` (parts under `.solid.unchecked`). What followed: decision N-261.

---

**Not clean.** [Full review, reproductions and evidence](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-smalls2/report.md>)

- **Code, inherited.** Link r5.5 shows approximately 19000 mm³. Save and reopen shows failure and 20318.584 mm³ on both builds.
- **Code.** Rejecting radius −1 says “it stays 12.346” with 12.34567 in the field. A suppressed Hole claims two copies. Deleting a shared plane falsely describes independent parts as dependents.
- **Code and ruling N-256.** The 637-character status takes five lines at 900×700. “West wing. Inner holes…” cuts after “West wing.” Circular Pattern directs users to a marked row for a hidden tip that no row contains.
- **Code.** Rename Hole 1, Return still says “Renamed to Corner holes. 4 of 4 holes cut”.
- **Code.** Removing the ellipsis alone or blanking the panel’s run line leaves their relevant tests green.

**Demos — 7 passed, 5 failed, 4677 seconds**

PASS v0.1, v0.2, v0.4, v0.7, v0.8, v0.10, v0.11.

FAIL v0.1.1-checks (precision), v0.3 and v0.5 (circle), v0.9 and v0.12 (status position).

**Side probes**

A — Narrow windows overflow. Exact-width, Unicode and scrolling checked.

B — Far edge, Chamfer, unrelated failure and reopen checked. Successful r4 omits propagation.

C/D — Last-row pick, Count 2, 269°, radius dimension and rollback checked.

**Runs** — Engine 459 passed/521s. Model 13/17s. App 140/1279s. Volumes 39/131s. All six file and volume pairs matched. Seam clean.

Skipped suites as instructed. Additional omissions and unsuccessful probes are listed in the report. Repository unchanged. All 98 hidden launches confirmed gone.
---

## The report (`report.md`)

# Not clean — review of smalls2 at b2dd2bd4

Five demos failed. The most important findings and reproductions are summarized under Closing checks and verdict. All six comparison saves matched, and the volume gate passed.

Started Sat Dec 12 20:34:43 PST 2026. Detached, clean. Frozen v0.34.3 comparison only. N-256 absent on first read, main ended at N-255.

N-256 appeared during setup and was read. The release build finished at 20:35:11, exit 0 (build.txt, one dead-code warning). The hidden app reports Metal, Apple M5 Max, software false. Each named frame in this report has its accessibility snapshot beside it in frames/. All parts are private copies or derivatives. The suffixes 1320 and 900 mean 1320×900 and 900×700 unless stated otherwise.

## Findings from the first replays

1. **Code, A and D.5. A cut can give false instructions.** Take b-flange through Hole 1 only (parts/hub.solid), select Hole 1, Circular Pattern, first hover over the top. At 1320 the end is “or choose X, Y or Z. The right button offers Select Other, for a face or an edge behind it.” At 900 it is “or choose X, Y or Z. There is more: select a marked row in the tree to read it”. No marked row contains that tip. See hover-1320, hover-900 and unmarked. The once-only tip has been consumed. app/src/parts.rs adds it, refresh.rs fit_status assumes every omitted sentence belongs to a marked row. The brief's premise about omitted messages is false for tool prompts.
2. **Code, D.4. Sibling parts are called dependents.** In s4-twofail select Plane 1 and Delete, cancel. Parts 2 and 3 get “and what other parts build on it” too. For a minimal example keep just rows 1–5 (twins.solid), two independent sketches on Plane 1 with their own extrusions. Delete Plane 1 says “That is all of Part 1, and what other parts build on it. That is all of Part 2, and what other parts build on it.” Neither builds on the other. delete_plan.rs around 467 checks for any other part among the deletions, not dependency on this root. Keeping rows 1–3 (plain.solid) correctly says “That is all of Part 1.” See twins, plain and plane at both sizes.
3. **Code, D.1. The actual Return path still appends a full count.** In s4-twofail set Linear Pattern 1 Count to 4, Name to Corner holes, Return. Both sizes say “Renamed to Corner holes. 4 of 4 holes cut”. After Circular Pattern of the hub's Hole 1, Y axis, the same rename says “Renamed to Corner holes. 6 of 6 holes cut”. See rename4 and rename. commands.rs:76 still sets own to Some(id). deferred_input.rs:639 and the table's own typed helper use field_own. The new cell bypasses the ordinary input path.
4. **Code and ruling N-256, A. Three lines is not an upper bound.** Reverse Extrude 1 of the by-hand-7 bracket, select Sketch 4. The wide reference reversed-full has 637 characters by measurement. At 1320 it stops after “Mirror 1: The repeated feature leaves pieces that do not touch.” then the closing words. At 900 it ends after “keep it as it is now.” with the closing words, five lines (node 494×97, reversed-900). The ordinary o-bracket does the same (bracket-900). fit_status always falls back to the complete receipt plus the closing words. bar_fit::judge expressly allows it. The three-line promise and keeping an arbitrarily long receipt in this space need reconciling.

## Replays

- Count 6 on s4-twofail starts “Count 6. Linear Pattern 1: 4 of 6 holes cut.” Both copies 5 and 6 end “check the pattern's spacing, count or plane” in both bar and panel. Two lines at 1320, exactly three at 900. Tree ends “(4 of...”. My Count 9 and renamed “West wing. Inner holes beyond mounting slots” cases show the closing words, receipt first (count9 and inner).
- s7-threefail after **Showing Linear Pattern 1** arrives (two-final, not the earlier transient twofail and settledfail) names both “Extrude 1 edge (Line 1 / Line 2)” and “Extrude 2 edge (Line 1 / Line 2)” beside this edge. At 900 the first ends at “Showing Extrude 1.” plus closing words. Selecting Fillet 1 gives “A 20 mm fillet needs 20 mm. Type a smaller radius.”
- s7-fillet at 4 shows 19598.262 mm3 and “1 edge picked: Extrude 1 edge (Line 1 / top)”. At 11 “5 mm wide beside Extrude 1 edge (Line 2 / top), which this fillet runs on to from the edge picked.” Panel adds “Fillet 1 runs on from it round the edges tangent to it: 4 edges in all”. See r4 and r11. The first 5.5 wait expected failure but got approximate, so I advanced the same window to 11. Disregard the misleadingly named r5.5 frames, which show 11. See typed55 and the independent radius series instead.
- In stock.solid select Hole 1 and choose Fillet or Chamfer. “Picked: Part 2” and “Return takes every edge of Part 2”. Linear Pattern “2 copies of Hole 1. Tick Whole body to copy the part. 3 of 3 holes cut”. Circular Pattern on hub “5 copies of Hole 1” and “6 of 6 holes cut” (circ6).
- Typed 100 at origin “Outline added: 1 coincident with the origin, 1 diameter dimension”. On box face “Outline added: 1 diameter dimension”. Slot “2 vertical, 4 tangent, 1 parallel, 1 diameter dimension”. A two-click circle with a snap says “Outline added: 1 coincident”, so the changelog's two-click wording needs the no-relations qualification.
- Line 30 at 0 then 40 at 91 then 30.7 at 180, close, shows “Angle 1 = 89°” as in s3-typed-angle. L typed 60,8,52,32,8 gives “The length of Line 3, 52 mm, follows from the close and was not added” with “Length 3 = 32 mm”. Both listed limits.
- In o-bracket, Sketch 4, Edit Sketch, click the projected line (560,592 at 1320). “Selected Line 4. Press Delete to remove it”. Extrude 2 depth on the pattern document “Depth 19.9996 mm”. Other by-hand 14 #5 cases persist. The fully constrained join at (60,40) says “The angle could not be held with the join and was not added”. From (40,30) after 40 at 180 and 30 at 270 “Joined at (0, 0). Segment 30 mm at -90 degrees” and a move still previews a third segment (originmore). The first small-window retry in the same document joined at (60,36), so it is not evidence for the original coordinates.


## Fixed-position demo readers

I used the twelve matches of `grep -l '11,789' demos/*.sh`. Each has its own invocation of tools/gate/demos.sh with just that path. Per-run commands and date stamps are in times.txt.

- **Code D.10, demo failure.** v0.1.1-checks expects “Radius 12.346 mm” on a cylinder after typing 12.34567. The node at 11,789 says “Radius 12.34567 mm” (first-demo-status.txt and the gate's retained stdout). The new number is right. The demo was missed when expectations changed.
- **Code A, fixed node assumption.** v0.12 after Finish Sketch. “Sketch 1: 3 closed outlines and 2 centrelines. Extrude adds to the support body. Choose Separate body for a new part” starts at 11,771 with 613×39. The script reads only 11,789, so it cannot see “Sketch 1”. See v012-nodes.txt.
- **Code D.3.** v0.3 step 3 and v0.5 step 3 each require “Added closed outline” for a typed circle. Both got “Outline added: 1 diameter dimension”. Correct new receipt, stale demos.
- **Code A, N-241 one-line violation.** v0.9 step 8 reads an empty string. Replayed separately on both builds, s3-rect-return, 1320×820, Measure. “Pick the first point to measure” is at 11,789 187×22 on the tag, 11,790 1304×20 on the head. The canvas grows from 838×658 to 838×660. The hint normally props the row up. With it hidden, the new status is two points shorter. See measureTrue (tag) and measureFalse.

### Gate verdicts and date differences in seconds


- v0.1.1-checks FAIL 902
- v0.1 PASS 4
- v0.10 PASS 17
- v0.11 PASS 44
- v0.12 FAIL 908
- v0.2 PASS 16
- v0.3 FAIL 902
- v0.4 PASS 14
- v0.5 FAIL 902
- v0.7 PASS 30
- v0.8 PASS 11
- v0.9 FAIL 927

7 passed, 5 failed, 4677 seconds total.

### Nodes and pixels

layout.py compares frozen and head opens, selected rows at 1320×900 and 1320×820, plus the short count at 900×700. The .diff files omit only the generated node IDs. pixels.txt compares decoded frame pixels in the order toolbar, tree, canvas, properties, bottom 40. On all nine one-line pairs zero toolbar and canvas pixels differ. Changes in status bounds and traversal order are real even with matching top-left positions. No new overlap seen.

- s3-rect-return selected Sketch 1, 90 nodes both, only status pixels differ.
- s4-twofail selected Linear Pattern 1, 131 to 130 nodes. Horizontal scroll disappears. Count y368 to 351, up 17 even on a one-line notice because the fixed note height became Fit. This movement is avoidable for short notices and contradicts the broad “every other widget” claim. The bottom edge of the scrollable panel shows 8 points of Rotation where it was wholly offscreen.
- s7-fillet selected Fillet 1, 119 to 120 nodes. The new pick label moves volume from y384 to 435, down 51. More fields need scrolling, as expected from B.
- Three lines (s4-twofail, Count 6 at 900×700) take 36 more points. Roll Back y630 to 594, canvas height 538 to 502, no overpaint. Panel notice height 39 to 115, Count y368 to 447. Mass moves offscreen, volume has 16 points showing. Both are in the scrolling panel.


## Cells and rule-outs

All mutations were in the archive under this folder with its own target. See out.py, archive-run.sh and the raw test outputs. No timeout counted as a failure on content.

- app-out (293 s, 17 passed, 19 failed). Turning off the cap returns the whole long status instead of the closed prefix. Restoring height 42 gives “Fixed(42.0) high: 3 lines do not show”. Restoring the old scrolling caption gives “the caption takes 2 lines”. C's old last-row logic fails 4 of 16 cases, “Picked: Hole 1”. D.2 gives “Hole 1 repeated once”, D.3 leaves only “1 coincident with the origin”, D.9 gives “Selected centreline” instead of Line 1, D.10 “Depth 20 mm”. Ten additional edge_edit cells and the tip cell hit the global bar check with fitting off.
- model-out (8 s, one failed). D.4 gives “and what other parts build on it” for the one-part plane. Cargo stopped after that test target, so I ran the fillet target separately.
- edge-out (6 s, one failed). With the engine's BesideEdge absent and the model's run count disabled, the named test reports each loss separately at 5.5 and 11 for both picks. “beside an edge this fillet runs on to” versus the far edge's name, “beside this edge” without its name, “1 edge picked” without “4 edges in all”. The count assertion also fails at 4.
- **Code, uncovered losses.** display-out, both fillet_runs_on tests passed in 10 s with the window's line empty. isolate-out (50 s), with the cap and other logic restored, just blank the text set on edges_said, remove only text_overflow: TextOverflow.Ellipsis (default Clip, keep max_lines: 1) and revert the tip punctuation. 72 passed including the caption test, edge_edit and picking. Only D.5 failed, with “Z The right button offers”. The caption cell only checks is_truncated and the number of rows. The model cell reads stored_words, never the displayed line. No test references edges_said. Neither actual omission is held by its advertised cell.

## Further findings and side probes

- **Code A, a cut inside a sentence.** In s4-twofail set Count to 9, rename the pattern “West wing. Inner holes beyond mounting slots”, select Plane 1. At 640, 665 and 700 wide the text is “Selected Plane 1. West wing. There is more: select a marked row in the tree to read it”. The full name introduces the four-of-nine warning, and “West wing.” is not a sentence. The mark is itself beyond the caption ellipsis. See width640. refresh.rs:31 and the test oracle both treat punctuation followed by a space inside a name as a boundary.
- A, exactly three lines was Count 6 at 900. Renaming Extrude 1 to Mounting repeated 65 times gives the whole receipt (big-1320, big-900, big640), text height 97, 174 and 423. At 640 the canvas is only 137 points tall. At 480 the short selection plus closing words alone takes 154 points, at 320 both canvas and status are offscreen. 1×1 is accepted, status offscreen. A single missing copy's last sentence has no final stop (one-end). I also fed two strings with no sentence end to bar_shows at 228 points in the private copy. Both pass through unchanged in 9 and 10 lines (exact-width.txt). Count 12's long note scrolls (tall, tall-scroll). The r11 fixed readout scrolls separately to 27.8 of 27.8 (scrolled-message).
- A, a private layout probe found “WWWWWWWiiii1111G” exactly 140 points in the tree font. It fits. Add i (143.42667) and it truncates (pixel-fit0/1). CJK and Arabic names show ellipses (wide and arabic). A horizontal scroll over the row did not reveal more (wide-scroll). The name is in the field and status. Replacing a CJK string via the remote range failed, so I did the Arabic rename in a fresh window.
- **Ruling N-256 and B's scope.** The r4 line is literally true about the one pick. It omits that four edges are rounded on success. The brief asked for that information wherever it runs on. The model cell sees a stock mesh even at r4, unlike the successful real window. The changelog admits the limit. No incorrect radius or count seen here.
- B, use the final history after “Showing Mirror 1”, not the first failure before stock is available. far2-final is the far straight itself (curve id 3, Line 2), “beside this edge, Extrude 1 edge (Line 2 / top)”. My initial far fixture used curve 2, an arc, and was discarded. cham-final says “which this chamfer runs on to from the edge picked” with the same Line 2 and four edges. The stale named pick in missing-final says “is gone” with the stored pick and no width or invented failing edge. before-reopen to near-final after Save, quit and reopen gives the same Line 2 and four. The early unnamed messages in again-end and cham-end are transient.
- **Code, changelog qualification.** The window and model differ at 5.5. On the saved link, entering 5.5 from 4 gave an approximate body and no width failure on both binaries (checkTrue5.5 and checkFalse5.5). Entering 6 directly from 4 also gave an approximate body on both (direct6True/False), as listed. Entering 6 after 5.5 gave a 5 mm width failure on both (checkTrue6/False6). The tag says “this edge”, the head names Line 2. The test deletes and recreates the fillet with an exact zero coordinate. Its result should not be generalized to the stored pick in the window.
- C, selecting the last Linear Pattern row also says Part 2. Return at the default size got “The triangle model could not verify the 2 mm fillet.” No claim of a successful finish there. Hole 1 on hub says “Picked: Part 1”. D.2 Count 2 reads “Count 2. 2 of 2 holes cut”. **Code, overlap with N-242, seed1**. Suppress Hole 1 on stock, press Linear Pattern. “2 copies of Hole 1” with 1440 mm3, the entire 18×8×10 block. No holes cut. This shared issue remains at this head.
- D.3 free two-click circle “Added closed outline”, snapped at origin “Outline added: 1 coincident with the origin”. A saved radius-driven circle stays “Radius 1 = 55 mm”, adding a typed 8 in its sketch says one diameter dimension and shows Diameter 1 = 8 mm. The Circle tool creates diameters. D.5 the box first hover also has the stop at 1320. D.6 second side 269 shows 89°. D.7 dropped in brief. D.8 was listed, unchanged.
- **Code D.10.** Cylinder, Radius 12.34567, Return, then -1, Return. “Radius cannot be \"-1\"; it stays 12.346” while the field reads 12.34567 (refused-radius). fields.rs still uses show_number(old) on that refusal. Successful values agree for 20.1234567 → 20.123457, draft 1.23456, revolution 359.9996, Position Z 1.2345, Rotation Z 2.33333, density 2.33333. The size readout still uses three decimals.
- D.11 confirmed on d-plate. Roll Back before Linear Pattern 1, Front, click (770,470), Sketch on Face, typed circle 4, Finish Sketch, Extrude Cut. “Linear Pattern 1 repeats this feature. Insert before its seed or after Linear Pattern 1”. Sketch 2 remains. Tick Separate body and Extrude, “Created Extrude 2”, 125.664 mm3. N-244 was right.

## Parts, bytes and the engine boundary

files.py used fresh copies on each build, selected Part 1 for an exact volume, pressed Save and waited for Saved, then compared files by cmp. See files.txt for both SHA-256 values and each exit code. All six pairs equal on both measures. Elapsed 84 s.

| Document | Both volumes, mm³ | Both sizes, bytes |
|---|---:|---:|
| a-shaft | 28279.78 | 3583 |
| b-flange | 103329.314 | 2665 |
| c-link | 20318.584 | 3730 |
| pad | 7875 | 1509 |
| disk | 114039.813 | 865 |
| round | 19910.692 | 3837 |

The three extra parts were a pad on a reference plane, depth 13.125, the disk before drilling, and the link with a 3 mm fillet. I compared the two saves, not the original serialization of my input fixtures.

The diff v0.34.3..b2dd2bd4 under vendor is empty. The tag is an ancestor. No kernel type crosses into app. The engine computes the nearest member, the width and tangent groups. BuildError.beside carries an optional boxed BesideEdge with a PickName. history.rs gives the stock to FinishEdges::name_beside, which resolves the edge description and calls BuildError::name_beside. The app displays model text. The name is supplied after history builds, which explains the transient generic failure seen before the input mesh arrives. Mesh::tangent_run reports the display edge set. One limitation by inspection is that the engine treats another trim of the same curve as picked and also treats every-edge mode as picked. I did not independently establish a wrong width from either case.

At 52fa1ce6 the test called strips with five arguments after the function acquired a sixth. The old three-pass claim cannot stand there. 4dfd0f04 supplies None at the test call. The run below is at the reviewed head only. The intermediate claims about unchanged one-line positions and universal three-line fitting do not survive the window checks. The v0.34.3 historical entry is retained. No new test was run at an intermediate branch commit.

## Closing checks and verdict

**Not clean.** I found no lost work and no difference in the six saved pairs. The same part can display differently across a save at 5.5 on both versions, so the comparison on that failure needs particular care.

1. **Code and record, inherited behavior.** Open the r4 link, edit Fillet 1 to 5.5, Save. The displayed approximate volume is about 19000 mm3 with no failure even at Save. The file stores 5.5 at the same pick. Quit, reopen that same saved file and wait for “Showing Mirror 1”. Both builds omit the failed fillet and show the stock at 20318.584 mm3. The head gives the right name and four-edge run once history settles (half-real, half-save, reopened55False-1320, reopened55True-1320). No evidence that this branch introduced the discrepancy. Saying that 5.5 fails on the window without naming the path is unsafe.
2. **Code, wrong number and false relationships.** The precise radius refusal, suppressed seed, and siblings in a plane deletion above all reproduce. The seed issue belongs with N-242. The plane ruling itself was clear. The code uses membership of the deletion set as a proxy for a dependency.
3. **Code and ruling, cuts and silence.** The bare-name fragment, unmarked hover direction and five-line status are real window results. A short or empty row must not be assumed to contain a hidden instruction. N-256's three-line claim is contradicted by the implementation and its oracle. A successful fillet's single-pick wording is true but does not disclose propagation.
4. **Code, D.1 confirmed for the exact feature.** On a clean copy of by-hand-7/bracket.solid, Hole 1, Name = Corner holes, Return gives “Renamed to Corner holes. 4 of 4 holes cut” at both sizes (rename-actual). This is the full-count Hole itself, independent of the pattern reproductions.
5. **Code, five red demos, including two location regressions, and two missing test assertions.** Details and probes above.

The smaller join replay succeeded at 1320×820, “Joined at (60, 40) ... The angle could not be held with the join and was not added”, fully constrained, 2100 mm² (joint820). The origin join also continues at 1100×800 (origin1100more). On the hub with Hole 1 selected, Chamfer's panel says “Picked: Part 1”. Return made Chamfer 1 at 111927.825 mm3. The typed join at 900×700 itself did not reproduce the same coordinates. Use joint820 for the smaller case. Use bracket-1320 rather than long-1320, which was actually a wide capture. The two filenames beginning r5.5 refer to 11 as explained above.

### Clean-head runs

- Engine whole release crate 459 passed, 0 failed, 0 ignored, including 144 library tests, 521 s.
- Model delete_with_dependents 11 and fillet_runs_on 2 passed, 17 s.
- App 140 passed, 0 failed, 1021 filtered, 1279 s. Includes bar_fit, edge_edit::, picking, fields, tests::seam, tests::sources, refresh::tests::health_table::notices, the full-count rename notice cell and the four individual word probes. Exact command in times.txt.
- volumes.sh 39 bodies compared, 0 not compared, all as recorded, 131 s.
- Demos above. Times are differences of date +%s around commands, not CPU measurements. All Cargo, demo and volume runs had both four-thread limits set. The gate's retained stdout and stderr are under gate/. Run output and frame filenames are relative to this report's folder.

### Limits and omissions

No requested test group or demo was skipped. By request I did not run the complete app or model suite, other status tables or other demos. No intermediate build or tag rebuild. No independent rule-out for the rename (direct Return is already wrong), or for items explicitly left out of scope. The app has no circle drawing mode that creates a radius dimension, so I used a radius-constrained saved circle beside a newly drawn diameter. No new hand computation of split-curve widths or full sweep of all possible failures, fonts, display scales or arbitrary window sizes. No separate live re-creation of the historical joined 33.69 and negative 60 examples or every unrelated three-decimal receipt family. The actual caption overflow, no-stop strings and width boundary have distinct probes as recorded above. The successful fillet run count is absent in the app, so I could not validate a displayed count there. The scripts retained the standard gate's own waits. My remote checks used observable conditions, closed via remote quit and checked process exit. Repository unchanged, no commits.
