# hole3: a repeater builds what cuts, says what it left out, and fails only when it made nothing (by-hand 8, finding 6)

Engineer: a fresh Claude engineer (Opus, high effort), from `rulings/hole3-brief.md` and
the ruling in `rulings/by-hand-8-assignments.md` (the section of 00:30). Worktree
`.worktrees/v017`, branch `hole3`, handed back at `e0908e48` on 2026-12-04 at about 01:25.
**Not merged: reviewed on its branch first.**

## The first hand-back (about 00:10): "No", asking for a ruling

Item 1 was built, but two earlier demos (v0.11, v0.16) and one model test expected a
copy off the part to fail the whole row. What the designer's case did: Hole 3 selected,
Circular Pattern of 4: the copy at 90 degrees lands in Hole 2; its drill found its start
where the axis first meets material, the far wall of the bore, went through the hub
there, found no void, and the whole pattern was refused. The rule
(`crates/engine/src/hole_copies.rs`, called once from `bindings.rs` `land()`): every entry
of a Hole row with more than one entry is landed on the exact stock; one with nothing to
remove is left out with words; the rest are built. Found beyond the case: a Blind copy
over an existing hole used to be drilled into the far wall, a wrong part with nothing
said.

## The second hand-back, as given

**Can this be merged: Yes.** Branch `hole3` is at `e0908e48`, with `main` merged in and
every target built. After that merge I reran only the app tests for patterns, finish,
fields and Hole-first (215 passed). The run before it, on `01a47ddb`: 1297 engine and app
tests and 705 model tests passed, none failed; v0.11, v0.16, v0.20, v0.31, v0.32 and v0.34
all passed; the volume table matched (38 bodies). Nothing under `vendor/` changed.

