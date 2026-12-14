# Review AQ of the port, fifth read (Codex, gpt-6.3-astra, session 01a26b9c), 2026-12-14 03:43 to 04:03, on `940aff92`

Saved by the architect from the reviewer's last message and its report file, unchanged.

## Last message

**Not clean — wrong parts and wrong volume.** Two files made entirely on v0.34.3 lose their bosses on `940aff92`. Release Reference then saves incorrect geometry. No additional red shipped test or destroyed file found.

[Full report](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-port1/report-5.md>) · [Reproduction files](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-port1/fifth/reproduce>)

### Blocking findings

1. **Against N-317.** Open `box-before.solid` on the tag, change Width from 40 to 30.000000001 and save. The tag builds approximately 18,500 mm³. Head shows only the 18,000 mm³ Box. Release the right projected line and Finish. Tag retains 18,500, head saves **18,750 mm³**. Disabling the at-rest endpoint zero restores the tag's answer.
2. **Against the code.** In `arc-before.solid`, change the slot diameter from 20 to 24 on the tag. Head rejects the saved tangent follow because a 5e−10 mm vertical misses by 0.000102°. Release Arc 1. The boss top spans x=7…22 on tag and **5…20 on head**, despite identical displayed volumes. Both readers preserve both wrong saves.

### Other results

- Original blocker repaired. Point 3 at (−25,−10), boss top −25…−10, identical releases. Earlier 500, 15,000 and 6,000 bodies restored.
- B1 out fails four rows and the app cell. Plane-only reversal escapes the table. B5 summary/state/fill fail 25/30/29 rows. I made a zero-area readout witness. B6 fails in both reversal directions.
- Independently confirmed ref/ref2/tied and all 62 frozen word rows. Audited six AtRest, two Promise and ten Inner calls.
- Corner and point-on-edge releases matched. Converted edge and distance releases differed by rounding. Tangent failed as above. Replace Reference has additional refusals.
- Opposite-edge failure is inherited, with Vertical missing by 24.14°. Listed B2 confirmed. Last-bit release changes three coordinates.
- Record counts correct. Contradictory short-side limits, used-sketch promise and sixth Finish difference remain.
- Both `refgone` discrepancies are ties within 1e−9.

**Runs:** model 10/8s, tracked 1/6s, app 99/132s, engine 13/6s. All passed. 381 hidden launches, 447 summed seconds.

No requested probe omitted. Excluded whole suites, gates, demos and historical reruns as directed.

Detached `940aff92`, clean. Nothing of mine running.

## Report

Not clean — wrong parts and wrong volume on 940aff92. No destroyed file found. No additional red shipped test in scope.

## Open these two frozen saves first

Private copies under [fifth/reproduce](fifth/reproduce/). Both cases were made on v0.34.3 through the editor. The tag builds both inputs. The head loses both bosses on open. Releasing the projected curve clears the failure and saves different geometry. Both readers keep the difference.

| File | To create it on the tag from the matching before file | Release on the tag | Release on the head |
| --- | --- | --- | --- |
| [box-from-tag.solid](fifth/reproduce/box-from-tag.solid) | Box width 40 → 30.000000001 | about 18500 mm³ | 18750 mm³ |
| [arc-from-tag.solid](fifth/reproduce/arc-from-tag.solid) | Sketch 1 diameter 20 → 24 | boss top x=7…22 | boss top x=5…20 |

The first is against the rule for a solve during a build. The second is an absolute angle failure with an existing short side. Turning off the endpoint zero at rest restores only the first. Both are outside the listed B2, where the tag also failed. The refgone exception is a measured tie.

## Missing boss on reopen

**Against N-317 rule 3 as applied to a build, in tension with N-304.** Open `fifth/windows/old-follow-directed-30.000000001/follow-directed-30.000000001.solid` on the two builds, with no edit. The tag has a Union of about 18500 mm³, height 40. The head shows just Box 1 (18000 displayed, height 30), Sketch 1 failed, two features waiting. “The part references conflict with Length 1 = 10 mm.” Both save unchanged. The effect is loss of a built body, not destruction of file bytes.

