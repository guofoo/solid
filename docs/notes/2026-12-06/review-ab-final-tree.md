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
