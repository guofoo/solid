HELD: a wrong part that v0.34 does not have. A suppressed Hole under a Mirror of a Mirror (and under a Mirror on a reference plane, one deep, and under a Circular Pattern or Mirror of a repeat) still cuts: the outer repeat cuts an image of the feature below the seed (Hole 2). The v0.34 tag build (ae3904c6, built by me) gives the right body in every such case. It came in with the cpaxis merge (c84ea8e3), so under decision N-125 this release brings it.

# Review AB: the final tree of v0.34.1 (fbd91829), read-only

Reviewer AB, Claude (Opus 5.5). Started 01:03 (date), 2026-12-06. Worktree
/Users/edwardtan/git/solid-new/.worktrees/v016 at fbd91829, release build. Scratch:
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB (probes/, parts/, runs/).

Builds used:
- candidate: fbd91829 (program = bc746045), built in the worktree.
- v0.34 from its tag: ae3904c6, built by me in the worktree, kept at `reviewAB/bin-v034/`.
- `scratchpad/main-bin/solid`, which the brief calls the v0.34 reader. **It is not the tag's
  build**: it is dated 2026-12-05 00:52 and earlier briefs describe it as "a build of main"
  (main then held hole3, delete3, fixh3/4, edges3, picks stage 1 and more). It gives the same
  answers as the tag build in every 3b case I ran on both, but I answer "v0.34" from my own tag build.
- `scratchpad/main-bin-5cf94c13/solid` (main of the afternoon).
- For the bisect: `reviewAB/bin-1e01e088` (main before kernel1), `bin-bcf42d04` (kernel1),
  `bin-b9f1f85e` (kernel2), `bin-c84ea8e3` (cpaxis), all built by me from those commits.

## Findings, worst first

### 1. WRONG PART, CONFIRMED, holds the tag: a suppressed seed under a repeat still cuts, through the repeat above it; new since v0.34 (cpaxis merge)