The entire file came from the frozen window (real.py, real.log). Box, Front, Fit, Sketch on Face on front. Line from origin, type 10 0, 5 0, 5 90, 15 180, 5 270. Select Length 2 = 5 mm, Delete. Pick Point 4 at (15,5), Shift-pick right edge, Dimension (distance 5). Finish, Extrude 10. Width 40 → 30.000000001, Save. Same difference at the change. Repeat with Point 3 instead and the result repeats. At exactly 30 both fail. At 30.00000001 both build. This is not an existing sub-zero line in the stored points. The stored line is 5 mm, and follow must resolve it afresh on each open. The hand-made fixed alternative collapse also loses 500 mm³ out of about 6500.

Engine trace in tracing.log, directed case. Carry seeds x₂=5.0000000005, x₃=10.0000000005. Follow yields 10 and 10.0000000005. Gap 5.000000413701855e−10, motion 4.9999999995, threshold 2e−9. solver.rs check_endpoints returns “Line 2 needs two different endpoints.” No failing relation. part_reference/solve.rs:304 tries releasing dimensions one at a time, the first success is Length 1, hence that message. A true collapse test is necessary, but it does not prove that the tag fails on a short nonzero edge.

**The refusal also depends on seeding.** See parts/collapse{,2,3}.solid. Change Box 40 to 10.000000001 with Points 3,4,7 fixed and right ends 5,6 on a vertical 5 from the right side. With the offset driving Point 6 and Vertical driving Point 5, head refuses. With two distance drives instead of Vertical both points arrive already carried and head builds. Same gap and threshold, moved=0 in the second case. The tag builds both. solver.rs:614,1241 measures motion since carry but tests the old separation before carry. The two tests use different starting poses.

## Two different saved wrong parts

**1. The failed narrowing persists as +250 mm³ after Release Reference.** On the directed file above, Front, Fit, edit Sketch 1, Pick the vertical projected line on the right (tag x969, head x1044 at y480), Release Reference, Finish, Save. Same success receipt, no remaining failed rows. Tag Points 3 and 4 x=10.0000000005, projected edge 15.0000000005. Head Points 3 and 4 x=15 and edge 20. Both readers reproduce the tag save at about 18500 and the head save at 18750 mm³, unchanged on resave. See boss.log, cross.log and windows/{old,new}-boss-direct/boss-direct.solid. This goes beyond B2. The tag **can** follow it. With just the endpoint zero disabled at rest in a private copy, the tag's follow comes back, and 30 exactly still fails (asread.log).

**2. Against the code, independent of that rule. A saved boss 2 mm away from the tag's after a tangent follow.** Open windows/old-base-tie/base-tie.solid, entirely window-made, on the tag and the head. Tag builds Union 1, window about 9824 mm³. On head Sketch 2 fails, Extrude 2 and Union 1 wait, only Extrude 1 visible. The same Length 1 complaint. Release Arc 1 in Sketch 2 at (1030,474) after Front, Fit, then Finish and Save. Both report the curve released, both now show about 9824. Point 1 x=22 on tag and 20 on head, Point 2 x=12.000000000000002 and 10. Both saves persist on both readers. The files at windows/{old,new}-arcrel/arcrel.solid and the two edit.png files in windows/{old,new}-source-old show the difference. The volume alone misses this. Logs tiecheck, arcrel and bounds-{tag,private}. Display worker's final approximate volume 9818.153704098915 where the window's rounded estimate is about 9824.

To make it again use windows/old-make-tie/make-tie.solid on v0.34.3. Edit Sketch 1, Diameter 1 from 20 to 24, Finish and Save. Earlier steps from blank (gui.py slotbase, tang.py tng, tie.py tie) are a Front Slot between (−10,0) and (10,0), diameter 20, Extrude 10. Sketch on its end. Draw a tab starting near (17,−2), type 10 180, 2 90, 5 180, 0.0000000005 90, 5 0, 2.9999999995 90, 10 0, 5 270. Extrude 10. Edit Sketch 2, snap a Centreline from the upper right arc inward, then select Line 8 and Shift-select the projected arc, Tangent. Finish. Saved file contains both PointOn and Tangent.

A control matters. If the **head** changes that diameter, both can open the new file and follow it, and the normal release has the right location. Sketch 2 is identical, only eight coordinates of Sketch 1 differ, by at most 1.7763568394002505e−15. On tag input the new solver moves Line 4 two mm and returns x=7.000000000000001 and 7.000000000000002. That gives 0.00010177774971290684° off vertical on a 5e−10 mm step, beyond 0.000001° (accuracy.rs:82). The tag has identical x at both ends. Failure is relation 4, Vertical. B6 correctly uses zero 0 here, disabling the at-rest endpoint zero does **not** fix this. Dropping Length 1 lets a different pose pass, hence the misleading blame. See tngtrace.log and asread.log.

