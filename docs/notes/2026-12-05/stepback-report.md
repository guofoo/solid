# stepback: does a STEP file Solid writes read back as the body it was written from?

Read-only diagnosis on `main` at 4135a615 (worktree `.worktrees/v016`, detached; built
`solid` and `solid-remote` there, 16:37 to 16:38). Experiments in a `git archive` copy
(`copy/`, its own target `target/`). No product file edited, nothing committed.
Started 16:37:42 PST (`date`). Folder: /private/tmp/claude-501/s/283008210176/scratchpad/stepback

## 1. The 901 mm3: the reviewer's probe, not the writer or the reader

- The part: `tools/gate/parts/enclosure.solid` (the reviewer's `rf/enclosure.solid` is
  byte-identical, `cmp`). Exported by the command line, `solid --export-step enc.step enc.solid`
  (exit 0, "Exported 1 body"); the DATA section equals the reviewer's file except for the
  solid's and product's name (the file name).
- The reviewer's figure reproduces: their probe (`reviewU/copy/crates/model/tests/review_u3.rs`)
  built "the part's last row that is not a sketch" in file order, **row 24, Cut 3**, and set it
  beside the STEP. Cut 3 is **not the part**: the history is one chain,
  Union 1 #7 → Hole 2 #18 → Hole 1 #8 → Mirror 1 #9 → Mirror 2 #10 → **Cut 3 #24** → Cut 1 #13
  → Cut 2 #16 → **Chamfer 1 #17** (Cut 3 was inserted mid-history; its row is stored last).
  The document's one root, the body the window shows, the volume table records and Export
  writes, is Chamfer 1 #17.
- Every body row built by the display worker to its final answer (`stepback-rust-fromjson.tsv`):

  | row | volume mm3 | removed from the row before |
  |---|---|---|
  | Cut 3 #24 (not a root) | 78,875.076652 | |
  | Cut 1 #13 | 78,425.076652 | 450.000000 |
  | Cut 2 #16 | 78,177.576652 | 247.500000 |
  | Chamfer 1 #17 (the root) | 77,973.774294 | 203.802358 |

  78,875.076652 − 77,973.774294 = **901.302358**: exactly what Cut 1, Cut 2 and Chamfer 1
  remove after Cut 3. The volume table (`tools/gate/volumes.txt`) has enclosure Chamfer 1 #17
  at 77,973.774294 mm3, 53,416.5000 mm2, 73 faces.
- 77,973.774293 is the volume of an **exact** body: `Document::from_step` → display worker,
  final answer, `exact` (no "about"). In the window (the app started on a copy of the STEP
  file, hidden, by the command line): see "In the window" below.

## 2. Writer or reader: the file is the body, face for face

Measured with the repository's independent oracle, `crates/engine/tests/step_readback/check.py`
(Python; integrates the file's trimmed faces by Green's theorem; shares no code with the
writer or the reader), and a wrapper of it for face-by-face figures (`probes/faces.py`,
`enclosure-file-faces.tsv`):

| | faces | curved faces | area mm2 | volume mm3 |
|---|---|---|---|---|
| body Chamfer 1 #17 (display worker) | 73 | 21 | 53,416.5000 | 77,973.774294 |
| the file (oracle) | 73 (52 plane, 17 cylinder, 4 cone), 181 topological edges | 21 | 53,416.500037 | 77,973.774293 |
| read back (`from_step`, display worker) | 73 | 21 | 53,416.5000 | 77,973.774293 |
| Cut 3 #24, for comparison | 40 | | 53,568.3668 | 78,875.076652 |

Face areas, sorted, body against file: all 73 equal to the 6 decimals printed (largest
difference 0.000000); the 21 curved faces 12.217928 ×4, 47.123890, 94.247780 ×4,
174.358392 ×4, 367.566340 ×4, 753.982237 ×4 on both sides. The body's and the read-back's
sharp edges: 148 and 148. No face accounts for any of the 901: there is no difference to
account for. Closed-form volume of the whole enclosure: not derived (see Not run); the
chain's clean differences (450, 247.5) and the face-for-face agreement stand in for it.

## 3. Every part

