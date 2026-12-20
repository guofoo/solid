# loftmatch1, round 6 (law J (g), N-603): the engineer's report (Opus, 03:17 to 07:39), 2026-12-20

Saved by the architect from the engineer's hand-back message, whole and as written (the hand-back
is its only copy). Its tables and logs are in its session folder (`opus/loftmatch1/r6/`).

---

## loftmatch1, round 6 (law J (g), N-603): hand-back

**In short:**
- The repair is in. On every Loft where the corner join gives the old rule's triangles, the branch now builds `main`'s mesh bit for bit: points, indices and tags.
- `main`'s three app tests pass unchanged; `git diff 9c9bd668 HEAD -- app/src` is empty.
- Every final run is green.
- **One correction to round 5:** the three tests went red on the last bits of the points, not on the order of the triangles, which was the same all along.
- **One choice for you:** the strict form, tags included, undoes one improvement the branch's changelog claimed (section 3).

Times are PST on 2026-12-20, from `date`. Tables and logs are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/r6/`. Branch `loftmatch1`, worktree `/Users/edwardtan/git/solid-new/.worktrees/new/agyB`, head `a3df0020`; `main` was not merged in.

### 1. The cause (item 1)
I compared against a verbatim copy of `main`'s `loft` and `matched_rings`, held in temporary instrumentation that came out before any commit.

- **Rings:** for the about Loft (2r × r on XZ at y = 0, 20, 40), `joined_rings` returns rings that differ from the old rule's by up to 9.8e-15 mm. The cause is the corner join's `Turn` maps (`forward`/`back`, `crates/engine/src/sections.rs` around lines 174–206 at f3dcbd2f).
- **Order and numbering:** the same. Indices are equal, vertex counts equal, triangles in the same order.
- **Tags:** the branch also tags flat ends and flat sides `topology::PLANAR`; `main` tags nothing.
- **Which one moves the Shell:** a 2 × 2 switch run.
  - Old rings with or without tags give `main`'s Shells: 0.8 and 1.8 build at 2195.520699 and 4581.106900.
  - The branch's rings with or without tags refuse them.
  - So the bits close or open the Shell, not the tags.

### 2. The class from lists (item 2)
- **The list:** 12 families × 2, 3 and 4 sections × straight or leaning 10 mm, plus the about Loft at scale 1 and 2, with 3 or 2 sections: 76 Lofts.
  - Families: similar rectangles (as rectangles and as paths), other proportions, a turned square, a prism, an L to smaller Ls, an L prism, one more collinear point, circle to square, square to circle, circles, a hexagon to a turned one.
- **Counts, before the repair, at a 1e-9 mm comparison:**
  - same triangles, same order: 52 (34 differ in bits and tags only; 18 with an arc were already bit-equal);
  - same set, other order: 0;
  - different: 24 (other proportions, turned square, collinear point, hexagon).
- **The 1,345 tracked parts** (last row, triangle route): 4 Lofts are built, all bit-equal with an arc (`exchange-coupon`, `shown-as-tag/loft`, and the two circle-square parts of review W). Lofts not reached by a part's last row were not looked for.
- **The generated set:** 938 Lofts, all different (broken, slope, tilt, sq*, three, four, rect15).

### 3. What the order moved, before the repair (item 3)
On the 34 Lofts that differed only in bits, `main`'s path against the branch, 1,408 cells. Each Loft had the Shell at the 30 walls, a 0.5 Fillet and a 0.5 Chamfer on each side edge, a Cut and a Union.
- **Shells:** 56 refused → right; 45 right → refused; 4 refused with other words; 791 figures moved; 124 the same.
  - One is a wrong number on the branch: similar rectangles, 2 sections, 0.2 wall, the branch writes the stock, 4804.167, where `main` writes 313.668.
- **Finishes:** Chamfer 149 the same, 11 written figures moved. Fillet 137 the same, 12 moved in the last digits, 11 written figures moved.
- **Cut and Union:** 17 and 19 figures moved.

**The tags also matter, and this is the choice for you:**
- After the bits were made `main`'s, the tags alone still moved both "L, 4 sections" Lofts: Shells 11 right → refused and 6 refused → right, and 42 finish, Cut and Union figures.
- So I also drop the tags on Lofts built by the old rule. After that, 0 of 1,408 cells differ from `main`.
- **What that costs:** the branch's improvement on the Loft of three squares 20, 14 and 10 is undone.
  - It is `main`'s mesh again: 6 faces, 4 of them read as curved, where the branch had 10 planes.
  - `loftnames/faces.txt` goes back to `main`'s line.
  - The changelog's "Three squares … now read 8746.667 mm³" was untrue of the head and is corrected.
- **The alternative** (tags kept) passes the three app tests too, but leaves the 11 right → refused Shells against `main`. That is the harm N-603 rules out, which is why I chose the strict form.

### 4. The repair: commit `0caa6e0f`, `crates/engine/src/sections.rs`
- `joined_rings`: if every corner-joined pair's `Turn` is the old rule's own map, and every side of it is flat, all joins are dropped. The knots are checked with the new `Turn::is_identity` (every knot within 1e-12, same whole turn); flatness is `parallel` on the old rule's rings.
- A Loft with no joins is built by `old_rule_rings`, which is `main`'s `matched_rings` verbatim after its starts. This also covers Lofts with an arc.
- `loft_mesh` (split out of `loft`) gives PLANAR tags only to a Loft that is actually corner-joined.
- **Why this form:** it is the plainest reading of item 4, with no band and no cut added. A sheared or turned pair keeps the corner join, and so does the 1e-5° tilt (it is not flat and not the identity). The other 24 Lofts' meshes and volumes are unchanged by the repair.

### 5. Tests (item 5)
- **(i)** `sections::tests::a_loft_whose_triangles_are_the_old_rules_is_the_old_rules_mesh`, in commit `0caa6e0f`.
  - It builds the 76 Lofts from the lists, each twice: as built, and by the old rule alone.
  - Where the triangles are the same in order (to 1e-9 mm), it asserts points bit for bit, indices equal and tags equal.
  - It pins the counts at (52, 24).
- **(ii)** `main`'s three tests pass unchanged.
- **(iii)** Round 5's class test and the saved finishes' tests pass, inside the engine run.
- Commit `a3df0020`: `crates/model/tests/loftnames/faces.txt` back to `main`'s line, which is exactly what the head builds, and `CHANGELOG.md`. The changelog says which Lofts are built as before, the 0.8 and 1.8 Shells, three squares "about 8000 mm3", and that the flat-face tags apply to Lofts joined corner to corner.

### 6. The take-out (item 6)
`if false &&` on the identity rule plus the old tag condition, in the tree; restored with `git checkout` afterwards.
- Test (i), 04:44:48–04:44:59: `similar rectangles, 2 sections, lean 0: point 7 is [-11.5, 5.7499999999999964, 25.0], the old rule's [-11.5, 5.75, 25.0]`
- Tags part alone, 04:45:04–04:45:14: `similar rectangles, 2 sections, lean 0: tags`
- The three app tests, 05:40:57–05:41:13, 0 passed and 3 failed:
  - `wall_sweep`: `4 bad cells` / `wall1/8 unexpected refusal: The shell walls do not close…` (likewise wall1/18, wall2/8, wall2/18)
  - `review_bq_saved_files`: `1 bad cells` / `BShell accepted open result`
  - `refused_shell_names_the_body_in_properties_on_every_selection`: panicked at `bar_answers.rs:297:9`, `about 30 x 40 x 15 mm, about 5012.095 mm3`