The four final top faces (tops-private.log and tops-tag.log, each on both platforms) make these discrepancies measurable. The arc release yields x=7…22 and x=5…20 respectively, final approximate volumes 9818.153704098915 and 9818.153704099035. The Box case yields x≈0…10 and 0…15, volumes 18500.0000006125 approximate and 18750.000000556247 exact. The original ref replay is x=−25…−10 before and after on both, at z=25 (bounds logs, inputs 0–3). Thus the old blocker is fixed for ref.

Changing **just one coordinate** of the tag input, x of Point 2 or Point 3 of the supporting slot from 10.000000000000002 to 10, makes the head follow again. Making that change alone to one of the four other x coordinates does not. Tag solves all six. These hand perturbations are private controls only (shifts.py, change2 logs). The two blocking files need no hand edit. Both failures are deterministic here, including on the real windows.

## Fifth read of port1 940aff92 against v0.34.3, started Mon Dec 14 03:43:30 PST 2026

## Replay on 940aff92

All logs, scripts and parts are in fifth/ beside this report. Four build jobs, four test threads, release offline. Frozen v0.34.3, hidden throughout. No edit to reviewP. The merge adds unheld-end reporting to bindings/sketch.rs and nearest-split tracking to part_reference/solve.rs. Both new draw checks and both inspect_at_rest calls are present.

From blank on the tag I drew ref, ref2 and tied again (replay.py, inputs from my fourth review). All three files are identical to the originals. Front of Box, start at lower-left corner for ref, use the same typed tab 10 0, 2 90, 5 0, 0.0000000005 90, 5 180, 2.9999999995 90, 10 180, 5 270. Extrude 10. Widen Box to 50, Front, Fit, Edit Sketch. Point 3 is (−25,−10) on both builds. Neither marks a failed sketch. Pick the projected vertical line at (446,504), Release Reference, Finish, Union 1, Save. Both display about 30500 and both files match the frozen save exactly. Same for ref2 (start on edge, Point 3 at −25,1 displayed, release at y545) and tied (first line 5e−10 long, start on corner). cmp by compare.py against the branch's three released fixtures succeeds. The three earlier saved parts reopen on both with about 500, 15000 and 6000, same approximation reason, six unchanged saves (direct.log).

## Files and words

* The distance file narrowed from 40 to 10 fails to follow on both. Pick the right edge at (1055,480) in the failed sketch, Release Reference and save. Both store (20,10) and (20,−10) instead of x = 5, same 3484 bytes. This is the listed B2, older than the port.
* Against the hand-back and incomplete record. Widen it to 50 instead, select (1033,470) and release. With or without an intervening save, the tag's file is the fixture. The head differs by one float step in **three** coordinates. Point 8 x and Point 9 x are 5 instead of 4.999999999999999, Point 8 y is −7.999999999500001 instead of −7.9999999995. Harmless in these examples. The exception in follows_as_tag::to_the_last_bit accepts one step on any number. The two projected-side rows only check serialization and history at open, with no width or release step.
* The four new window source files in follows-as-tag are actually two tag releases, the hand-built input and its release. The input was hand-authored as described in the changelog. 48/48 shown-as-tag inputs matched my own originals. For the 56-part repetition I used those originals including the three freshly drawn files plus the eight builds-as-tag inputs. The 112 launches took 88 s. 62/62 frozen state, readout, Finish and note rows matched words.tsv, including ref, ref2, tied, arc8 and loft Sketch 2. No file changed on disk. On head, zero differences at open, root selection, sketch selection or editor entry. Five promised Extrudes actually refused overlap with rows unchanged on holepts, rib, rib2, ribpts and turn.
* **One further Finish difference on the merge.** In gap, select Sketch 1 under failed Extrude 1, Edit, Finish. At 1500 × 980 head shortens the failure at “There is more: select a…” and adds the full constraint note. Tag's bar contains the rest of the failure and its note is absent. This is the sixth different part (barfit1, after the engineer's comparison). The in-process test accepts a prefix and skips checks where the tag's note was empty. See windowcompare and windows/{old,new}-table-gap/Sketch 1fin.txt.

