Not clean: held by one wrong number. A filleted block built from triangles is written as "25000" for a true 23,702: the facets' estimate adds 855 mm3 that is not there, and the bound written with it does not contain the truth. `main` does the same. This branch's new tenth-of-the-correction rule applies to this case and narrows the bound fourfold, so it vouches for more digits of a wrong figure.

The Right-plane change itself moved nothing that I compared: same places, same lasting names, same bytes. The table holds the measure but not the place: with the body flipped by a wrong half turn it still passes 10 of 12 Right cells.

# Review L: digits4 (commit 8ce7ca33)

- **Clock:** start 01:23:20 PST; the end is in the last line.
- **Worktree:** /Users/edwardtan/git/solid-new/.worktrees/v018, clean at the end. Nothing under `vendor/` was touched.
- **Building `main` beside the branch:** `main` (a95b9ac7) was extracted with `git archive` into `main-src/` in my scratch folder and built into its own `main-target/`. The platform is linked in read-only through a symlink there.
- **Probes**, in `probes-digits/`:
  - `l_right.rs`: 14 Right-plane solids built from an L that no flip maps onto itself.
  - `l_moved.rs`: saved parts digested on both builds.
  - `l_facets.rs`: bodies built from triangles against their closed forms.
  - `mutate.py`, and every log.

## Has anything moved?

Main against branch, measured on built bodies:

- **My 14 Right-plane cells** (`l_right.rs`): the L extruded up, down, both ways and drafted; placed and turned; mirrored (kept and not); patterned; revolved; lofted; cut by a slot; filleted.
  - Every bounding box and every edge (its length and its middle, to 1e-6) is the same.
  - What differs moves toward the exact figure:
    - the slot's arcs read 4.712387 on `main` and 4.712389 on the branch, which is 1.5π;
    - the slotted L's area changes by 1e-5;
    - the filleted L's volume changes by 7e-6 (4,227.627227 to 4,227.627234). It is written 4227.627 either way.
  - Two cells built nothing on either side because my pick points missed: the Hole and the Chamfer. Not run.
- **The author's 36 cells** (`plane_frames.rs`, run on both): every box is the same. Only the 7 Right cells' areas and STEP read-backs differ, all now at their closed forms.
- **Saved parts:** 22 files with a Right-plane feature were compared:
  - `tools/gate/parts`: bracket, bracket-session8, the three covers, enclosure, pb2, the four pillows;
  - by-hand 4: bracket;
  - by-hand 5: knob, cap, channel;
  - by-hand 6: clevis, hub;
  - by-hand 7: bracket;
  - by-hand 8: bracket, sheave;
  - samples: flange, handle-and-funnel.

  In every one:
  - Save writes the same bytes as the file opened.
  - The face names and edge names are the same set.
  - Every named edge has its middle at the same place (to 1e-4).
  - The bounds are the same, and the failed and waiting rows of the history are the same.
  - The only number that changes is the brackets' volume: 96,115.920923 to 96,115.920555.

  **Not run:** the other 42 of the 64 such files. I stopped the full list at load average 45 on 18 cores. They are listed in `probes-digits/list.txt`; the 22 that were run are in `list2.txt` and the first runs' logs.

## The table

- **It is real.** Its bodies are built by the engine, its closed forms are written out independently of the code, and its STEP files are written and read back by the independent Python reader.
- **The turn taken out of `placed()`:** 7 Right cells fail, as the author says (the three Extrudes, the Loft and the kept Mirror by area; the Cut and the Hole by the STEP read-back).
- **A wrong turn put in** (a half turn about x where it should be about y):
  - Only 2 cells fail: the Cut and the Hole, because the flipped plate misses its tool.
  - The other 10 Right cells pass with the body flipped. For example, "an Extrude up on Yz" lands at y from −10 to −2 instead of 2 to 10.
  - The table prints each box but does not assert it.
  - My `l_right` digests show the flip in every cell. Asserting the box would hold the place.

## "Any other scale is refused; none is made today"

I found none.

