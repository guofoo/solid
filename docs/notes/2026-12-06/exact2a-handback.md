# `exact2a`: `exact2`'s repair without its filter, merged with `main`: hand-back at `798c311f` (received 04:08)

On N-126 (the repair merges apart from its filter) and `exact2-filter-answers.md`.

## The hand-back, as received

exact2a, head 798c311f. Can this be merged: Yes. It holds be062280, then 45e95bb1 (the merge of main at e8ed997d), then 798c311f (two fixes the merge needed). exact2 is untouched at 0059c7b8.

**Conflicts in the merge (45e95bb1)**
- `solver.rs`: main's `Rows` (one relation can give several rows) met my `build_merged`. `build_merged` now returns `Rows`, and settle's two `verify_pose` calls take `&rows`. No test of either side was dropped or loosened.
- `volumes.txt`: main's lines are kept. The 7 lines that change are the ones review Z already listed: cap, flange, knob ×2, pillow ×2, pillow-h60. cover-fresh-hole-timeout is holes6's line, and `volumes.sh` confirms it on this head.
- `opens_as_main`: main's records are kept as they were. The lines this branch changes are listed in `exact2-corpus.tsv`:
  - 247 lines in 84 of the 537 files: 153 points, 19 radii, 75 saves;
  - the largest move is 1.98e-7 mm (pillow-h60 point 7);
  - no cell moves (`exact2-cells.tsv` is empty).

  The test accepts only listed lines, each moving by at most 1e-6 or changing only the save's bytes. Taking one line off the list makes it fail.

**Two failures after the merge, fixed in 798c311f**
- trim2's `holds_table`, the Arc+Arc cell with a typed diameter: the saved edit moved by 3e-12 when reopened. A floor reached with the edit's holds kept still never checks rows among held points. An edit now settles once more without its holds. Without this change the cell fails.
- `sketch_file_roundtrip`: main's 12 cells under `opens-as-main/` were written by main. They are now treated as old files and held to their own text within 1e-6.

**Runs on 798c311f**
- build: 0 warnings
- engine: 448/0
- model: 800/0/4
- model with SOLID_SKETCH_COMPARE=1: 800/0/4
- app: 933/0/4
- volumes: 39, all as recorded
- demos: 34/0

**Filtered sentences:** no test on exact2a expects one. `dimensions.rs` and `fully-fixed-edits.tsv` are main's.

**The link** (a copy, opened by a model-level probe rather than the window):
- Fillet 1 at 2 mm builds exact at 58287.470977 mm³. The hand figure is 58287.464, 0.007 apart. With the chamfer: 58176.468037.
- Boss centre to web-end centre is 9.04e-11 mm as stored. On my head it opens 0 apart, with no notes and nothing marked changed.
- Main was not run on this file.

**F3 question** (sending large sketches' relations and Trims to the worker): about 150 lines across `dimensions.rs`, `sketch_ui.rs` and `dimension_edit.rs`, plus tests. The window shows "Solving sketch" with input held, as for dimension edits. Nothing of it is built.

**Left:** the filter round on exact2.

## The architect's reading

- **What is new since review Z read this repair** (at `5d48141f` / `8899bf6a`): the three
  commits that answer its findings 1, 3 and 4; the merge of `main` (`trim2`, `delete4`,
  `holes6`), with a conflict of substance in the solver (`Rows`); and `798c311f`, which
  is a change to the **program** made after the merge (an edit settles once more without
  its holds) and a change to one of `trim2`'s test expectations (12 cells written by
  `main`, held to their bytes there, are now held to their own text within 1e-6).
- **Three things for the reviewer:**
  1. *The second settle costs solves.* Relations and Trims are still solved on the UI
     thread (ruling F3 is not built). What an edit costs in solver work on the channel's
     291-row sketch, on `main` and on this head, for a relation added, a size typed, a
     Trim and one tick of a drag: counts, not seconds.
  2. *A test of `trim2`'s was loosened*, with a reason (a file `main` wrote is an old file
     to this branch, and old files are held within 1e-6): is it only those 12 cells, and
     how far does each move?
  3. *The link's R2 fillet*: by-hand 10 had it refused on the candidate; here it builds
     exact at 58287.470977 against a hand figure 58287.464. A difference of 0.007 mm3 in
     a body that says exact is either a hand figure rounded too soon or a wrong number:
     the reviewer works the hand figure again and says which, and what the window
     writes.
- The seven volume lines move in the ninth significant digit and later (cap, flange, the
  knobs, the pillows), and the pillows hold 74 edges for 76 (`../2026-12-05/exact2-pillow-edges-*.txt`:
  read by me at the first hand-back): the reviewer says for each whether the new figure
  is the nearer to its hand figure.
- It is for v0.34.2 and merges after the tag.