## Initial runs

Head release build 9 s, 10 tests in five model crates 8 s, tracked 1 in 6 s, app 99 in 132 s, engine library follow and measurements 5 in 2 s. All passed. 1335 tracked, 889 older, 439/446 product files identical on first save and 446 stable on resave. The first two replay attempts used obsolete bar coordinates and were ended by remote quit after a successful save. The third looked up an incorrect path after tab500. Corrected and reran the affected cases. These were driver errors.

## Controls in fifth/private

B1 out at both sites, follows_as_tag fails ref, refmove, ref2, distance (4 of 7) at open and also the separate size-limit test, all on overlap. App part_sketch::follows_tests::the_editor_shows_and_releases_the_pose_the_tag_resolves_once_the_box_is_widened fails. B6 out, a_short_side_the_document_holds_follows_its_part_when_the_follow_moves_it fails. Zero completely disabled at rest, a_line_the_solve_at_rest_collapses_is_still_refused fails. 4 other measurements pass in each mutation.

B5 readout put back at zero alone passes the existing behavioral table. The source guard does catch that change. I made a five-point closed path (0,0), (100,0), (99.999999999,0), (100,4e−9), (0,4e−9), saved on tag and selected on both (windows/old-zero-retrace/zero-retrace.solid). Area exactly 0. Both show “Two sides of the outline overlap: Extrude will refuse this sketch”. Private cell hold.sh passes on head, fails on “A path needs at least three different corners” with only that substitution. The separate two-outline example both has the same competing words. See zeros.log and read{green,red}.log. This is a behavioral coverage gap with a reproducible cell.

summary 25 of 62 rows, Sketch 1 in each
flat-200-by-1.5e-8-extruded,flat-2500-by-2e-7-extruded,lobes-with-a-spike-5e-10-extruded,notch-6000,tab-15000,tab-500,cut,face,holes,loft,mcut,mirror,mirror2,pattern,pcut,projection,ref,ref2,rside,sweep,turn2,type1,type2,refmove,rel-edge

state 30 of 62 rows, Sketch 1 in each
flat-200-by-1.5e-8-extruded,flat-2500-by-2e-7-extruded,lobes-with-a-spike-5e-10-extruded,notch-6000,tab-15000,tab-500,cut,face,holepts,holes,loft,mcut,mirror,mirror2,pattern,pcut,projection,ref,ref2,rib,rib2,ribpts,rside,sweep,turn,turn2,type1,type2,refmove,rel-edge

fill 29 of 62 rows, Sketch 1 in each
flat-2500-by-2e-7-extruded,lobes-with-a-spike-5e-10-extruded,notch-6000,tab-15000,tab-500,cut,face,holepts,holes,loft,mcut,mirror,mirror2,pattern,pcut,projection,ref,ref2,rib,rib2,ribpts,rside,sweep,turn,turn2,type1,type2,refmove,rel-edge

## Scope of the tables and the source guard

The five independent frozen rows in shown.jsonl have one closed outline each. ref and tied fully constrained, area 50 mm². ref2 one freedom, 50, Point 3 can move. arc8 two freedoms, 314.159, Arc 1 radius can change. loft Sketch 2 fully constrained, 12.566. All five say “Its feature uses this sketch”. The independent frozen releases ref/ref2/tied are 3117/3216/2500 bytes, respectively, identical to their records and the head.

**Test gap, free-plane use_projected_edges.** With only bindings/sketch.rs:78 back to profile, both follows_as_tag tests pass (plane.log), including pr615. I took ref, dropped Extrude and Union, replaced face support by projection of the same Box edge onto XY, and translated the points up 10 (parts/free.solid, schema 41). Tag and unmodified head return Point 3 = (−20,0), pose present. Reverting only this site reports overlap and no pose (planecase2.log). The ordinary guard covers the literal spelling. **A separate source guard limitation** is that adding a compiled call written solid_engine::Outline::validate(o) to combine.rs passes both guard tests (guardextra.log). It matches ".validate()" as a string, not all Rust calls.

My count is 83 entries, 24 Gesture, 6 Door, 2 Promise, 6 AtRest, 12 AsRead, 30 Inner, 3 NotAtZero, 0 Shown. The classes describe call sites. They do not establish that no refusal can affect a later save.