Steps (by saved files; every file is in `parts/v2/`, made by `probes/variants.py` and
`probes/variants2.py` from by-hand 5's `enclosure-utn.solid`; each opened hidden, the exact body
awaited, the part's volume read from Properties, `probes/run3b.sh`):
1. Open `parts/v2/MM-seedsup.solid` (the enclosure with Hole 1 `"suppressed": true`; Mirror 1 of
   Hole 1 across YZ, Mirror 2 of Mirror 1 across XY, as the designer built it).
2. The part reads 78150.489 mm3; Mirror 2's row "Mirror 2 (2 of 2 cut)". With Hole 1 and both
   Mirrors suppressed (`allsup.solid`) it reads 78209.394 (= review AA's figure with them
   deleted). v0.34 (tag build) reads 78209.394 for `MM-seedsup.solid`, with no count.

**What the extra cut is (the engineer's cause, checked by running, not by reading only):** the
58.905 mm3 is one image across XY of Hole 2 (Ø5 through the 3 mm floor, π·2.5²·3 = 58.905), not
an M3 hole (π·1.25²·12 = 58.905 too; the two figures coincide). Proof: with Hole 2 made Ø6
(`D6-*.solid`), all three suppressed reads 78183.476 (= 78209.394 − π·3·(9 − 6.25) = 78183.476,
by hand) and Hole 1 alone suppressed reads 78098.653 (= 78183.476 − π·9·3 = 78098.653, by hand):
exactly one more Ø6 × 3 hole, the image of Hole 2.

**Where it comes from (bisected by building):** main before kernel1 (1e01e088), kernel1
(bcf42d04) and kernel2 (b9f1f85e) are right (78209.394 on `MM-seedsup` and `RPxy-seedsup`); the
cpaxis merge c84ea8e3 is wrong (78150.489 on both). Its one change on this path is
`crates/engine/src/repeat.rs:287` (fbd91829 line numbers), `Repeat::feature`:

```rust
Solid::Placed { solid, position, rotation } => {
    let mut core = solid.as_ref();
    while let Solid::Placed { solid, .. } | Solid::Tagged { solid, .. } = core { core = solid; }
    if matches!(core, Solid::Holes { .. } | Solid::Hole { .. } | Solid::Boolean { .. } | Solid::Rib { .. }) {
        ... .feature(*solid, owner)       // repeats the feature found under the placement
```

Before cpaxis a `Placed` input was passed through (`passthrough @ Solid::Placed { .. } =>
Some(self.place(passthrough))`). A repeat whose seed is suppressed hands on its stock as
`input.place(source)` (`crates/model/src/document/patterns.rs:260`); the repeat above it now
unwraps that placement, finds the stock's own last feature (Hole 2, a `Solid::Hole`) and repeats
it. A Mirror on a reference plane (`mirror_plane_in_history`, `crates/model/src/document/planes.rs`)
has no suppressed check of its own, so there the fault is one deep.

**Its reach, one line per case** (candidate | v0.34 tag build; reference with the seed suppressed =
the part with no Hole 1 copies; "M" files have Mirror 2 removed, so Cut 3 fails in both builds
and their no-hole reference is 78809.394):

| Case (file in parts/v2) | Candidate: volume, row | v0.34: volume, row | Right? |
| --- | --- | --- | --- |
| Mirror of Mirror, seed suppressed (MM-seedsup) | 78150.489, "Mirror 2 (2 of 2 cut)" | 78209.394, no count | **candidate wrong, new** |
| Mirror (XY) of Linear Pattern, seed suppressed (ML-seedsup) | 78150.489, "Mirror 2 (2 of 2 cut)" | 78209.394 | **candidate wrong, new** |
| Circular Pattern (Y, 2) of Mirror, seed suppressed (CM-seedsup) | 78150.489, "Mirror 2 (2 of 2 cut)" | 78209.394 | **candidate wrong, new** |
| Mirror on a reference plane (Plane 1 on XY), one deep, seed suppressed (RPxy-seedsup) | 78150.489, "Mirror 1 (2 of 2 cut)" | 78209.394 | **candidate wrong, new** |
| Mirror on a reference plane on YZ, one deep, seed suppressed (RP-seedsup) | 78209.394 (Hole 2's image falls on Hole 2), "Mirror 1 (1 of 2 cut)" | 78209.394, no count | candidate: wrong count, new |
| Linear Pattern (Z, 44) of Linear Pattern, seed suppressed (LL-seedsup) | 78209.394 (the image lands outside the part), "Mirror 2 (1 of 2 cut)" | 78209.394 | candidate: wrong count, new |
| Linear Pattern (Z, 44) of Mirror, seed suppressed (LM-seedsup) | 78209.394, "Mirror 2 (1 of 2 cut)" | 78209.394 | candidate: wrong count, new |
| One Mirror (YZ) of a suppressed Hole (M-seedsup; and Y-seedsup with Mirror 2 suppressed) | 78809.394 / 78209.394, no count | same | right |
| One Mirror on a face (side of Extrude 1, offset −70 = YZ) of a suppressed Hole (F70n-seedsup, F70p-seedsup) | 78209.394 | not run on v0.34 | right |
| One Linear Pattern / one Circular Pattern of a suppressed Hole (L-, C-seedsup) | 78809.394 | not run on v0.34 | right |
| Inner Mirror suppressed, Hole 1 on (MM-, ML-, LL-, LM-, CM-m1sup) | 78150.489 (Hole 1 alone), outer row no count | MM-m1sup same | right |
| Seed fails instead (its face name broken: MM-, M-, L-, C-, LL-, ML-, LM-, CM-, RPxy-seedfail) | 78209.394 / 78809.394, every repeat "(failed)" | MM-, RPxy- same | right |
| Rolled-back seed | not run (Roll Back is a view state, not saved; time) | | |

Volumes with everything on, as a check of the files: MM/LM/CM-on 77973.774 (4 holes), ML/LL-on
78091.584, Y-on and F70n-on 78091.584, RP-/RPxy-on 78091.584: the same on the candidate and, for
those run there, on v0.34.

v0.34 has none of it. `main-bin-5cf94c13` has MM, ML, CM wrong as the candidate (78150.489) and
LL, LM "(failed)" for Mirror 2 at 78209.394.

The changelog's first "Found before the tag" line ("A Hole suppressed under a Mirror of a Mirror
is still cut by the second Mirror ... 78150.489 ... for 78209.394") is **untrue in two ways**:
what is cut is not the suppressed Hole but an image of the feature under it (Hole 2), and it is
not limited to a Mirror of a Mirror (a single Mirror on a reference plane does it). Its
workaround ("Delete the Hole, or suppress the Mirrors too") does give the right body.

### 2. Record, CONFIRMED, small: the changelog's v0.34.1 entry says the Right-plane bullet twice

`CHANGELOG.md` lines 33 and 51 at fbd91829: "A part drawn on the Right plane is measured true
..." appears twice in "The digits a body can bear" (the second adds "at the one place every
kind of solid is placed"). Cosmetic. And the first "Found before the tag" line is untrue of the
build as said under finding 1.

No other finding. Everything below held.

## Part 1: where the last three meet

- **The status after a command** (`probes/p1trim2.py`; a document holding the short-cut part
  `partial-author` "Linear Pattern 1 (3 of 4 cut)", hidden so the sketch field is the 200 mm one;
  Sketch Front, Rectangle, Circle Ø24 at (48,0)): Trim → "Trimmed Circle 1 between Line 2 and
  Line 2. Every relation and dimension stays. Click the next piece to trim."; Undo → "Undo Trim.
  Selected Sketch 1. Click a piece to trim."; Redo → "Redo Trim. ..."; the second Trim → "Trimmed
  Line 2 between Arc 1 and Arc 1. Removed Point on: Point 9, Line 2 (...)"; Delete while Trim is
  armed with nothing picked → "Trim ended. Pick an outline curve, point, dimension or relation to
  delete"; Finish → "Sketch 1: 1 closed outline. Extrude makes a body from it". No receipt lost
  or cut in the status text (the window's width cut-off is a known problem), and no build notice
  followed any of them. Not run: Delete of a curve with a selection (my click did not select
  one), a Finish whose sketch a Hole stands on, a failed Fillet below.
- **Trim and a part that stands on the sketch** (Holes on the circles, a pattern, a Fillet at an
  Extrude's foot): **not run** (time; went to part 3b).
- **A file with everything new**: not built as one file. Pieces, by saved files: version 45
  (`review-y-replay-work/parts/v45-tangent-at`), version 44 (`review-u-replay-work/parts/rf-lever-v44`)
  and a holes6 file with a Linear Pattern over a pocket (`cpw-save-1`): this build opens each,
  Save gives the source's bytes, a second Save the same. 5cf94c13 refuses v45 in words ("This document was saved
  by a newer version of Solid ...") and opens v44; v0.34 refuses both in words.
  Every file under `tools/gate/parts` (17) and `samples/` (4) opened and saved by this build:
  the 17 and samples/bracket give their own bytes; samples flange, handle-and-funnel and plate
  (version 9) are written as version 10, byte for byte what v0.34 writes. Not run: a Circular
  Pattern with a chosen axis and a Hole row with a copy left out, saved, opened by 5cf94c13 and v0.34.
- **Delete where a Hole row counts** (`probes/p1del.py`): partial-author (40×20×30, Ø6 through at
  x = −10, 2, 14, 26; hand: 24000 − fillet 25.752 = 23974.248; one hole π·9·20 = 565.487):
  Delete Hole 1 → "Delete 2" → "Deleted 2 rows: Hole 1 and Linear Pattern 1", 23974.248 ✓; Delete
  the pattern → no question, "Removed Linear Pattern 1", 23408.761 ✓ (one hole); Undo gives
  22277.788 and "(3 of 4 cut)" back. cpw (80×20×40 block, 10×8×10 pocket, Ø4×5 seed, copy in
  the pocket left out): Delete Pocket or Pocket tool → "Delete 2" → "Deleted 2 rows: Pocket and
  Pocket tool. Row 5: 2 of 2 holes cut", 63874.336 (= 64000 − 2·π·4·5 ✓); Delete Hole 3 →
  "Delete 2" → 63200 ✓; Delete Row 5 → 63137.168 ✓. Each question offered only "Delete N" and
  Cancel; Cancel not pressed through to a save in this probe.

## Part 2: the losses of work that held a tag (by saved file, candidate)

- Circular Pattern pressed on the enclosure's Hole 2, the axis question left by Escape, by
  Measure, by a tree row, by Undo, then Delete (answering Cancel where asked) and Save: no
  pattern row in any saved file; Delete removed what was selected before the tool (Hole 2) or,
  after the row press, asked "Delete 21" for Extrude 1 (cancelled). **Held.**
- Plane, Shift-click at the view's centre, Escape, Delete: nothing deleted (the file keeps every
  row). But the Shift-click there cancelled Plane ("Nothing selected. Plane cancelled"; it
  probably hit empty space in the open shell), so this did not replay the case of a face picked
  first. **Not a valid replay**; Cancel Plane: the run stopped (my probe waited on a step and I
  stopped it), no result.
- Not run (time): the Boolean tool face then Delete (review N, 1); Revolve / Revolve Cut with an
  unused sketch; Use Pick; Edges open on one Fillet with another row pressed; a recent file
  opened while a tool waits; "Delete ... only" on the designer's plate; a size typed during a
  rebuild then Save and reopen.

## Part 3: the wrong parts and numbers that held a tag (candidate, saved parts from the reviews)

| Part | Hand figure | Candidate | Row |
| --- | --- | --- | --- |
| N6 terrace-command (sketch-point drill onto higher stock) | 47796.602 | 47796.602 | "(1 of 2 cut)", copy 2 left out by name |
| N2 seat-command (counterbore past the edge) | 17742.389 | 17742.389 | "(2 of 3 cut)", copy 3's seat not whole |
| N9 placed-step 1000000 / 0 (pad 0.0002 high) | copy left out at both | left out at both | "(1 of 2 cut)" both |
| N3 tolerance-commands-50 (bore 1e-5 apart) | 82146018.4 with the copy left out (82146017.4 if cut) | 82146018.4 | copy 2 "closer than two bores can be told apart: it is left out" (the ruling) |
| N1 multi-ui (count) | 22743.363, five bores | 22743.363 | "(5 of 6 cut)", copy 3 point 2 off the part: counts bores |
| R chain-Lin-Mir-quick-1 (Mirror of a Linear Pattern) | 62682.333 (review R5's settled figure) | 62682.333 | "Mirror 1 (10 of 12 cut)" |

All held.

## Part 4: three new parts

**Not run** (time went to scoping finding 1 and bisecting it). No STEP round trip run.

## Part 5

The changelog duplicate (finding 2). `main-bin/solid` is not the v0.34 tag build (above).

## My mistakes, said plainly

- After the bisect I checked fbd91829 out again but did not rebuild before three runs (01:21
  to 01:35): a first Trim probe, a first round trip and a first open of the new files ran on the
  kernel2 build (b9f1f85e). I saw it ("reads up to version 42"), rebuilt, copied the candidate to
  `reviewAB/bin-head/`, re-ran all three and the 3b cases on it; only the re-runs are reported.
  The 3b runs at 01:05 to 01:17 were on fbd91829 builds (built 01:03 and 01:13).
- In that wrong-build run, the v45 file did not open, and my probe then pressed Save on the
  Untitled document ("Save cancelled": nothing written that I can find). That breaks the brief's
  rule; the probe now saves only a document that opened with a path.
- Twice I stopped a stuck probe of mine with TaskStop (01:29, 01:48); that ended the hidden app
  it had started (one of mine, on a copy) without `solid-remote quit`. No other app was touched.

## Counts

3b: 37 cases on the candidate, 13 on my v0.34 build, 8 on main-bin, 6 on 5cf94c13, 2 on each of
four bisect builds. Round trip: 21 files. Part 3: 7 parts. Part 1: 1 Trim session, 8 deletes.
Part 2: 4 exits of Circular Pattern, 1 of Plane (not valid). No test suite or demo run (the
release check's job). Worktree clean at the end (`git status --short` empty, detached at fbd91829,
built). Probes in `reviewAB/probes/`, parts in `reviewAB/parts/` (3b in `parts/v2/`), logs in
`reviewAB/runs/`.

Ended Sun Dec  6 01:49:41 PST 2026.

# Second hour

Started 01:51, ended 02:01. Every run on `reviewAB/bin-head/solid`, byte-identical to
the worktree's build of fbd91829 (`cmp`), and every probe log starts with `# head fbd91829` and
`# binary ...`. The driver (`probes/w.py`) now refuses to Save unless the window's title is the
file's own name, and on a stuck wait it ends the app with `solid-remote N quit` before it stops.
No app was ended any other way this hour, no Save was pressed on a document without a path, and
no checkout was made.

**Second hour: nothing new that holds.** Two small findings, both about wording:

- **S1. Wrong behaviour, cosmetic, CONFIRMED (Trim, trim2's own; v0.34 not compared, its Trim is
  another).** When the trimmed circle's two crossings both lie where two overlapping lines meet
  (a drawn line snapped onto the projected part edge), the receipt repeats itself: "Trimmed
  Circle 1 between Line 2 and Line 3 and Line 2 and Line 3. Its new end where Line 2 and Line 3
  meet is held on Line 2 only. Its new end where Line 2 and Line 3 meet is held on Line 2 only."
  What it says is true of the file (both new ends `point_on` curve id 3 = Line 2); the two ends
  are not told apart. Steps: `probes/p1trimpart.py` on review N's `terrace-command.solid`; file
  `parts/p1tp-after.solid`.
- **S2. Cosmetic, CONFIRMED, not compared with the older builds.** One left-out copy gets two
  reasons on two rebuilds with nothing about it changed: after a Circle is added to Sketch 1,
  "Copy 2 begins inside the part, under a face higher than the seed's"; after the next Line,
  "... under the top of Box 1 along its axis". Both are true.

## Part 2, the losses of work (candidate; saved file before and after each)

- **A Boolean's tool face, then Delete** (review N's `cutter-ui.solid`, Top, Fit, a click in the
  middle of the pocket floor): status "Selected the face of Cut pocket (the top of Cutter)",
  Name field "Cut pocket"; Delete asks "answer Delete 3 or Cancel"; Cancel; the file keeps every row. **Held.**
- **Plane, a face Shift-picked first, then Escape / Cancel Plane, then Delete** (same part, same
  click): "Picked: the top of Cutter. Shift-click a parallel face ..." (frames
  `runs/p2p-*-picked.png`); after either exit "Plane cancelled"; Delete "Select something to
  delete"; nothing gone from the file. **Held** (both).
- **Revolve and Revolve Cut, unused Sketch 1 picked in the tool, left by Escape, by Extrude, by
  Undo, then Delete** (six runs): each "Picked: Sketch 1. ... needs an axis", then "... cancelled",
  Delete "Select something to delete", the file keeps Sketch 1 and Box 1. **Held.** (With the sketch
  selected before Revolve, Escape gives it back selected and Delete removes it with "Deleted
  Sketch 1", which is the selection-restore rule.)
- **Edges open on Fillet 1, another row (Hole 2) pressed, Delete** (enclosure): "Selected Hole 2.
  Fillet 1 kept its edges. Edges cancelled"; Delete "Removed Hole 2"; only Hole 2 is gone from
  the file. **Held.** Not run: another part's heading with Shift+Delete (the file has one part).
- **"Delete Union 1 only" on the designer's plate** (`by-hand-8/parts/plate.solid`, 62517.531): the
  question offers Delete 6, Delete Union 1 only and Cancel; only: "Removed Union 1 with its tool
  Extrude 2, Sketch 2 ... Rib 1 and 3 other features failed. Showing Fillet 1"; Rib 1, Hole 1,
  Sketch 4, Chamfer 1 failed; the file loses exactly Union 1, Extrude 2 and Sketch 2. Volume
  **56640**: by hand the 120 × 60 × 8 plate 57600, less the slot (14 × 6 + π·3²)·8 = 898.195, less
  four R3 vertical corner fillets 4·(9 − 9π/4)·8 = 61.805: 56640.000. Reopened: the same. **Held.**
  (The changelog's 35,280 is review AA's resized plate, not this file.) Not run: the repair
  after it (Edit Sketch 4, Release Reference).
- **A size typed while the part rebuilds** (designer's clamp, 42349.6): Extrude 1 depth 36 → 37
  Return, and 39 Return while the window was still building (seen busy both times): settles at
  "Depth 39 mm", the file holds height 39, 46669.6 (= 42349.6 + 3·(50·30 − 2·30) = + 4320, the
  slit 2 mm through 30), the same on reopen. **Held.**
- Not run: a recent file opened while a tool waits; Use Pick on a sketch.

## Part 4, new parts (built as files, not in the window: no time to draw them)

- **Flange** (`parts/p4/flange.src.solid`): disc r 50 × 10, a 20 × 20 notch through at x = −35, a
  Ø8 through Hole at (35, 0) on the top, a Circular Pattern of 6 about Y (the chosen axis).
  Hand: π·50²·10 − 20·20·10 − 5·π·4²·10 = 78539.816 − 4000 − 2513.274 = **72026.542**; window
  72026.542, "Bolt circle (5 of 6 cut)", the 180° copy "lands in the opening bounded by the back
  of Notch tool". The notch deleted ("Delete 2": "Deleted 2 rows: Notch and Notch tool. Bolt
  circle: 6 of 6 holes cut"): hand 78539.816 − 6·502.655 = **75523.887**; window 75523.887.
- **Plate** (`parts/p4/plate.src.solid`): 100 × 10 × 60, a 20 × 4 × 40 pocket in the middle, a Ø4
  through counterbore Ø8 × 2 at (−40, −15), Linear Pattern Z 30 × 2, Mirror across YZ. Hand:
  60000 − 3200 − 4·(π·2²·10 + π·(4² − 2²)·2) = 60000 − 3200 − 804.248 = **55995.752**; window
  55995.752, "Linear Pattern 1 (2 of 2 cut)", "Mirror 1 (4 of 4 cut)". (My first file ran the
  pocket across the whole plate, which splits the top face; the Hole then failed with "the top
  of Plate has split ... Press Use Pick", which is right for a file that names the whole face.)
- **STEP** (`solid --export-step`, each "Exported 1 body"), each read back hidden: flange
  72026.542, flange without the notch 75523.887, plate 55995.752. All equal.
- **Lever, not run** (two bosses with a trimmed web and Fillets at their feet; time).

## Part 1, what was not run in the first hour

- **Trim on the sketch a Hole and a pattern stand on** (terrace-command: Hole 1 at Sketch 1's
  point, Linear Pattern "(1 of 2 cut)", 47796.602): Edit Sketch, Circle Ø40, Line (it snapped to
  the part's edge), Trim the circle: the receipt S1; Finish: "Sketch 1 has no closed outline to
  extrude" (the arc's ends lie inside Line 3, which is not cut there: Line 3's tails would need
  their own Trim); the Hole and the pattern stand, rows and volume unchanged (47796.602); Undo
  "Undo Trim", Redo "Redo Trim", each with the pattern's notice after the receipt. **Undo does
  not give the bytes before**: after every Undo the file differs only in the sketch's id counters
  (`next_ids` and a new `next_outline_id`). v0.34 does the same (`probes/undoids.py`: "Undo
  bytes = before: False" on both), so it is older than this release, and no row or number differs.
- **One file with a Circular Pattern on a chosen axis and a Hole row with a copy left out**
  (the flange, saved by the candidate as version 14): `main-bin-5cf94c13` opens it as the same
  body (72026.542, "5 of 6 copies cut"); v0.34 opens it with "Bolt circle failed. Hole copy 4
  does not land on the part ..." and 74037.162 (the seed alone). That is a different body, but
  v0.34 says so and marks the row failed. Not built: a file that also holds a Tangent at a point
  (version 45; both older builds refuse a version-45 file in words, first hour).

## Counts, second hour

Part 2: 13 runs. Part 4: 2 parts, 3 bodies, 3 STEP exports read back. Part 1: 2 Trim runs, 1
cross-build open. Undo-bytes check on 2 builds. Not run: the lever; a recent file while a tool
waits; Use Pick; the plate's repair; Shift+Delete on another part's heading; a file holding
everything new at once.