Every part of `tools/gate/parts` (17), `samples` (4) and `app/tests/data/exchange-coupon.solid`
(with the four samples, the five exchange samples of `demos/v0.27.sh`): 22 files, exported by the
command line (`probes/export_all.sh`; `exports/exports.tsv`), then a second-generation file
exported from the first (the demo's route). Body: each visible body root opened with
`Document::open` and built by the display worker to its final answer. File: the oracle.
Read back: `Document::from_step` of the written file, each item built by the display worker to
its final answer (`probes`, test `copy/crates/model/tests/stepback.rs`; rows in
`stepback-rust-open.tsv`; the run with `from_json` gave the same body figures,
`stepback-rust-fromjson.tsv`).

| part | body (worker, final) | file (oracle) | read back (worker, final) | read-back − body | 2nd gen file − 1st | faces body/file/back | export |
|---|---|---|---|---|---|---|---|
| coupon-exchange-coupon | 89970.099768 | 89970.099899 | 89970.099756 (exact) | -0.000012 | +0.000000 | 30/30/30 | exit 0 |
| gate-bracket | 99074.203824 | 99074.203824 | 99074.203824 (exact) | +0.000000 | +0.000000 | 27/27/27 | exit 0 |
| gate-bracket-session8 | 96115.920555 | 96115.920554 | 96115.920554 (exact) | -0.000001 | +0.000000 | 24/24/24 | exit 0 |
| gate-cover | 90936.681206 | 90936.681205 | 90936.681206 (exact) | +0.000000 | +0.000000 | 59/59/59 | exit 0 |
| gate-cover-6x4 | 90936.681206 | 90936.681205 | 90936.681206 (exact) | +0.000000 | +0.000000 | 59/59/59 | exit 0 |
| gate-cover-v1 | 50774.977578 | 50774.977578 | 50774.977578 (exact) | +0.000000 | +0.000000 | 55/55/55 | exit 0 |
| gate-enclosure | 77973.774294 | 77973.774293 | 77973.774293 (exact) | -0.000001 | +0.000000 | 73/73/73 | exit 0 |
| gate-f1 | 61265.376788 | 61265.376788 | 61265.376788 (exact) | +0.000000 | +0.000000 | 14/14/14 | exit 0 |
| gate-f9 | 60000.000000 | 60000.000000 | 60000.000000 (exact) | +0.000000 | +0.000000 | 6/6/6 | exit 0 |
| gate-flange | 255840.376008 | 255840.376009 | 255840.376009 (exact) | +0.000001 | +0.000000 | 30/30/30 | exit 0 |
| gate-knob | 25564.710219 | 25564.710219 | 25564.710219 (exact) | +0.000000 | +0.000000 | 5/5/5 | exit 0 |
| gate-knob-revolve-approx | 25564.710219 | 25564.710219 | 25564.710219 (exact) | +0.000000 | +0.000000 | 5/5/5 | exit 0 |
| gate-knob2 | 22036.265483 | 22036.265983 | 22036.265612 (exact) | +0.000129 | +0.000000 | 32/32/32 | exit 0 |
| gate-pb2 | 248503.238908 | 248503.238953 | 248503.238908 (exact) | +0.000000 | +0.000000 | 34/34/34 | exit 0 |
| gate-pillow | 215555.397888 | 215555.398121 | 215555.397866 (exact) | -0.000022 | +0.000000 | 34/34/34 | exit 0 |
| gate-pillow-160-approx | 215555.397888 | 215555.398121 | 215555.397866 (exact) | -0.000022 | +0.000000 | 34/34/34 | exit 0 |
| gate-pillow-h60-approx | 222167.666318 | 222167.666318 | 222167.666318 (exact) | +0.000000 | +0.000000 | 33/33/33 | exit 0 |
| gate-pillow-v1 | 191555.397846 | 191555.397953 | 191555.397846 (exact) | +0.000000 | +0.000000 | 34/34/34 | exit 0 |
| sample-bracket | 116586.567629 | 116586.567630 | 116586.567630 (exact) | +0.000001 | +0.000000 | 19/19/19 | exit 0 |
| sample-flange | 77851.393468 | 77851.393461 | 77851.393454 (exact) | -0.000014 | +0.000000 | 20/20/20 | exit 0 |
| sample-handle-and-funnel | 5247.894568 | 5247.894568 | 5247.894568 (exact) | +0.000000 | +0.000000 | 3/3/3 | exit 0; not exact, left out: Sweep 1 #3 about (this sweep needs a straight path for an exact build); Loft 1 #6 about (a loft between a round and a straight-sided section uses triangles) |
| sample-plate | 39001.150324 | 39001.150324 | 39001.150324 (exact) | +0.000000 | +0.000000 | 18/13+5/13+5 | exit 0 |

- **None of 22 differs at the digits the window writes for the body** (written figure of body
  and of read-back, from `rounded_within(volume, volume_error)`: equal in all 23 solids; the
  step is 0.001 mm3 except knob2 1 mm3, pb2 and the pillows 0.01, sample flange 0.1). Largest
  read-back difference: knob2, +0.000129 mm3 (6e-9 relative). Face counts equal everywhere.
- The oracle sits up to 0.0005 mm3 from both (knob2, pillows; its 12-point quadrature on
  cylinders and the torus; the engine's own test trusts it to 1e-6 relative). It never
  disagrees by anything near a written digit.
- The second-generation file measures the same as the first in all 22 (and demo v0.27 already
  asserts its data is stable from the second to the third).
- Two things a designer sees that are right, not faults: `samples/plate.solid`'s Union 1 is two
  disjoint regions and is written, and read back, as two solids (37,021.947 + 1,979.203 =
  39,001.150); handle-and-funnel's Sweep and Loft are approximate and are left out with words.
- Tests that claim the round trip, and what they compare: `crates/engine/tests/step.rs`
  (`check`: built primitives, booleans, sweeps; the writer's volume and area against the
  reader's within 1e-6 relative, and against the oracle through `--trace`);
  `crates/model/tests/step_round.rs` (one part, the tour's plate; volume and area to the
  window's digits); `clamp_digits.rs`, `bracket_digits.rs`, `digits.rs`, `imported_step.rs`
  (named parts); `demos/v0.27.sh` (the five samples' second-generation file against volumes
  typed into the demo). **No test runs every part of `tools/gate/parts` through export and
  read-back**, and **the export's own read-back check compares no volume** (section 5).

## 4. The lever's export that exits 1

Part: the reviewer's `rf/lever-firstround.solid` (version 41), copied.
`solid --export-step lever-firstround.step lever-firstround.solid`: exit 1, and

> No exact bodies to export. Left out Fillet 1: it would not read back from STEP (Solid 1
> 'lever-firstround' was left out: tessellating face 10: 128 of 255 boundary edges did not
> survive triangulation). Nothing of it was written

Nothing is written: no file appears, and an existing file at the target (`lever-prev.step`,
holding "previous") is left as it was (checked).

What actually happened (`app/src/export/step.rs`, `add_root`; probe
`copy/crates/model/tests/stepback_lever.rs`, `lever-test.log`):
1. The full part fails: Fillet 1's pick "Extrude 1 edge (Arc 1 / top) is gone. The saved pick
   needs a replacement."
2. The export then falls back to the surviving part, Fillet 1 omitted: exact, 24,131.419894 mm3,
   9,054.4895 mm2, 18 faces (= Cut 1 #13).
3. That body is written, and its read-back check fails in the importer's tessellation.

So the words a designer reads blame Fillet 1 for not reading back; in fact the fillet failed
for its own reason (not said), and the part *without* it is what would not read back.

**Is the tessellation needed to write STEP?** No. The writer (`exact/step/topology.rs`) writes
the B-rep's faces, loops and curves; the modeling body it writes from had already been
tessellated for display without trouble. The failing tessellation is the importer's preview
mesh (`exact/import.rs:235`, `tess::tessellate`, error raised at
`vendor/csg_brep_model/src/tess.rs:585`), run only by the read-back check.

**The file is right; Solid's reader is what fails.** In the copy, the check skipped
(`STEPBACK_NOCHECK`, copy only), the file written (`x/lever-unchecked.step`) measures by the
oracle 24,131.419893 mm3, 9,054.489461 mm2, 18 faces, every edge used once each way (the
oracle asserts it), against the body's 24,131.419894 / 9,054.4895 / 18. Face 10 is `#406`, a
plane annulus (outer circle R10, inner circle R5, concentric, 235.619449 mm2 = 75π). The same
file with its coordinates rounded to 1e-8 mm (`x/lever-rounded.step`; oracle 24,131.419899)
is imported and re-exported by Solid with exit 0. The reader's tessellation is therefore
sensitive to coordinate noise of 1e-9 to 1e-11 mm (the annulus's points carry z =
1.746e-9 and x = 80.00000000002413), far inside the file's own 1e-5 mm tolerance. Not traced
to a line: whether the importer builds the face's loops differently from the modeled face, or
the tessellator mishandles the pair of single-vertex circles.

## 5. The changelog's sentence against the code

The sentence (v0.34.1): "Each solid an export writes is first read back as an import would
read it; one that would be refused is left out of the file, with the importer's words and the
face numbered as in the file."

The code: `crates/engine/src/exact/step.rs` 225–237, in `StepFile::add`. Each root is written
once more as a file of its own and passed to `import_step`; it is refused if the importer
returns an error or no body. It does not compare what was read back with what was written:
no volume, no area, no face count (the figures are at hand: `ImportedBody::volume()`,
`area()`, `face_count()`, against `mesh.volume`, `mesh.area`, `mesh.face_info`). `add` returns
the display mesh's volume and area, not the file's.

What the importer itself checks (`exact/import.rs` 168–200): the file's own enclosed volume
and area (its flux integral) against the body it builds from the file, within 1e-6 relative.
That catches a file that is not self-consistent; it does not catch a file that is a valid
closed solid of the wrong shape. **A wrong volume passes the check today** as long as the
wrong solid is closed. None of the 22 parts has one; the guard is missing, not exercised.

The sentence promises "read back as an import would read it", and the code does that; it
does not promise "reads back as the same part", and the code does not check that.

## In the window

The app started by the command line on a copy of the enclosure's exported STEP, hidden, with
its own data and lock folders (`probes/app_import.py`, modelled on demo v0.27; started and
quit by me, `pgrep` empty afterwards; the copy unchanged, `cmp`). Status: "Imported 1 body
from enclosure-copy.step". The body selected, after "checking exact geometry" had gone:
"140 x 40 x 70 mm, volume 77973.774 mm3", no "about". That is the part's own figure
(Chamfer 1 #17, 77,973.774294).

## What a designer can meet today

- An exported file that reads back as a different part: **not found** in any of 22 parts
  (23 solids), by Solid's reader or by the independent oracle.
- An import shown with a wrong volume and no mark: **not found**; the enclosure imports at
  77973.774 mm3, exact, the part's figure.
- What they can meet: an export refused outright (the first-round lever: exit 1, nothing
  written) for a file that is in fact right, because Solid's own reader cannot tessellate a
  plane annulus whose coordinates carry 1e-9 mm of noise; and words that blame the wrong
  thing ("Left out Fillet 1: it would not read back", when Fillet 1 had failed on a lost pick
  and it is the part without it that would not read back). In the window the same path gives
  the same words (not exercised there; see Not run).
- And a hole that nobody has fallen into yet: the export's check would pass a file that
  reads back as a different closed solid.

## The smallest sound repair, and where

1. **The 901: no repair.** Finding 7's second half is the probe's: it built "the last row that
   is not a sketch" in file order (Cut 3 #24, inserted mid-history) instead of the document's
   root. A probe that compares a part with its STEP takes `doc.roots()` filtered by `visible`
   and `is_body()`, as Export does.
2. **Make the changelog's promise true where it is cheap** (engine, `StepFile::add`,
   `crates/engine/src/exact/step.rs` 229–237): after `import_step` succeeds, sum the read-back
   bodies' `volume()` and `area()` over the item's roots and compare with `mesh.volume` and
   `mesh.area` within `mesh.volume_error()` / `area_error()`, and the face counts with
   `mesh.face_info.len()`; refuse otherwise, saying both figures. Hold it by a table test
   built from the lists that define the class: every body root of `tools/gate/parts` and
   `samples`, exported, read back, against its row of `tools/gate/volumes.txt`, plus one case
   that fails with the check taken out (for instance a writer forced to drop a face's inner
   loop in a test-only path; or, simpler, the comparison function tested on two measured
   bodies).
3. **The lever's words** (app, `app/src/export/step.rs`, `add_root`/`encode_step`): when the
   full part failed and the surviving part is refused, say both: the feature's own failure,
   then that the part without it would not read back.
4. **The lever's refusal itself** belongs to the reader's tessellation of the imported face
   (importer face construction or `vendor/csg_brep_model/src/tess.rs`): a kernel-side repair,
   reviewed by the architect (N-085; N-109 prefers the kernel repair). Not traced to a line;
   `x/lever-unchecked.step` and `x/lever-rounded.step` are a ready pair for it (refused /
   accepted, the same part to 1e-8 mm).

## Not run, and why

- A closed-form volume of the whole enclosure: not derived (fillet, shell, holes, mirrors,
  chamfer); the chain's exact differences and the face-for-face agreement with the oracle stood
  in for it.
- Another CAD program reading the files: none is on this machine, and no installs.
- The lever's tessellation fault traced to a line (importer or kernel): not done; only shown to
  depend on sub-1e-8 mm coordinate noise.
- The window's Export STEP button and the window's words for the lever: not pressed (forbidden);
  the CLI goes through the same `encode_step`.
- Exports at a moved or rotated placement, and assemblies/multi-part documents: not in the
  parts list, not run.
- `tools/gate/volumes.sh` and the demos on this head: not run (the body figures came from my own
  display-worker builds, and match `volumes.txt` in every row compared).
- The other first-round levers of the reviewer (`lever-built`, `lever-v44`): not exported; their
  fillets fail on `main` (review U's log) and they would go the same fallback route.

## Runs

All one after another: build 16:37–16:38; exports and oracle 16:39–16:44; probe test (from_json) to 16:52; probe test (Document::open, written digits) to 16:57; lever probe 16:57; window 16:57:50–16:57:52; oracle on the unchecked lever file (full check.py, which asserts every edge paired and the shell outward): exit 0. The only edit outside my own test files: the copy's `crates/engine/src/exact/step.rs`, the read-back loop gated by `STEPBACK_NOCHECK` (copy only). Worktree clean at 4135a615 (`git status` empty). Finished Sat Dec  5 16:59:13 PST 2026.