| No-gesture site | What its result reaches |
| --- | --- |
| engine part_reference/solve.rs:288 inspect_at_rest | Direct counterexamples above. A missing pose changes history, drawing, body and what Release writes. |
| Same file:304 trial.inspect_at_rest | Only assigns blame after failure. Changes words, never brings back the lost pose. Both blockers say Length 1. |
| model document/sketch.rs sketch_state | Consumes cached Sketch::inspect for panel and editing. A failed inspection can hide the state, no point write. |
| model sketch/inspection.rs geometry.inspect(None) | Holds external geometry before solving, caches success or None. For a held pair uses the tag endpoint test. Absolute relation verification still applies. |
| Same file sketch_free_motion | Reads the above report for the motion sentence. None suppresses the sentence. |
| app refresh.rs sketch_presentation.inspect | The large-sketch path to that same state via worker. No pose write. |
| app features.rs finished_sketch | read_warning first. Then only for unused sketches applies extrude_warning. Five unused promises matched the command. |
| app sketch_ui.rs finish_note | Used sketch bypasses the door and can still get the promise. See below. |

**An older false sentence.** On cut and arc8 on both windows, select Sketch 1, Edit, Finish without changes. Note says “An under-constrained sketch can still be extruded.” Extrude immediately says “Select an unused sketch with a closed outline”. No row made (extra.log). root_sketch excludes used sketches. The blanket promise in the record is too wide.

Ten Inner checks traced separately, in call order below.

1. Outline::validate → validate_contours(false, AtZero), reaches drawing, repick and command checks. The parallel build path calls validate_built.
2. Profile::overlap_reason defines the command warning.
3. Its self.refusal(AtZero).map supplies those words only. Readouts now use overlap_reason_as_read.
4. Profile::refused_at_zero_alone is reached by sketch_door and buildability for commands.
5. Its self.refusal(AtZero)? compares with AsRead. A shared failure is left to normal command handling.
6. geometry.rs check_buildable_outlines → refused_at_zero_alone, from sketch_buildable. State note has the AsRead counterpart.
7. sections.rs check_sections(AtZero) in validate_loft_sections, from the Loft command. Built Loft uses validate_built_loft_sections.
8. Same function's section.profile.outlines[0].validate() has the same boundary.
9. ReferenceSketch::profile o.validate() through model sketch/references.rs:565 on a repick. The two draw sites now use built_profile.
10. solver.rs check_endpoints with pair_zero, reached on inspection too. Reads use zero 0. At rest it can still refuse on reopen, as demonstrated. No other pose writer found in this sample.

## Five ties made on the frozen window, plus a held-step control

Each original was saved on the frozen window. Changed Box 40→50, or slot diameter 20→24, independently in each program. Rows healthy in all six local runs per program. Then on separate copies of that result I released the projected curve, replaced its support, or typed 11 for Length 1, saved each, undid each accepted change and saved again. I left refused commands alone so Undo could not undo earlier work. Each cell reopened on its writer (48/48 unchanged) and each of the five primary parts' three command results also on the other reader (30/30 unchanged). **Crossing the support change itself is essential**, as the arc case above shows. All logs in bases, roads, reopen, cross, back. Files for each operation are windows/{old,new}-{release,replace,type}-NAME/changed-saved.solid. Point-by-point comparisons in bytecounts. Fresh reselection or a named corner where the first replacement click was insufficient.

| Tie and source | Tag and head after changing stock, before releasing | Release bytes | Replace on tag / head | 11 mm on tag / head |
| --- | --- | --- | --- | --- |
| ref, projected corner | P3 −25,−10, about 30500 | equal | opposite bottom corner accepted / overlap | 30550 / Line 5 |
| ref2, point on projected edge | P3 −25,0.9999999998749995, about 30500 | equal | opposite edge accepted / overlap | 30525 / Line 5 |
| convert, converted left edge forms one side | points 1,2 x=−25, about 32000 | one coordinate Δ1.78e−15 | opposite edge refused, names Length 1 / Length 3 | 32200 / Line 5 |
| dist2, Point 4 to right edge | x=20, about 30650 | two coordinates Δ≤1.25e−16 | opposite edge, crossing / crossing | 30670 / overlap |
| tie, Line 8 tangent to projected Arc 1 | P1 x≈22, about 9824 on each local change. Tag save fails on head | local changes 27 coordinates Δ≤3.56e−15. Same tag input differs by 2 mm | arc 2 accepted / Length 1 conflict | 9874 / Line 4 |
| ownstep, altered distance file | Width 53, Point 6 x=19.5, P8 x≈6.5, about 32495 | three coordinates Δ≤1.78e−15 | top-right corner accepted / Distance Point 6 to Line 10 conflict | 32515 / overlap |

