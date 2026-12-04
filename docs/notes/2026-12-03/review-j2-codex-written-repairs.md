VERDICT: the three repairs stand. All six of my findings in this pass are repaired, and so are the other three, as far as my old probes reach. Nothing found here loses work or writes a wrong number. Two small things remain, and neither holds the tag:
- a tolerance refusal of an ordinary typed value that the repair fixed only for a value typed back;
- a radial Hole that goes "about" on a very large cylinder where the same Cut is exact.

# Review J, second pass: the Codex-written repairs (v0.33.13, v0.33.14, v0.33.15), at v0.34 (ae3904c6)

Reviewer: Claude subagent (Opus 5.5), read-only, worktree .worktrees/reviewA detached at v0.34.
Clock (`date`): started Thu Dec 3 17:54:38 PST 2026; the end time is on the last line.

How it was run:
- Throw-away tests in `crates/model/tests/zz_review_j2_*.rs` and the first pass's probes, all copied to `probes2/`. They are removed from the worktree, which ends clean.
- The v0.33.5 build in `old/`, for the baseline and the facade comparison.
- The release app on the hidden window, with private SOLID_DATA_DIR and SOLID_LOCK_DIR (`data2/`, `locks2/`), a file path on the command line, and `--remote`. Every window was stopped with `quit` and checked gone with pgrep.
- Saved only to a copy in `win2/` that has a path. No Open, Import, Save As or Export button was pressed.
- Volumes are checked against closed forms computed two ways: hs(R, r) by the elliptic form and by Simpson's rule, asserted to agree to 1e-6. For R = r the form is 8 r^3 / 3, checked against Simpson.

## My nine, again