**Rule 2 is in.** A repeater none of whose own copies cuts (the seed doesn't count) fails
with "makes nothing: its copy, Hole copy 2, lands off the part ..." and passes its body on.
`history.rs`, v0.16 and the app's two pattern/mirror tests pass unchanged. Two expectations
changed, because the rule changes their outcome:
- **v0.11**, step "typed offsets...": the Linear Pattern at spacing 25 expected "(failed)"
  and "Hole copy 5". It now expects "(4 of 5 cut)", 23372 mm3 and "Copy 5 lands off the
  part".
- **`review_h_grid.rs`**: the 5x4 grid with a row off the plate expected the error "Hole
  copy 16 does not land on the part". It now expects 15 bores built and 5 copies left out,
  off the part.

**Table:** 9 cases x 3 depth rules, 27 exact builds. Every repeater appears with all of
its copies missing (fails; the passed-on body matches its hand figure), with some missing,
and with none. All are within 0.0006 mm3 of the closed forms.

**Taking the landing out** (on a temporary copy, then restored): both `hole_copies` tests
fail. One case shows a wrong part: 50482.67 mm3 where the hand figure is 50545.79, the
far-wall drill.

**Volume table:** no line changed. 305.8 s of CPU against 297.4 s without the landing, so
+8.4 s (+2.8%) over the 38 bodies.

**Item 2:** the one place a typed value is read, `read_value`, is shared by every feature
and was already right. The fault was the status: the next build reply replaced the
refusal. It now reads "\"abc\" is not a number. Hole 2 failed ...". Checked on the hidden
window only; it has no test.

**Item 3:** fixed in the command's pick rule (`needs_picks`), not at `finish.rs:319`. Hole
pressed with a body selected, rolled back or not, now asks for the face. Checked on the
window (Hole 4 was created while rolled back), with a test.

**Item 4:** left.

**`split_pieces` for a Hole:** not small. Holes have no Boolean steps to count pieces from,
so it needs changes in `recipe.rs`, `exact.rs` and the app. Left.

**Shared files I touched:** `CHANGELOG.md`, `demos/v0.11.sh`, and in the app `combine.rs`,
`patterns.rs`, `refresh.rs`, `commands.rs`, `replies.rs`, `deferred_input.rs` and
`field_choices.rs`.

## The review before its merge, and the third hand-back (2026-12-04)

**Review L, 01:45 to 01:55** (`../review-l-hole3-before-merge.md`): the designer's case
right to a hand figure worked two ways; not clean. An Up to Next copy over a shallow
pocket was left out with "removes nothing" where it would drill from the pocket's floor
into the bore (a hole too few, untrue words); a copy over a smaller hole was left out by
design; the table did not fail with the far-wall drill put back; a patterned Extrude Cut
said nothing. The ruling sent back: "has this copy something to remove" is decided by
what the cut would remove, not by where its axis starts; the table holds both directions.

**Third hand-back (`8602db93`, about 02:45):**

**Can this be merged: Yes.** The four review faults are repaired. The last run on
`62c604ca` had 2004 tests passed and 1 failed (`review_h_edge_grids`, then updated); the
six demos passed, and the volume table matched, 38 bodies. Since then `main` is merged in
(`8602db93`), every target builds, and the hole, review-H, history and cylinder tests
pass. After that merge I did not rerun the volume table, which now has a new part, or the
demos.

**How "something to remove" is decided:** a copy is the seed's drill moved, beginning
where it was put. A copy that begins on a face cuts. One that does not is cut from the
stock on the exact body and its volume compared. Up to Next is measured from the first
material it meets. The volume table took 321.5 s of CPU against 297.4 s without the
landing (+8%), measured on this branch, not on `main`.

**Table:** 13 places x repeaters x 3 depth rules = 39 cells, each checking volume against
a hand figure and the count the row says. Each fault put back fails cells: a copy in a
void fails the whole row, 2 cells fail; a Blind copy drilled from the far wall, 4; a copy
that would cut is left out, 10; a copy with nothing to cut is counted as cut, 6.

**Pocket, Circular 4:** Blind built 50,581.1361, hand 50,581.1355 (with the fault
50,553.427); Up to Next built 50,328.6843, hand 50,328.6839.
**Smaller hole, Blind:** Circular 4 built 50,594.7224, hand 50,594.7218 (with the fault
50,482.673); Mirror built 50,815.7130, hand 50,815.7130.

**Extrude Cut and Revolve Cut:** both are counted by one function on the exact body; the
row reads "(2 of 3 cut)". Extrude Cut is tested; Revolve Cut is not.

**Changed expectation:** `review_h_edge_grids` "Y" used to fail the row. It now builds 3
and leaves 3 out.

**Left (in the changelog):** two kinds of copy that would cut are still left out and said
rather than built: an Up to Next copy over a smaller hole; a copy of a Hole on a flat face
whose face is not under it. Not in the table: a copy partly over a hole, on a thin wall,
or with only its rim in material. A Hole that leaves the part in pieces still says
nothing. Item 4 not started.

## The second review, and the branch finished by a fresh engineer (2026-12-04)

**Review L, 02:44 to 02:55** (`../review-l-hole3-second-round.md`): both of its findings
repaired, the four faults put back all caught; not clean. An ordinary Hole on a plate's
top face under a Linear Pattern of 3, the third copy over a lower step: the whole row
fails with "Hole copy 3 does not land on the part", untrue, and copy 2 is not built. The
table had no case of an ordinary Hole on a flat face. By decision N-103 the branch went
to a fresh engineer (`rulings/hole4-brief.md`).

**Hand-back (`789c9149`, about 04:00):**

**Can this be merged: Yes.** The reviewer's case is repaired at the one place that decides
it, the new table passes, every fault I put back fails it, and the gates are clean. Branch
`hole3`, commits e7cf8805 and merge 789c9149, worktree `.worktrees/v017`.

**What really happened.** I reproduced it before changing anything: Blind 6 and Through
All both failed with "Hole copy 3 does not land on the part". The probe's step is 2 mm
lower (and 0.5 mm), not 1 or 4. `land` accepted the step as "on its face" because it uses
the legacy 2 mm tolerance. `cutters_at` then asked for an exact face and failed the whole
row. A step more than 2 mm lower was left out "only in part" instead.

**The fix.** `hole_copies::begins` now says, for every flat-face entry, whether it begins
on a face, in the air or inside material. `land` and both backends all ask it; the old
copy check is gone from that path. Points of a sketch off a face still use the earlier
along-the-axis path.

**New cells: 324** (3 hole kinds x 9 places x 4 repeaters x 3 depth rules), plus the
Revolve Cut and Extrude Cut counts and a hairline-narrower hole. Simple dia 4, Linear 3,
Blind 6: over a step 1 mm lower (5 deep) built 23186.3717, hand 23186.3717; over a step
4 mm lower (2 deep) 21424.0708 and 21424.0708; over a pocket 23598.9381 and 23598.9381;
over a higher step, left out, "begins inside the part", 25049.2036 and 25049.2036.

**Faults put back:** a copy over a step fails the whole row: 90 cells and the sliver
test; a copy drilled from the step: 12; inside counted as air: 27; the no-seat check off:
63; a sketch point off the part fails the Hole: 36; a narrower measuring drill: the
sliver test.

**Measuring drill:** the one that cuts; under 0.0005 mm3 counts as nothing, and the words
say so.

**Gates:** volumes "39 compared, all as recorded", 240.7 s CPU against main's 235.3 s. One
line changed: the cover fixture still fails, with new words. All six demos pass.

**Left:** sketch points start on the face their axis meets (N-083), copies at the seed's
level. Some Up to Next cases are left out with true words.

## The third review, and the fresh engineer's second round (2026-12-04)

**Review L, 04:03 to 04:22** (`../review-l-hole3-third-round.md`): its own step cases
build 3 of 3 to its hand figures; the 324 expected volumes are closed forms (two worked
by the reviewer); 7 of 8 faults caught by its own hand. Not clean: a plate turned by a
hair (1e-5 to 0.01 degrees) with a Hole on its top face and a Linear Pattern of 3 fails
the whole row as "begins inside the part" (`ON_FACE = 1e-6` mm); the cover fixture's
reason is untrue. The ruling sent back: a copy that lies under or over the seed's own
face, by its name, is on that face and drills from it; only a different face is a step.
And for the record: a Hole at the points of a sketch and a repeater's copy stay two
rules (N-083).

**Hand-back (`128c7107`, about 05:18):**

**Can this be merged: Yes.** The turned plate now builds, the cover's words are true, and
the gates pass. Branch `hole3`, merge commit 128c7107.

**The seed's own face.** It is decided by what the face is (`hole_copies::on_seed_face`):
a face with the seed face's outward normal, lying in its plane, which includes pieces a
slot cuts off. How far the copy is from it does not count. If that face is anywhere on a
copy's axis, the copy begins where its axis meets it, at the nearest piece. Otherwise the
earlier rules apply. Leaning copies reach 0.001 mm further back, because at 0.001 degrees
the exact kernel failed 7 cells.

**Turned-plate cells:** 288, in their own test (3 hole kinds x X/Y/Z x 1e-5/1e-3/0.01/1
degree x 4 repeaters x Blind/Through All). All pass. Example: Linear 3 turned 1 degree
about Z, Through All, built 17622.951455 against 18000 - 3 pi 4 x 10 / cos 1 = 17622.95146.

**Faults put back:** distance only, `ON_FACE` 1e-6: 78 turned cells fail. Distance only,
`ON_FACE` 0.01: 18 cells fail, the 1 degree turns.

**Cover:** Mirror 3 mirrors across the plate's top face, not about YZ as the review read
it, so its copies face up. New line: "makes nothing: ... Hole copy 5, lands in the side of
Extrude 2 along Arc 6 and removes nothing (under 0.0005 mm3, ...)". Removal is now
measured first, and a Through All measure goes forward only.

**Changelog:** "a Hole at the points of a sketch drills each hole from the surface its
point is over (N-083), while a pattern's or mirror's copy is the seed's hole moved, its
depth measured from the seed's level".

**Gates:** engine, model and app tests pass, 872 in the app. Two tests now build a copy
under or over its seed's face, by the ruling. Volumes: all 39 as recorded, 254.1 s of CPU.
All six demos pass.

## The fourth review, the restart, and the last round by a fresh engineer (2026-12-04)

**Review K, 05:19 to 05:45** (the `hole3` section at the end of
`../review-k-repairs-before-merge.md`): eight parts of its own match hand figures, steps
are drilled from the seed's level, all five faults caught, 122 saved files the same. Not
clean: on the designer's own sheave the panel says the copy that lands in Hole 2 "finds
no void to stop in", the phrase the designer had called false; a grid whose copies land
on each other (6 copies, 3 bores) counts them as cut and says nothing; a counterbore
across a slot is left out with words that are not quite true. The machine was restarted
before the round was sent; a fresh engineer took it from `../rulings/hole5-brief.md`.

**Hand-back (`1b312e9a`, about 18:45):**

**Can this be merged: Yes.** It still needs the independent review on its branch. All
three faults are repaired. Each fix fails its tests when the fault is put back, and every
check I ran passed. Branch `hole3` is at 1b312e9a in `.worktrees/v017`. main is merged in
and every target builds. The worktree is clean.

**The one function for a copy's words:** `hole_copies::words(Landing)` in
`crates/engine/src/hole_copies.rs`. Before, words were chosen in `describe`,
`inside_words`, `begins_words`, the NO_VOID branch of `bindings::land`, and the NoWall,
Unresolved and fallback strings in `land` and `hole_shape`.

**The sheave, read on the hidden window:** "3 of 4 copies cut. The copy turned 270 degrees
lands in Hole 2, an opening already there, and removes nothing (under 0.0005 mm3, measured
with the drill that cuts)". 53772.33 mm3. The copy's words now come from measuring Hole
3's drill moved to that place.

**Copies on each other:** a copy whose cut lies inside the cut of the seed or of an
earlier copy is left out and not counted; it is the later one. The seed counts as one of
the row (so "3 of 6 cut"). Partly overlapping copies both cut. If none of a repeater's
copies cuts, the repeater makes nothing. New cells: 36 (6 kinds of landing x 2 Hole kinds
x 3 depth rules), plus review K's grid at 59623.009 mm3 and one panel test in the app.
Two points of a sketch at one place give only one hole, by design.

**Faults put back:** words not measured: 2 of 39 cells fail. Coinciding copies counted as
cut: 24 of 36, 11 of 39, the grid test, `review_h_edge_grids`, the `patterns` test and the
app test fail. Counterbore seat not measured: 36 of 324 cells and the slot test fail.

**The counterbore across a slot:** "would have a seat that is not whole: part of its
counterbore or countersink is on the face at the seed's level and part is over an opening,
a lower face or past the part's edge: it is left out".

**volumes.sh:** 39 bodies compared. One line differed and I rewrote the table for it: the
cover's Mirror 3 now says "lands in the opening bounded by the side of Extrude 2 along Arc
6". Its state and volume are the same.

**Tests and demos:** all six demos pass. App: 873 passed, 0 failed (three of its tests
changed for the new rule). Engine: 442 passed. Model: 715 passed.

**Left:** coinciding copies are found from where each cut begins and ends along its axis,
not by measuring volume. A copy that lies inside two earlier copies together still counts
as cut. A counterbore copy with its whole seat on the face is still left out (said as a
known limit). Two sketch points at one place drill one hole with nothing said.

## The fifth review, and the round after it (2026-12-04)

**The review** (a reviewer fresh to the branch, 18:46 to 19:19;
`../../2026-12-04/review-m-hole3-before-merge.md`): the designer's sheave and the four
earlier reviews' cases hold; plain counterbored patterns build; its own flange, grid and
mirrored tapped hole match hand figures; all five faults put back are caught; 53 saved
parts the same on `main` and on the branch but for the cover's words. Held for N1: a Hole
on a channel's floor mirrored (or turned 180 degrees) onto the channel's ceiling is left
out as "lands where Hole 1 has already cut", and the row fails, though the copy has
37.699 mm3 to remove: coinciding copies were found from where each cut begins and ends
along its axis, which is false for a drill begun inside a cavity. The ruling sent back:
the copies are taken in order, each cut from the body as it stands after the ones before
it and measured; a shortcut only where it is provably the same answer.

**Hand-back (`5c6da230`, 20:12):**

**Can this be merged: Yes.** N1 is repaired, every check passed, and the branch still goes
to its review before merge. Branch `hole3` is at 5c6da230 (main merged, notes only since
the runs).

**Coincidence now:** copies are taken in order. Each kept copy is cut from the body after
the copies before it, measured on the exact body. Shortcut without measuring only when
provably the same cut: same direction, same start, no deeper (`same_cut`). A copy whose
cut's box meets no earlier cut's box keeps what it removes from the stock. Otherwise it
is measured (two exact builds) against the earlier cuts it meets. Cost: volumes.sh shows
all 39 as recorded, 183.4 s of CPU (321.5 s before). The hole tables run in about the same
time as before.

**T1 and T4:** both 55924.6018 against the hand 55924.6018. The hidden window shows
"Mirror 1" and "Circular Pattern 1", not failed, 55924.602.

**New cells:** 26 Holes on inside faces: channel floor and ceiling, pocket wall. Each
under Mirror, turned 180 degrees, same face, on the seed, and in the channel's air. Blind
3 and Through All. With the old `inside_cut` put back, 14 of the 26 fail, plus 8 of 39
hub cells.

**Checks:** all 34 demos pass. Engine 442, app 880, model 716 tests passed, 0 failed.

**Left:** a Hole on a bore's inside is refused by design, so it is not in the table. The
counterbore over a pilot hole is a kept known limit.

**Reviewed a sixth time before its merge** (20:38 to 21:05;
`../../2026-12-04/review-m-hole3-second-round.md`): clean. N1 repaired in the test and on
the hidden window (T1 and T4 build 55924.602, as the two holes put by hand). `same_cut`
only compares copies of one row, which share one drill and seat; the boxes are the
drills' own, so "apart" proves the cuts are apart; a copy landing wholly in another row's
hole is left out in true words and comes back when that hole is made smaller. A Circular
Pattern of 4 across a plate reads "2 of 4 cut", the copy at 270 degrees named against the
copy at 90. Faults put back: the old `inside_cut`, 14 of 26 and 8 of 39 cells; `same_cut`
true for any two cuts on one axis, 14 of 26 and 21 of 39; the box test always apart, 8 of
39. 264 lines of saved parts the same as `main` but for the cover's words. All 34 demos,
the volumes table, the app's test crate (880) and the model's tests (716) pass. One note:
a copy 1e-6 mm off the seed's axis is taken as the same cut without being measured (it
would shave 0.00004 mm3, under the stated 0.0005).

**Merged by the architect on 2026-12-04 at 21:12** (no conflict; it meets `visit5` in four
files of the window, merged by git). On the merged tree: every target compiled; the
app's tests, 880 passed, 0 failed. Decision N-104 records the rule. The release check
runs next on this tree, alone.