The tab sequence is in the replay, the converted edge is Pick left, Convert and draw from its foot with the return vertical 17.9999999995. For dist2 draw from origin, delete Length 3 and 5, shift-pick the right edge with Point 4 and dimension the 5 mm gap. The slot sequence is above. For ownstep I made the step 8e−10, right offset 7 and return 13 with the first corner fixed, then moved the right edge 6.5 mm. Both follow. The two independent runs' release differences away from the two blockers are harmless in these examples. Refusals leave bytes unchanged. Replace Reference is a further limit to list. Arc and corner replacements accepted on the tag are refused on head. In contrast a selection with no edit now calls the picked centreline “Line 1” or “Line 9” and the construction curve “Arc 1” (refsay1). These names are clearer.

## B6, the opposite-edge puzzle and refgone

Same file, two privately instrumented releases, v0.34.3 archive on the old platform and head archive on the updated one. two-edges.solid, Box 40→50. With the right bottom already seeded x=25, the next point still at 20, both solvers bring the tiny vertical's ends near x=15 but leave different x on its ends. Relation 6, Vertical on Line 5, misses by 24.143641° on the tag and 24.143580° on the head. The absolute-angle check fails on both. The first removal that lets it solve is relation 9, Length 1 = 2, so both blame that size. This is a solve failure, not inconsistent dimensions. The same constraints seeded at their solution build. Replacing Vertical by PointOn the same right side for the second endpoint also builds. A 1 mm step builds. See oldtrace.log, tracing.log, custom.log and checkcases.py. Unlike the new arc finding, this is inherited.

**link.solid, tie confirmed**, both edges picked, wall=false, height=false, both=false in every case. Edge 18 bottom opposite 3 face 3. Edge 19 top opposite 5 face 4. Need respectively 2.99999999999999911 and 3.00000000000000089 in both. See strip.log for complete faces, endpoints and records.

| Edit | Width 18 | Width 19 | Winner by width / need | Record | Volume |
| --- | --- | --- | --- | --- | --- |
| Sketch 1 dimension 4→26 | 0.99999999999996103 | 0.99999999999996370 | 18 bottom | top | 58836.8083 |
| Sketch 3 dimension 2→22 | 0.99999999999994316 | 0.99999999999994316 | 19 top | bottom | 57199.8961 |

Both widths agree well within 1e−9. In the second cell only the need breaks the tie. Excluded from the verdict as instructed. A diagnostic test printed the two results and their records, without changing the selector or running the full table.

## Changelog check, in printed order

I checked the port piece at CHANGELOG.md:336–525. This head labels the release in work v0.34.5. For historical measurements I used my earlier reports and their logs. I did not remeasure old costs or repeat earlier broad gates.