### 7. After the repair (item 7)
- **(d)** `main` against the head on the 1,345 tracked parts: 0 lines differ.
- Round 5's tables against the head:
  - (a) and (b): 42 rows, 0 differ;
  - (c): 32 rows, nothing moved (the only extra lines are the flat cases, now in the default run and identical to round 5's);
  - the flat-Loft rows: 0 differ;
  - the generated set: 938 rows, 0 differ.

### 8. Reported, not repaired (item 8; `r6/item8_walls.tsv`)
On the 24 Lofts whose triangles the branch changes, the Shell at the 30 walls, `main` against the branch: 720 cells.

| | Count |
| --- | --- |
| Right → refused | 14 |
| Refused → right | 0 |
| Both refused | 0 |
| The same | 0 |
| Figure moved (another solid) | 706 |

The 14 right → refused walls:
- other proportions, 3 sections, leaning: 0.6, 0.7, 1.1
- other proportions, 4 sections, straight: 1.1
- other proportions, 4 sections, leaning: 0.3, 0.4, 1.2, 1.5, 1.7
- collinear point, 3 sections, straight: 1.1
- collinear point, 4 sections, straight: 0.3, 1.5, 1.8, 3.0

### 9. Runs on the final head
One at a time, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`.

| Run | Start–end | Five-minute load / idle | Exit | Passed | Failed | Ignored | Seconds |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Engine whole crate | 05:45:38–05:51:30 | 15.40 / 61.3% | 0 | 503 (50 result lines) | 0 | 0 | real 351.9 |
| `tools/gate/volumes.sh` | 05:51:49–05:53:55 | 11.72 / 58.6% | 0 | 39 bodies as recorded | – | – | 309.9 s CPU |
| Model whole crate | 05:54:04–07:26:44 | 14.38 / 65.8% | 0 | 945 (106) | 0 | 4 | real 5560 |
| Seven guards | 07:27:03–07:27:55 | 8.74 / 72.2%, count 0 | 0 | 49 | 0 | 0 | real 51.6 |
| App filtered (`mass_properties::`, `refresh::tests::bar_answers`, `measurement::`) | 07:28:03–07:39:30 | 9.45 / 73.9%, count 0 | 0 | 94 | 0 | 0 | real 686.8 |

- The pillow tests passed in the model run, so no rerun was needed.
- **Waiting:** only for the take-out's app run. The count was 2 at 04:45:21; I waited 55 min (04:45:31–05:40:36) until it was 1, and started on 21.47 / 59.7% idle. No other wait was needed.
- The probes (temporary, now removed) ran on one to four threads: classify, `which`, `moves` before (03:18–04:35) and after the repair, the tracked and generated comparison sweeps, and the after-repair tables.

### 10. Not run
- The app's whole crate and the demos (not mine).
- Any app window.
- Lofts of the tracked parts outside each part's last row.
- Hand figures for the moved Shell volumes, in item 3 or item 8.
- The final answers (exact route) of the 1,345 tracked parts.
- An after-repair `moves` run on the 18 bit-equal Lofts with an arc: they were already bit-equal, and all 18 were the same as `main` in every cell before the repair.

### State
`git log --oneline f3dcbd2f..HEAD`:
```
a3df0020 loftnames: the Loft of three squares 20, 14 and 10 is built as main built it again, and its record is main's line (N-603); the changelog says which Lofts are built as before
0caa6e0f Loft: where every corner join is the old rule's own map and every joined side is flat, the Loft is built by the old rule, tags and all, so its mesh is the old one bit for bit (law J (g), N-603); a unit test from the lists of the class
```
`git diff --stat f3dcbd2f HEAD`:
```
 CHANGELOG.md                           |  12 ++-
 crates/engine/src/sections.rs          | 156 +++++++++++++++++++++++++++++++--
 crates/model/tests/loftnames/faces.txt |   2 +-
 3 files changed, 159 insertions(+), 11 deletions(-)
```
`git status --short` is empty, and nothing of mine is running.
