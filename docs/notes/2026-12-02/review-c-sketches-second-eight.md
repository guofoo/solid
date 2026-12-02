# Review C: sketches and the document, second eight versions (2026-12-02, about 07:40 to 07:50)

By a Claude reviewer (Opus) who wrote none of the code, on `main` at `8f90a83` (through v0.30).
A Codex reviewer had started the same review and was stopped after five minutes by its
provider's content filter ("flagged for possible cybersecurity risk") while it was reading
source; the brief was handed to this reviewer unchanged. This file is the architect's record
of the reviewer's report, which was delivered as a message; the probe file is in the session's
temporary folder and may no longer exist.

**Summary:** five defects, three proven by a test. The worst: trimming a drawn line that
crosses a converted edge leaves a sketch that Save writes and Open refuses, and the part is
built from a distorted sketch with no warning.

## Findings, worst first

**F1. CONFIRMED (test). A file that will not open, and wrong sketch geometry with no message.
Where v0.22 meets v0.25.**
- Where: `crates/model/src/document/sketch/trim.rs:31`, `:46-62`, `:117-140`; the file check at
  `crates/model/src/file/sketch.rs:306-310`.
- Trim refuses to trim a converted edge, but splits any curve the trimmed one crosses,
  converted edges included. The converted edge keeps its id on the longest piece, but its
  stored first endpoint stays the old corner, which is no longer an end of that piece.
- Scenario: a sketch on the top of an 80 by 10 by 60 box; Convert the top edge (y = 30) as a
  drawing curve; a line from (-24, 15) to (-24, 45); Trim its upper part at (-24, 40). Trim
  reports success. `to_json` writes a file that `from_json` refuses ("item 2 has an invalid
  referenced curve or endpoint"). The engine pins the shorter piece of the converted edge to
  the whole edge (`engine/src/part_reference/solve.rs:211`): the drawn line's end jumps from
  (-24, 30) to the far corner (40, 30).
- From the code, not tested: `join_trim_endpoints` can merge a converted edge's endpoint id
  into another when a drawn curve's end sits on it.

**F2. CONFIRMED (test). A stale state shown. v0.22 with v0.25.1's cache.**
- Where: `crates/model/src/document/sketch/references.rs:379-428`, `replace_part_edge`.
- It clones the item with its cached inspection, changes points, curves and constraints, and
  never clears the cache; `release_part_edge` (`:312`) and `edit_on_part` (`:460`) do.
- After Replace Reference, `sketch_state` returns the old answer; the free and fixed colours,
  "fully constrained", "already implied", the "Point N is fully constrained" refusal and the
  drag start read it until the next sketch edit.

**F3. CONFIRMED (test). A wrong part from an ordinary entry. v0.30 with v0.23.**
- Where: `crates/model/src/document/extrusions.rs:263`.
- For a Cut the depth keeps its sign; for a Union the typed depth is used as it is. A joined
  boss of 10, Reverse Direction ticked (height -10), then 12 typed in Depth: the height
  becomes +12, the boss returns to the first side and the tick clears, without a word. The
  Union's panel shows "-10" where the Cut's shows the size.

**F4. CONFIRMED (from the code). v0.30 with v0.23.**
- The tick is "height below zero" (`app/src/main.rs:1937`); a new cut on a face is made with a
  height of -10 (`crates/model/src/document/extrusions.rs:46-50`). So every ordinary cut shows
  Reverse Direction already ticked, and unticking it sends the cut out of the material.

**F5. SUSPECTED. v0.25.**
- Where: `crates/model/src/document/sketch/copies/pattern.rs:85` (Sketch Ring) and `:36-38`
  (Sketch Row along a line).
- Ring copies are tied by an angle without a sign, min(θ, 360 − θ); a row along a line by
  Parallel and a length, which has no direction. Either could fold to the mirror side after a
  large edit of the seed.

## Checked and found sound

- The banded sketch solve against the general one: the whole model suite with
  `SOLID_SKETCH_COMPARE=1`, 28 test binaries, no mismatch.
- Early rejection of impossible holds: its slack is wider than the solver's tolerance.
- The origin and axes are kept out of pick geometry and refused as a drawing's endpoints.
- Duplicate remaps the copy's face names, Up to Face included.
- File versions 21 to 26 choose monotonically; 27 is refused with clear words.
- Tests that looked dropped in merges had been removed on one side's own branch.

## Architecture

- Solving still runs on the UI thread (a known problem).
- `app/src/dimensions.rs:584` calls `solid_engine::hold_external` itself; the meaning of the
  reverse flag is decided in `app/src/main.rs:1937`, not in the model.
- Trim and the copy tools name their undo step inside the candidate document of
  `edit_on_part`, so the recorded step has no name.
- No kernel type in `model`, `app` or `viewport`; no build that writes into the document.

## Suggested tests

1. Trim across a converted edge and across one that shares an endpoint with it: a refusal, or
   a document that reopens with an unchanged built pose.
2. Save checks its output: every edit of the model suite followed by `to_json` must reopen.
3. After `replace_part_edge`, `sketch_state` equals that of a freshly reopened copy.
4. Reverse Direction then a typed Depth on a Union, a Cut and a separate Extrude: the side
   is kept.
5. A new face cut shows Reverse Direction unticked; ticking and unticking rebuilds the same
   volume.
6. A ring of five and a row along a slanted line, then a large edit of the seed.
7. The model suite with `SOLID_SKETCH_COMPARE=1` at every gate.
8. After every merge, compare the `#[test]` names of both parents with the result.

## Not looked at

The Dimension tool's state across Finish Sketch, Undo and tool changes on the real window;
the geometry of Up to Face, Up to Next and Through All; Offset's collapse cases (read only);
real files of each version from 21 to 26.

## Where each finding went

| Finding | Went to | Result |
| --- | --- | --- |
| F1, F2, F5, undo names | The sketch engineer, branch `fixsketch` | Repaired; F5 confirmed for a row at 127° and repaired; a test that saves and reopens after every kind of sketch edit. In v0.30.3 |
| F3, F4 | The engineer of v0.30, branch `fixreverse` | Repaired: Depth is a size, Reverse Direction a side, a new cut starts with the switch off. In v0.30.2 |
| Suggestion 7 | The gate | The solver comparison runs at every release check |