- `placed()` is the only kernel placement with a scale.
- The only non-unit scale comes from `kernel_frame_scale` (Right only), and it is a half turn.
- Pattern copies pass a scale of 1, and the Mirror goes through its own operation.
- STEP import has no path that scales, and the model has no Scale feature.
- The refusal branch cannot be reached today. By reading, it returns `unsupported`, so the build would fall back to an approximate body with the words "a placement scaled by …, which the exact kernel does not measure true". Not run.

## The gates

- **`tools/gate/volumes.sh`:** "39 bodies compared, 0 not compared, all as recorded" (321 s of CPU).
- **Demos v0.10, v0.20, v0.27 and v0.34 by `tools/gate/demos.sh`:** "demos: 4 passed, 0 did not".

## The digits

- **The bracket:**
  - The kernel gives 96,115.920555 (±2.8e-5).
  - Its own STEP file, read by the independent reader, gives 96,115.920554.
  - At every step the two routes agree: 98,704; 98,654; 97,285.522240; 95,984.584230.
  - The window writes 96115.921.
- **My own closed form**, worked from the file's geometry:
  - The L is 940 mm2. The bounds give its length as 100.
  - The gussets: the triangle has legs of 30; 58 of it lies inside the foot, so 392 × 6, and two of them.
  - The chamfer of 1 along the foot's outer edge: 0.5 × 100.
  - Four holes of 6.6 through 10.
  - The slot: (11 × 9 + π 4.5²) × 8.
  - The fillet: 9(1 − π/4) × 68. The gussets stand at |x| ≥ 34, so 68 is the length between them.
  - Total: **96,115.920554**, the author's figure.
- **Bodies built from triangles, truth against what the window writes:**

| Body | Truth inside the bound? | Written by the branch | Written by `main` |
|---|---|---|---|
| Cone (r 10, h 20) | yes | 2090 | 2090 |
| Frustum (10 / 4, h 20) | yes | 3267 | 3270 |
| Thin cone (r 1, h 50) | yes | 52 | 52 |
| Ball r 10 | yes | 4190 | 4200 |
| Ball r 0.7 | yes | 1.4367 | 1.44 |
| Ball r 500 | yes | 524,000,000 | 520,000,000 |
| Torus 20 / 5 | yes | 9900 | 9900 |
| Torus 10 / 9 | yes | 16000 | 16000 |
| Torus 50 / 1 | yes | 990 | 1000 |
| A turned ball | yes | 4190 | 4200 |
| Two mirrored balls | yes | 8380 | 8400 |
| **Filleted block, r 2** | **no** | 25000 (truth 23,701.69) | 25000 |
| **Filleted block, r 5** | **no** | 22700 (truth 22,235.99) | 23000 |

## The finding

**CONFIRMED. Wrong number. Also on `main`; narrowed by this branch.** Rule: `crates/engine/src/digits.rs`, `FacetSide::shortfall`, the new `FACET_SPREAD_EVEN`.

| | Box 40 × 20 × 30, every edge filleted, r 2 | The same, r 5 |
|---|---|---|
| Truth (rounded block) | 23,701.69 | 22,235.99 |
| The triangles themselves hold | 23,700.92 | 22,231.60 |
| The estimate of the facets' shortfall adds | +855 | +495 |
| Value and bound, branch | 24,555.84 ± 85 | 22,726.32 ± 49 |
| Value and bound, `main` | the same value, ± 342 | the same value, ± 198 |
| Written, branch | 25000 | 22700 |
| Written, `main` | 25000 | 23000 |

- The added estimate exceeds even the unrounded box (24,000), and the truth lies outside the bound on both builds.
- The new "cut evenly" rule applies here and cuts the bound by four.
- In the window this is reached only when a fillet falls back to triangles (an approximate or mesh-only body).

## Not run

- The 42 remaining saved files with a Right-plane feature.
- A Rib on a Right-plane body, and a sketch on a face of a Right-plane body, by themselves. The saved parts include faces of Right-plane bodies in their history, but I did not build either case on its own.
- The window's words when `placed()` refuses (unreachable; read from the code only).
- The Hole and Chamfer cells of `l_right` (my pick points missed).

Clock: start 01:23:20 PST, end 01:44:10 PST.