| # | Finding (first pass) | Now |
| --- | --- | --- |
| 1 | Centreline moves for a band of typed diameters | **Repaired, the class.** The first pass's scans give 0 of 401 and 0 of 261. The wider scan below finds no silent move in 31,138 edits. Ø23 on the shaft gives 16,619.025 (solid). |
| 2 | Opposite radial Up to Next refused "finds no void" | **Repaired.** 0/180, 0/175, 0/170, 0/160, 0/150 and 0/135 all build (50,703.66398 for 50,703.66365; inside the new bound of 2.5e-3). |
| 3 | Replace Reference onto another part leaves the boss behind | Repaired (other reviewer's): refused in words, "Extrude 2 is a boss of Extrude 1, in Part 1. Pick a flat face of Extrude 1." |
| 4 | Stored-sketch digits | My old probe reads only `volume_error`, which is unchanged. The repair is in `shown_volume(sketch_miss)`, which my probe does not call (other reviewer's). |
| 4b | From end measured from a facet vertex | **Repaired.** R100 reads 247.409957 for 247.409957. [11,0,23] and [3,41,13] are exact to 1e-14. The datum is named "the negative axial extreme of the round face's rim". A v38 file keeps its old seat (drill at y = -2e-7) and saves to the same bytes. |
| 5 | Obround round end "about" past the near half | **Repaired** for the case: Blind 20 is 62.69906838 and Through All is 81.415840, both exact. A Hole by a flat-face pick at the same spot is still "about" (62.972), as it was before v0.34: that path wants a flat entry. |
| 6 | Bound exceeded by several radial holes | Bound widened (other reviewer's): 3 and 6 holes are now within 3.7e-3 and 7.5e-3, and the turned cylinder within 7.3e-4. |
| 7 | "has split" for a piece removed whole | Repaired (other reviewer's): "is gone: a cut or a change of size removed all of it". |
| 7b | Moving a mirrored point tilts its free mirror line | **Repaired.** The copy goes to (-15, 4) and the line stays at x = 0. |
| 8 | Other end with a stale span (suspected) | **Repaired by design.** A press while the input rebuilds is queued until the build lands (`app/src/finish/radial_hole.rs:114-138`). The engineer's held-reply test covers one and two presses. I did not repeat it on the window, because there is no way to hold the build without the clock. |

## New findings, worst first

### N1. A feasible typed value can still be refused "exceeds the absolute tolerance". Wrong behaviour. CONFIRMED by test. Older than this batch: v0.33.5 refuses 5 of the same 48 (the same three, plus 116.95 at -5 % and -7 %, which v0.34 now accepts), so it is fewer now, not new.

`crates/model/src/document/sketch.rs` (`solve_prefer_points`, the `returning` flag) and `crates/engine/src/sketch/solver.rs` (`solve_returning_dimension`, `refine_fixed`). The tighter retry is given only to a value the sketch held before. In the probe (`zz_review_j_channel.rs`, `review_j2_channel_scan`), each of the four dimensions of `docs/notes/2026-12-02/by-hand-5/channel.solid`, Sketch 2, is set to its value ±1, 2, 3, 5, 7 and 10 %:
- 45 of 48 are accepted.
- Distance 1 = 13.9 at +5 % (14.595) is refused "The sketch exceeds the absolute tolerance of 0.000001 mm ... Conflicts with Distance Point 6 to Vertical axis = 12 mm". Yet +3 % and +7 % are accepted.
- Distance Point 6 to Vertical axis = 12 at ±10 % is refused the same way, while ±7 % is accepted.

The value typed back is now accepted, so the first pass's case is repaired. But that is the instance; the class remains: a feasible value, between two accepted ones, refused with words that blame another dimension. A person typing 14.595 is told their sketch conflicts. The likely repair is to give every edit the same tightened retry the returning value gets.

### N2. A radial Hole through a cylinder of radius 1000 goes "about" where the same Cut is exact. Cosmetic: honest, inside its bound. CONFIRMED by test.

`crates/engine/src/radial_hole.rs` (`RadialHole::resolve` to `Solid::Holes`), probe `review_j2_big_cylinder_hole`. The case is a cylinder of r 1000 x 40 with a radial Hole of 0.5, Through All:
- It builds approximate, "the exact kernel could not verify this shape". The facets give 125,503,877.36.
- The window's figure, `shown_volume`, is 125,662,103.59 ± 63,291 against the true 125,663,313.44 (pi 1e6 x 40 - 2 hs(1000, 0.25)). That holds.
- Blind 3, or a drill of 2 or 20, is exact.
- The same geometry made by a Cut with a cylinder primitive of r 0.25 is exact (125,663,313.444772), in v0.33.5 and in v0.34 alike.

So the Hole command loses exactness the Cut keeps. The facade change 7c6f2e6c does not affect it (identical before and after on the Cut).

### N3. After Undo, the movement notice still says the centreline "moved ... to make room". Cosmetic. CONFIRMED by test.

`crates/model/src/document.rs:1549-1576` (`sketch_motion_notices`). This is the must-move case: axis-drift.solid with the profile fixed by two corners, D30 to 33.
- The edit says "Line 1, a centreline, moved 1.5 mm to make room for Diameter 1. Fix it to hold it." This is true: it moved 1.499999982.
- After Undo the same words are repeated, and so is the Revolve's "The centreline moved. This revolve's bore changed size", while the line is back at -5.
- After Redo they are repeated once, which is right.
- An unrelated edit then clears them.

The report calls this "Undo and Redo each reported the move once". On Undo the words should say the line moved back.

## The probes, one line each

**The centreline, wider** (`zz_review_j2_scan.rs`).
- Scope: every 0.1 from a quarter of the value to three times it.
  - On the seventh session's three shaft files.
  - On a fresh profile beside a centreline at 0, 90 and 30 degrees, through the origin and through (7, -3).
  - With a diameter, a radius, two diameters at once, and a diameter plus a length sharing a corner.
  - With the centreline free, fixed, and tied to the origin by one end: 60 configurations and 31,138 edits.
- Results: moved and nothing said: **0**. Moved and said: 2 (axis-drift and axis-drift-after at Ø10, where the top would meet the bottom line). Held: all the rest. Refused: 0.
- The must-move case: the notice reads 1.5 for 1.499999982 and 0.617283 for 0.617283493, true to the micron and said once per edit. Undo repeats it (N3). A move of 1.0e-6 or less is not said, at the tolerance.
- The baseline of 2,384 fully fixed edits against v0.33.5: the same 264 refusals and no other change; points within 9.1e-7, as before. The 4 under-defined edits that changed since fb7b373e are the axis-drift ±10 % ones, now held.
- CPU for the whole differential, process time: v0.33.5 70.2 s, fb7b373e 56.5 s, v0.34 52.3 s, the same 3,127 edits. No regression.

**What you typed.**
- Read: the 13 calls of `publish_panel_text`, and every other `set_text` on a text input in `app/src`.
- The others write only on a person's own action, so they do not touch a field being typed in:
  - the sketch's size entry, cleared on Return, Escape, Cancel or a new sketch;
  - the feature tool's value and count, set when the tool starts;
  - a pattern's direction from its menu;
  - the conflict name;
  - the face-placement fields, written with no binding, but those fields are disabled whenever they are written (`sketch_has_support`).
- I found no fourteenth site that writes over an enabled, focused field.
- On the window: `channel.solid`'s 148-point sketch. Type Distance Point 6 to Horizontal axis (a 2 to 10 s solve) and press Return. At once pick Radius 1 and type a new value without Return, wait for the first edit to land, then press Return.
  - 10 of 10 runs kept what was typed in the second field, and both values were committed.
  - Finish Sketch and Save wrote 116.95 and 3.0, the last values typed.
- Not run: the remaining scenarios of the brief's list on the window, by counts (rename in the tree, placement, the Delete bar, Edges, Undo with focus, recovery). They need a late answer timed against typing. The engineer's app tests hold the replies for most of them, and I could not add an app test without editing a module list under `app/src`.

**Opposite holes and Up to Next** (`review_j2_holes_meeting`), on a shaft of r 10 with drills of 4:
- A cross hole Up to Next into a through cross bore: 12,212.607466 for V0 - 2 hs(10,2) - (hs(10,2) - 64/3) = 12,212.607330, exact. The drill stops where the last line of the drill reaches the bore (z = 0).
- The third hole opposite it (coaxial with the second, through the bore) is refused "Up to Next meets the curved face (the wall of Hole 1) again before the whole profile clears ... Choose Blind or Up to Face". Beyond its stop the drill runs in void out of the part, so Through All is the same part; the refusal is honest.
- A third at 45 degrees into two crossing bores is refused the same way. There is no single depth where the whole drill is in the void (its lines leave the wall at different depths and some re-enter material first), so the refusal is by the rule.
- A cross hole 3 mm above the bore (the drills overlap by 1 mm) is refused the same way. The drill does not clear, so this is right.
- Up to Next coaxial into a blind hole's bottom: refused "finds no void ... Choose Through All". Through All gives the same part, so it is acceptable.
- Up to Next into a keyway's floor: 50,391.643046 for stock - (hs(22.5,2.1) - 12.5 pi 2.1^2), exact.
- From the far side, it stops at the bore: 50,356.238993, exact. No body was called exact that is not; no stop was put in the wrong place.
- Not run: a bore widened by a Revolve Cut groove (Revolve Cut is the other reviewer's).

**From end** (`review_j2_from_end_datums`), on a stepped shaft (r 10 on a flange r 20):
- The datum is "the top of Cylinder 2" (the shoulder) and 15 is right.
- With a fillet of 2 at the shoulder it is still the shoulder and 15.
- Other end names "the top of Cylinder 1" with 25, past a chamfer of 2 and on a slanted top, where the remaining flat is still at 40. All write version 38, since they are named.
- A dome (cylinder joined to a ball) is refused "Wait for the exact face before placing a round Hole", because that union builds approximate.
- A v38 file keeps its seat (above).
- Other end pressed while the input rebuilds: covered by the engineer's queue tests (one and two presses), not run on the window.

**The facade's change** (`review_j2_facade` and `zz_review_j2_facade_cmp.rs`, run on v0.33.5 and v0.34). The results are identical before and after:
- obrounds of 200 x r 0.5 x 1 and 400 x r 0.05 x 0.5: exact and right;
- a cone of 10 to 0.05 over 20: exact, 2,104.919438 = pi 20/3 (100 + 0.5 + 0.0025);
- a cylinder of r 1000: exact;
- a fillet of 0.01: approximate in both, 23,999.999354 for 23,999.999356;
- a thin obround (r 0.2) cut across its end: approximate in both, "triangle check";
- a cut near the cone's apex: "a dimension is outside the exact size range", in both.

The facade's change neither fixed these nor broke anything I tried. The radial Holes on the obrounds are exact and right to 4e-6. The thin one, r 0.2 drilled 0.2, is "about", as its Cut is.

**`tools/gate/volumes.sh`** printed "volumes: 38 bodies compared, 0 not compared, all as recorded" (140.2 s of CPU, 12 bodies needing more than the first 5 s).

**Class or instance.**
- v0.33.13: the class, for held dimensions and drags; the scan finds no silent move in any configuration.
- v0.33.14: the class as far as I can read, with one function and no other writer to a focused enabled field.
- v0.33.15: the class for Up to Next with a bore made by a hole (any angle). The datum repair is the class, with exact extremes. The obround repair is the instance: the thinner obround is still "about", as before.
- The returning-value retry is the instance of a wider class (N1).

## Tests to keep (at most eight)

1. `zz_review_j2_scan.rs` `review_j2_wide_scan`: 0 silent moves over the 60 configurations.
2. `zz_review_j2_scan.rs` `review_j2_must_move`: the notice's distance to the micron; and, after a repair, its words after Undo.
3. `zz_review_j_channel.rs` `review_j2_channel_scan`: no tolerance refusal between two accepted values (fails today at +5 % and ±10 %).
4. `zz_review_j2_holes.rs` `review_j2_holes_meeting`: the cross hole into a cross bore and the keyway's floor, against their closed forms.
5. `zz_review_j2_holes.rs` `review_j2_v38_seat`: a version 38 hole on a slanted end keeps its seat and its bytes.
6. `zz_review_j2_holes.rs` `review_j2_big_cylinder_hole`: the radial Hole exact where the Cut is (fails today at r 1000, d 0.5).
7. `zz_review_j2_facade_cmp.rs`: the close-sample bodies, as a before-and-after table for the next facade change.
8. `probes2/typed_race.py`: a second dimension typed while the first solves, 10 runs, values read from the saved file.

Ended (date): Thu Dec  3 18:12:50 PST 2026.

## What you typed (v0.33.14), run: the coordinator's eight (started Thu Dec 3 18:13:29 PST 2026)

How it was run:
- A throw-away app test (`probes2/zz_review_j2_typed.rs`) was added as a module under `app/src/refresh/tests/`, then removed. `refresh/tests.rs` was restored and the worktree is clean.
- It uses the handle `draft1`'s own tests use: the bracket's Chamfer 1 set to 15 mm, and the failed history of that revision held at the mailbox (`take_failed_history`). That answer is released with `deliver` while the field holds a draft.
- **older** means a committed rename was made after the held revision, so the answer arrives for an older revision. **same** means no such edit.
- Each case runs to Return or to a blur (focus to the view). Then Save, and the saved file is reopened with `Document::open`.
- Every case runs in all four combinations (older/same × Return/blur) unless its line says otherwise.
- The window runs used the hidden window with private folders (`data3/`, `locks3/`) and `quit`; pgrep shows none left.

| # | Case | Result |
| --- | --- | --- |
| 1 | Hole on a round face: From end (12) and Angle (39) | Kept in all 4 combinations. The file holds (12, 270) and (20, 39). |
| 2 | Pattern Count (4) and Spacing (51); a Sketch Row's count edited on an existing row (5 to 7) | Kept in all 4. The Row's count was run with Return only, older and same. The file holds count 4, spacing 51, and 7 outlines. |
| 3 | Sketch dimension typed while an earlier one solves (window) | Kept 10 of 10 (the first part of this pass). The file holds the last values typed. |
| 4 | Rename (Extrude 1 to Gusset) | Kept in all 4. |
| 5 | Placement X 3.5 and rotation Y 35 | Kept in all 4. |
| 6 | Undo pressed while the rename is typed; Delete pressed (the bar does open: "Nothing is deleted yet: answer Delete 14 or Cancel above"); Edges pressed on Fillet 1 while its radius is typed | Draft kept in each, and Return commits and saves it: Gusset, Gusset, 3. |
| 7 | Revolve Angle (270), Revolve Cut Angle (180), Extrude 3 depth (7), Cut 1 depth with End changed before the answer | Revolve, Revolve Cut and Extrude 3 depth kept: the depth is saved as -7, keeping the cut's side. For Cut 1 see N4. |
| 8 | Document taken back with a field focused | **Not reached.** `Command::Discard(Discard::Reload)` with no reload offer does nothing; recovery proper needs a second instance and a recovery copy, which I did not build. What was seen: the typed rename stayed in the field. Save then refused "bracket.solid changed on disk since this document was opened or saved", so the disk's version stayed in the file. No value was written over another. |
| F8 | Other end pressed while the input rebuilds (hidden window: height 40 to 60 typed, then Other end on the Hole, the part still "checking exact geometry" at the press) | **10 of 10** saved From end 45 from the upper end (60 - 15), the hole in place. Repaired on the window. |

Outcome:
- Blur (focus moved without Return): in every case the field shows the value typed, and the value is committed and saved. No stale value was left showing.
- No case saved a value the person did not type, and no case lost one they did: no loss of work.

### N4. A depth draft typed before the End is changed puts the End back to Blind on Return. Wrong behaviour, said in the status. CONFIRMED by test.

`app/src/refresh.rs` (the draft binding `Property(id, Size(1))` survives the End change) and `crates/model/src/document/extrusions.rs:406-426` (`set_extrusion_depth` sets Blind). The test is `review_j2_typed_end_and_delete`:
1. The bracket's Cut 1 is made Blind.
2. Depth 7 is typed and not committed.
3. End is changed to Through All, as the list does.
4. The held answer lands; the field still shows 7.
5. Return.

The status says "Blind depth 7 mm" and the file holds (Blind, -7): the End the person chose last is undone. The depth field stays shown under Through All, and its draft survives the change of End by design (same binding). A person who chooses Through All while a depth is half-typed then presses Return to "finish" gets Blind. It is said, so it is not silent, and one Undo brings it back.

This pass's clock: Thu Dec  3 18:27:36 PST 2026.