* Platform hashes match the read-only checkouts. The 34 demos and 39 volumes describe earlier runs. The new B4 count is correct on this head (git ls-files, tracked.log). 1335 = 889 + 446. Seven product files change on first save, none on second. The 1283 and 387/394 are correctly scoped to round 4.
* Opening, following and showing. The five reader rows, eight builds and recorded follow cases passed. The general promise fails on both saved files above. Of seven follow rows, five exercise a change and release. The 62 rows reproduce the tag selection results. The Finish qualification needs the extra gap difference and the used-sketch exception. The five changed unused promises led to the stated refusal.
* The sketch's zero also judges a follow with no gesture as shown above. The command tests for Extrude, Cut, Revolve, Sweep and Loft pass (including the sliver and f1c checks as covered by the two tests). The older figure 0.005 for the sliver and creation then failure for f1c were checked on frozen v0.34.4 in fourth/check44.log. The current existing sliver, lobes 500 with crossing approximation, and failed f1c pass builds_as_tag.
* First save. Third read, populations.log and exchange, as checked again against report 4 §7. Of 537 originals, 83 byte changes, 72 moved points with maximum 1.0578224193206893e−7 mm. Independent saves differ in 49 up to 2.1706508728495454e−10. No movement reopening those 537 tag saves. Of 973 tag files, 965 equal and eight coordinate changes up to 7.752863595555937e−8. Second saves and reverse reads supported for those populations only. Stable bytes are insufficient evidence of a correct follow.
* Trim through records. Prior runs support the channel coordinates, redundant Parallel, Trim 98→97 curves, 291→287 relations, three freedoms, no kept point moved and Undo. The 37° example was exercised with R2005 and both constructions, both new lengths, and old refusal. No proof for every larger radius. The four ZeroLine answers, two fixes refused as redundant, old baseline omission, two cone assertions, CHANNELS loop and 3 calls / 919 rows agree with the first review ledger and third review.
* First short-side limit. The example is 500 **mm³**. The text has 500 mm. A side already under zero does not guarantee a follow (arc above). A short side alone need not block a feature. All five requested length edits leaving the step tiny were refused. Length 4→1 on the 500 tab succeeds here and on tag. Releasing ref2 by the picked **point** at (446,518) after widening succeeds on tag and gives the listed overlap on head. Releasing the construction curve at (446,545) succeeds on both. The extra Replace differences above are absent. B2 holds in its stated case. The last-bit example gives just one of three changed coordinates. Other independent cases are in bytecounts.
* Naming and equalities. Earlier 1899 misses support the knob and clevis margins (4.56415934e−9 and 2.27267275e−7), knob 13+ closer, both clevis counterexamples and the separate Fix rule. The eight equality rows match the historical 957-file, 1991-sketch population including the four coincident pairs. No claim that the current population is the same.
* Shells, settles, speed. Both coarse labels, exact labels, bounds, mesh volumes and export refusals agree with reviews 1 and 2. Prior measurements support 2→4 settles and the earlier 6 and the direction of the speedup. The CPU times are the author's sample. The altered f1c damage message, loose-line examples, legacy comparison exception, saved radii and comparison rules agree with reviews 1–3 for those cases. The broad file claim needs a distinction between opening the file and obtaining the part.
* The **second** “Still open” paragraph at lines 517–522 contradicts the new one. It still says every such new feature is refused, sizes cannot change until removal, and the hint warns even for used sketches. The door, Length 4→1 and ref Finish disprove those generalizations. The 8000 neck on v0.34.4 remains an inherited issue (report 4 §7).

## Accounting and limits

No shipped failure in the requested selection. Head 940aff92 release build 9 s. Model 10/10 (builds 1, fallback 2, follows 2, opens 4, read 1) in 8 s. Tracked 1/1 in 6 s. App 99/99 (2 door, 1 shown, 79 close, 15 part_sketch, 2 guard) in 132 s. Engine 5/5 in 2 s and 8/8 filtered integration follows in 4 s. The known refgone pair was measured separately in 12 s. 381 hidden launches, 447 summed script seconds including early driver attempts. Every PID exited zero after remote quit and every per-file pgrep was clear. The 56-part repeat accounted for 112 launches and 88 s.

Date stamps, commands and results are in fifth/times, runs.tsv and windows.tsv. Rule-outs in seconds, including compilation where needed, were B1 144 model and 78 app, plane only 10, B5 readout/summary/state/fill 7 each, new zero-area cell 10 and 4, B6 18 and 6. Intentional negative tests are recorded as failures. My first hand-made free-plane file incorrectly retained version 23 and failed the private reader probe on both builds and the mutation. Corrected to 41 and reran all three. Some exploratory picks did not make the desired reference, notably direct Tangent on a raw rim and a nonexistent Construction button. The Centreline snap succeeded. Reselected the named corner for replacements. See the saved drivers, not intermediate exploratory files, to reproduce the findings.

No requested probe left out. Deliberately omitted full model, engine and app suites, full refgone table, demo and volume gates, kernel or facade suites and whole comparison. No fresh port-wide 973-file exchange, refusal distribution, shell, export, old speed or old-platform demo runs. I checked ten Inner sites, not the other twenty individually, and inspected the large-sketch worker route in code without a separate large-sketch stress run. No exhaustive sweep of all sizes, every reference target or every solver seed. No repairs, no commits. reviewP clean, detached at 940aff92. No other worktree edited. No review jobs remain.
