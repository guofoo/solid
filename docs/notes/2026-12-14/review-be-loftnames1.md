# Review BE of `loftnames1` (Codex, gpt-6.3-astra, session 01a274d3), 2026-12-14 05:52 to 07:03, on the trial merge `22d6405d`

Saved by the architect from the reviewer's last message and its report file, unchanged. Its probe tests, what they printed, its window scripts and the parts of the two findings are kept in `review-be-evidence/` (parts named `.solid.unchecked`).

## Last message

Not clean — redrawing another line silently moves a sketch and Fillet. Saving and reopening can put a finish on the opposite edge.

**Review BE · `22d6405d`**  
[Report and evidence](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftnames1/report.md)

### Two blocking findings

1. **Wrong side after editing.** Redrawing Line 1 between unchanged endpoints moved references to untouched Line 2 from +X to +Y. The Fillet volume changed from 3399.051252 to 3398.483631 mm³ without warning. The sketch extrusion remained 48 mm³ on the wrong plane. `exact/recipe.rs` rebuilds rectangles in a fixed order, while `exact/names.rs` indexes the original sketch order.
2. **Names lost on reopen.** `file/names.rs:300–326` treats new side names as old Loft names. On hidden windows, moving a Loft 10 mm before saving made the reopened Fillet and Chamfer switch edges. Their volumes stayed identical. The reader warned about using stored points.

### Replay and side probes

Both long thin Lofts passed all eight Measure picks, with Lines 1–4 matching −Y, +X, +Y, −X.

| Loft | Named | Unnamed | Wrong |
|---|---:|---:|---:|
| Rectangle→circle | 0 | 1 | 0 |
| Triangle→rectangle | 0 | 2 | 0 |
| Rounded→rectangle | 0 | 8 | 0 |
| Turned 45° / 90° | 0 | 1/8 | 0 |
| Three sections | 0 | 4 | 0 |
| Smaller/larger/offset, each | 4 | 0 | 0 |
| Split | 5 | 0 | 0 |
| Right-first/reversed, each | 4 | 0 | 4 |

Split Line 1's pieces distinguished themselves by neighbours 2/4. Triangles correctly said “about 10 mm”.

| First-section edit | Sketch and Fillet |
|---|---|
| Move Line 2 | Follow |
| Replace Line 2 | Gone |
| Add fifth segment | Cannot verify |
| Redraw outline | Gone, new labels wrong |
| Replace Line 1 | Silent jump |

Undo restored and Redo repeated each.

Tag saves remained byte-identical at 1937.168 and 1995.708 mm³. Sketch, projections, two-edge Hole and patterns survived reopening. Shell and single-face Hole also lost names.

**Independent figures** agreed — 48, (−3,−2), 309.233, 4.292, 10, 1969.142→1937.854.

**Put-backs** (loftnames/refsay faults/engine): facade 3/8/2, side 4/12/2 including the split test, label 13 differing lines, cap “has changed its ends”.

**Passed, counts/seconds:** facade 38/2205, engine 459/362, loftnames 4/2, refsay 1/38, refgone 32/405, chamferend 2/78, release_reference 4/3, part_references 35/3, tracked 1271/14, promises 10/62, combine 31/9, volumes 39/66, demos 6/255.

Main's point picks already jump during translation. The redraw regression is new. The changelog misses both findings.

Skipped full app/model, unrelated demos and ignored tests. Edit matrix used model APIs.

Clean worktree, 32 windows quit, nothing running, no commits.

## Report

Not clean — redrawing another line silently moves a sketch and Fillet. Saving and reopening can put a finish on the opposite edge.

Review BE, trial `22d6405d`, 11 files against first parent `7c9621d7`. Main advanced during review.

**1. Wrong side.** Loft 20×14 to 10×8, height 20. Reference right Line 2, redraw bottom Line 1 between its unchanged endpoints. The loop becomes [4,3,2,5]. The engine rebuilds the rectangle bottom-first (`exact/recipe.rs:430–440`) but indexes the original loop (`exact/names.rs:165–169`, `document.rs:1017–1019`). Right becomes +Y. The Fillet midpoint moves (5,0,20)→(0,4,20), volume 3399.051252→3398.483631. The sketch extrusion stays 48 on the wrong plane. No issue reported. See `second.out`, edit-other.

| First-section edit | Sketch and Fillet |
|---|---|
| Move Line 2 | Follow right |
| Replace Line 2 | Gone |
| Add fifth segment before right | Triangles, cannot verify |
| Redraw loop starting right | Gone, four new labels wrong |
| Replace Line 1 | Both silently jump |
| Widen equal right-first sections’ first rectangle | Right→−Y silently |

Undo restored and Redo repeated each.

**2. Lost names.** On a 10×10×20 Loft finish Lines 2/3, move Loft +10 Y, save, reopen. `file/names.rs:300–326` calls new sides old, warns and drops names. Finish jumps y15→5. Hidden-window centres Y at unchanged volumes (`author*.out`) were Fillet 9.961→10.039 (1982.832), Chamfer 9.977→10.023 (1990). Repicked loft-start loses its notice after reopen (`more.out`). Changelog misses both faults. Swapping section IDs in JSON retained Line 2, contrary to a general “gone” reading.

**Main separately.** Parent point picks already jump during translation, stay unchanged across reopen and survive Line 1 redraw (`parentfresh.out`, supersedes cached parentcontrol).

| Loft | Named | Unnamed | Wrong |
|---|---:|---:|---:|
| Rectangle→circle | 0 | 1 | 0 |
| Triangle→rectangle | 0 | 2 | 0 |
| Rounded→rectangle | 0 | 8 | 0 |
| Turn 45° / 90° | 0 | 1/8 | 0 |
| Three sections | 0 | 4 | 0 |
| Smaller/larger/offset, each | 4 | 0 | 0 |
| Split | 5 | 0 | 0 |
| Right-first/reversed, each | 4 | 0 | 4 |

Split Line 1 distinguished by neighbours 2/4. Both thin tapers measured −Y,+X,+Y,−X as Lines 1–4. Triangles said “about 10 mm”.

Tag saves were byte-identical here, cap Hole 1937.168, Fillet 1995.708. Save/reopen/move/Undo/Redo preserved sketch, both projections, two-edge Hole, both patterns and offset plane. Shell and single-face Hole also lost names. Measure repicked 10 throughout.

Independent figures agree. 4²×3=48, (−5+2,−5+3)=(−3,−2), 15√425=309.233. With q=1−π/4, 20q=4.292, 20/2=10, 1970−4q=1969.142, 1940−10q=1937.854.

Removed separately (loftnames/refsay faults/engine), facade 3/8/2, side 4/12/2 (split test too), label 13 lines, cap “has changed its ends”.

Passed/seconds — facade 38/2205, engine 459/362, loftnames 4/2, refsay 1/38, refgone 32/405, chamferend 2/78, release_reference 4/3, part_references 35/3, tracked 1271/14, promises 10/62, combine 31/9, volumes 39/66, demos 0.6/10/14/18/34 5/200, 0.27 1/55.

Skipped full app/model, unrelated demos, ignored tests (10 facade, one combine). Edit matrix used model APIs. First probe compile corrected. 32 windows quit, pgrep clear. Clean tree, nothing running, no commits.
