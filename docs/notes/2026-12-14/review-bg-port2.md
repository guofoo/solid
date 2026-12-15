# Review BG of `port2`: the reviewer's report (Opus 5.5), 2026-12-14 14:37 to 17:35, head `7cdb4aa5`

Saved by the architect from the reviewer's hand-back message, unchanged. Its running
notes, its comparison table, its scripts and the crops of the two icons are in
`review-bg-evidence/`.

---

Clean by N-101. On head `7cdb4aa5` the port gave the same answers as `main` built on the old platform in every check I ran: the same exact figures to the digit, the same saved bytes, the same words and layout. Nothing differed apart from a few hundred antialiased pixels in the toolbar icons.

Folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewBG (`notes.md`, `compare-all.txt`, `cmp/`, `pics/`, `crop/`, the `put*.log` and `run-*.log` files, and my scripts `drive.py`, `grab.py`, `compare.py`, `pixdiff.py`).

**1. The copy is the old solver.** `vendor/csg_constrain/src/constrain.rs` and `constrain/drag.rs` are byte-identical to `.worktrees/mp-v0.34.2` and to `git show 15cf31c3a` (SHA-1 f579a094…, 08e1c195…). `lib.rs` holds only a source line, `use makepad_csg_cad::region` and `pub use constrain::*`. The copy takes from the platform only `region::P2 = [f64;2]`; `region.rs` is identical on both platforms and `csg_math` did not change. Only `crates/engine` depends on the copy, and only `sketch/solver.rs` and `solver_work.rs` import it. Nothing in `app/`, `crates/` or the platform's libraries (outside `csg_cad/src/constrain`) uses the platform's own `constrain::`. I found no second path.

**2. The same answers.** 54 documents: the 47 by-hand parts, the 4 samples, and 3 of my own made from as-tag fixtures with new dimensions, so the solver had to move them on open (the moves were 1.875, 1.3/1.147 and 2.0 mm). I added 5 runs that edit a sketch, 59 runs on each build in all.
- Each run read every row: 454 row reads, 448 more after the edit, 622 exact volume lines and 24 "about" lines.
- Every dump of the window is identical on both builds, positions included, apart from node ids.
- The edits were a feature dimension (Depth or Width) on 50 parts, and a sketch dimension on 5: own1 (with Release Reference, which said "Released the relation to the part."), own2, own3, now-w and now-w-dim60.
- All 53 saves are byte-identical between the builds.
- Not edited: w, tag-w, now-w-a and now-w-after-60, which are each a sketch alone with no dimension. In own2 and own3 the relation could not be released ("Pick a referenced curve…", the same on both builds).

**3. The window.** Hidden windows at 1320, 1000 and 760 points wide; plate (whose Union 1 fails), the long-file-name part, own1 and c1 (whose chamfer fails); states opened, a row selected and a sketch being edited.
- 292 to 1,196 pixels differ per picture, all above y=120 (the toolbar icons). Below that, at most 1 pixel differs, by 1 in one channel.
- The status bar wraps and cuts the same way on both builds, and the tree, Properties, dimensions and failed rows are the same.
- What a person sees differently: the sketch toolbar's Horizontal and Vertical icons draw symmetric end caps on the port and lopsided ones on `main` (`crop/hv-*.png`). Nothing is cut off, overlapping, missing or misplaced.

**4. Put-backs** (in a copy under `.worktrees/new/`, now removed):
- Engine pointed at the platform's solver (with the engineer's Report adaptation applied, since the code does not build otherwise): `solver_bits` fails on content (the typed coordinates' bits) and `follows_as_tag` fails on content in 3 of 9 rows. `builds_as_tag` and `read_as_tag` still pass, so those two tables do not hold the pin; they hold `port1`'s rulings on the zero instead.
- "A cone shelled 0.3, x0.1" taken off the kept faults: `facet_table` fails ("rounded volume 0") and the app's mass-properties test fails ("volume unavailable").

**5. The sixteen lines** each do what they say, and each new field takes the old behaviour's value. The facade's commit `12f85e02` refuses a fillet that is not round or has a tension, a vertex bevel, a loft section on its own frame, a cubic segment and a seam edge filter; it describes but makes no `Role::Operand`. By reading, our engine builds none of these (`Round`/no tension, `frame: None`, the filter's `seam` false by default, no cubic or bevel), so no document of ours can reach a refusal and there is nothing in the window to show. Its explicit lists keep the same mapping as the wildcards they replace.

**6. The changelog paragraph** matches `port2-third-run-hollow.csv`: 7 cells drop one digit (the cones at every size, a ball and a torus at ten times) and the 0.29 mm³ cone reads "volume unavailable". It is true as written.

**Runs** (release, offline, four threads):

| Run | Result | Seconds |
|---|---|---:|
| App whole crate | 1,351 passed, 2 ignored, 0 failed, plus 7 in its other binaries | 10,494 |
| Engine | 462 passed | 401 |
| Model `builds`/`follows`/`read_as_tag`, `finish_ties`, `refgone`, `refsay` | 42 passed | 400 |
| `every_tracked_part_round_trips` | 1 passed | 14 |
| Source guards | 34 passed | 163 |
| `volumes.sh` | 39 as recorded | 296 |
| `demos.sh` | 34 passed, 0 did not | 1,677 |

The app crate run overlapped my lighter runs and the hidden-window batches.

**A fault of `main`'s:** none met.

**Not run:** the model's whole crate, the facade's crate by package and the solver comparison (the architect's). No release of a converted edge in own2 or own3, and no edit of w, tag-w, now-w-a or now-w-after-60. No pictures at other DPIs. No runtime resize probe; widths were set at start.

Every hidden window ended with `quit` and was confirmed gone. Both worktrees are clean, my copy is removed, and nothing of mine is running. The shared checkout's `Cargo.lock` was already marked modified before I started; I did not touch it.
