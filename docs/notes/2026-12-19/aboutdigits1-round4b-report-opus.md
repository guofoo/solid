# aboutdigits1, round 4, continuation (N-495): the Opus engineer's report

Handed back on 2026-12-19 at about 08:31; saved here at once (the hand-back is the only copy).
Kept as it came.

---

aboutdigits1 round 4, continuation (N-495): finished. Every go-on condition held, so all five items are done. One finding the ruling did not foresee: `shellmesh1` builds a Shell that my own test `ordinary_shell_walls` expected to be refused, so I changed that test to check the built figures against the hand figures (item 3 below). The final head is a217722c, the tree is clean, and every run passed.

Times (from `date`, PST, 19 Dec 2026): started 05:02:16. Merges done by 05:03:51. Scans 05:07–05:33. Final runs 05:50–08:30. Hand-back written 08:30:46.

Worktree: /Users/edwardtan/git/solid-new/.worktrees/new/trialB, branch `aboutdigits1`.
Private folder: /private/tmp/claude-501/s/283008210176/scratchpad/opus/aboutdigits1-r4/ (called R below).

## 1. Merges

Neither branch was in `main`: `git merge-base --is-ancestor` said "not in main" for both `shellexact1` (6d65471f) and `shellmesh1` (c06b16f3). I merged `main` first, then `shellexact1`, then `shellmesh1`.

- **16c74f2b, merge of `main`** (at b89dedbe, which includes `removealone1`).
  - One conflict, the expected one: app/src/fields.rs:564, a struct built with `refused_hidden_row: None` on `main`'s side and `stock: None` on mine. Both fields are kept in one line.
- **4ae028cd, merge of `shellexact1`.** Two conflicts, neither in working code. Both sides were kept whole and nothing was edited:
  - CHANGELOG.md: the `removealone1` entry and the `shellexact1` entry, both kept, one after the other.
  - app/src/tests/sources.rs: a test file, not code that runs in the app. HEAD's source-guard tests (`one_place_hands_events_to_the_widgets`, `only_checked_entry_makes_an_editor`, `every_reader_of_a_tap_count_is_known`) sat against `shellexact1`'s new guard `set_promote_loft_planes_stays_inside_its_locked_test_guard`. Each test is kept whole, one after the other; the conflict was only where they meet.
  - You said to expect none here; I went on because both were test and record text, not code.
- **fc564dd0, merge of `shellmesh1`.** One conflict, CHANGELOG.md only:
  - `shellmesh1`'s "Thin walls with several faces open" is placed first in v0.34.6.
  - My "Still open on `main` too (review BU, third read)" heading and its three entries are removed, and the `shellsay1` entry is added in their place (item 4 below).

No test from any side was dropped or weakened.

## 2. `shellexact1`'s lines in crates/engine/src/digits.rs

- **What they change:** `fitted_trims` gains two inputs, the set of non-plane flat faces and the measured trim gaps. Such a face is left out of `planes`. Its edges add a strip of edge length × measured gap, or `ASSUMED_FIT` = 2e-4 where the gap is unmeasured. Straight edges count too when they touch such a face. `integrated_area` now also counts any face whose `!boundary.kernel_plane` is true.
- **Where they act:** only through `volume_error()` and `area_error()`. Both return `self.exact.then(..)`, so they apply only to an exact body. `centre_error` goes through `volume_error`, so it is exact-only too.
- **Where my rule acts:** only on a body built from triangles. That covers the finish allowance in `Facets::shortfall` and `shown_area`, and `sag` and `finish.span` in `shown_size`. My `shown_volume` and `shown_area` reach the triangle branch only when `volume_error()` is `None`. `shown_size` gives 0 when exact. `Bounded::readable` uses an infinite span for an exact centre.
- **Answer:** the two rules cannot disagree on one body, because each body takes exactly one of the two branches. A document can still show a triangle preview and then the exact body, each with its own digits, as before. `shellexact1` only ever widens an exact body's doubt, never narrows it.

## 3. Merged table and the go-on rule

File: R/round4_merged.tsv, 702 rows. Scanner: R/r4scan.rs; scans R/scan2-a.err and R/scan2-m.err; joined by R/table2.py.

- **Rows:** the 700 rows of round 4, plus 2 rows for `flat_3K37T0.5`. Each row gives:
  - what was written at 568c0184 and on fc564dd0 (sizes, volume and step, area and step, centre);
  - the hand figures: the engineer's range.tsv and the reviewer's allrange-checks.tsv and winlimits-checks.tsv, and for the named documents the `shellmesh1` matrix and my formula.
- **Tracked parts:** read from each head's own files.

| Set | Rows | Written the same | Changed | Changed rows, by outcome |
|---|---:|---:|---:|---|
| Named documents | 12 | 2 | 10 | 6 Box rows now refused; 4 Loft rows repaired |
| Engineer's 188 | 376 | 210 | 166 | 165 right on both heads; 1 built right on the merged head, refused at 568c0184 |
| Reviewer's 48 | 96 | 87 | 9 | 8 right on both heads; 1 checked by hand: right |
| Tracked Shell items | 218 | 218 | 0 | — |

What the 175 changed rows outside the named documents are:
- **Sizes:** float noise, at most 1.1e-11 relative, far below any written step.
- **Centres:** written the same, rounded to their steps.
- **Volume and area:** written differently in one place only, `Copies-2-100-0.05`. Its volume reads 2783870 at 568c0184 and 2783860 merged; the hand figure is 2783864.002 and the step is 10, so both are right.
- **The two rows that now build:** `Box-2-1-5` forced and the reviewer's `box_2K1T5` forced. Both were refused at 568c0184 ("The shell must leave a cavity…"). They now build 5280 mm³ and 2552 mm², which are the hand figures.

The go-on rule, condition by condition:
- **The three Boxes are refused** on both routes with "The body could not be hollowed with {t} mm walls. Try a thinner wall." At 568c0184 they built the whole stock: about 7.2e23 mm³ with moved sides.
- **`flat_3K4000T0.49`** writes about 9784300000 mm³ (step 100000) against 9784273900.8, and about 39936100000 mm² against 39936109759.0396. At 568c0184 it wrote 368640000000000, the whole stock. Its centre x is now −9231 (step 1); my hand figure is −9230.5.
- **`flat_3K37T0.5`** writes 853812 mm³ and 3418059 mm² (step 0.01), exactly the hand figures. At 568c0184 it wrote 853812.01 and 3516006.3.
- **`flat_3K500100T0.05`** is written the same on both heads: about 15600000000000 against 15606240563988, and about 624200000000000 against 624249626360280 (step 1e11).
- **Nothing right at 568c0184 is wrong or refused on the merged head.**

## 4. The five named documents in tests

- **Where they stood:** shell_openings.rs already builds the Loft sizes (4000, 0.49) and (37, 0.5) and the Box at 5000000. But it builds bare `Solid`s on the forced route only and checks the mesh's raw volume, not the written figure. For the Boxes it accepts either a refusal or a right body, so it does not assert the refusal.
- **`flat_3K500100T0.05`:** already held by my `a_right_shell_with_collapsed_triangles_is_built`.
- **Added** to app/src/mass_properties/about/walls.rs: `the_named_thin_shells_are_refused_or_right`. On both routes, as documents, it asserts:
  - the refusal sentence for Box n=2 t=0.057, Box n=3 t=0.057 and Box n=3 t=0.05, all at 100000000 × 120000000 × 60000000 mm;
  - for the Lofts at k=4000 t=0.49 and k=37 t=0.5, the written volume and area, each within its written step of the hand figures. The hand figures use S = t(2W + D − 2t): volume H·S, area 2S + H(4W + 2D − 2t).
- **Changed: `ordinary_shell_walls`.** It expected Block n=2 forced t=5 to be refused. On the merged head that row builds 5280/2552, so the test would have failed. I removed that exception, and the row is now checked against `hand()` like every other row; the Cone t=0.06 refusal is kept. This is a stricter check, not a weaker one.
- **Take-out:** the private copy at the final head (R/copy), with `crates/engine/src/shell.rs` put back to 4ae028cd, which removes `shellmesh1`'s repair. Log: R/takeout-n495.log. Both tests failed on content:
  - `the_named_thin_shells_are_refused_or_right`, panic at walls.rs:453:5:
    - "Box 2 wall 0.057 forced false: built, volume 719999998495200200000000"; the same for all six Box rows.
    - "Loft scale 4000 wall 0.49 forced false volume Some(368640000000000.0) vs 9784273900.8 step 10000: about 80000 x 96000 x 48000 mm, about 368640000000000 mm3 | about 32256000000 mm2, centre (0, 48000, 0) (approximate)"
    - "Loft scale 37 wall 0.5 forced false area Some(3516006.3) vs 3418059 step 0.01: …"
  - `ordinary_shell_walls`, panic at walls.rs:304:55: "Block 2 scale 1 wall 5 forced true: The shell must leave a cavity and some material. Reduce its thickness."

## 5. Changelog changes

- **Removed:** the "Still open on `main` too (review BU, third read; not repaired here):" heading and its three entries: the three-section Loft Shell (`flat_3K37T0.5` and `flat_3K72T0.15`), the 100 km Box whose sides move, and the no-cavity Shell.
- **Added** in their place, under Still open: "A Shell built of triangles on a very large block can be refused with the advice to try a thinner wall where no thinner wall builds: on the 100000000 × 120000000 × 60000000 mm Box open at +X and both Y ends, a 0.05 mm wall is refused with “Try a thinner wall”, a 0.06 mm wall builds, and nothing thinner than 0.06 mm does. Tracked as `shellsay1`." The refusal sentence itself is unchanged.
- **Also made true** (a217722c): the Still-open example "a 5 mm wall on a 20 × 24 × 12 mm box open at both ends can fail…" is repaired by `shellmesh1`. It is replaced by an example the scan and the test both show refused on both routes: "a 0.06 mm wall on a cone 20 mm across at the base, 12 mm at the top and 24 mm high, open at the top, is refused with “The shell walls do not close” even though a cavity fits."
- **Kept:** `shellmesh1`'s own "Thin walls with several faces open" paragraph, first in v0.34.6.

## 6. Runs on a217722c

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Engine crate, `--no-fail-fast` | 0 | 488 | 0 | 0 | 376 |
| App modules | 0 | 579 | 0 | 1 | 8944 |
| Guards | 0 | 44 | 0 | 0 | 48 |
| `tools/gate/volumes.sh` (39 bodies compared, all as recorded) | 0 | — | — | — | 95 |
| `tools/gate/demos.sh`, the six demos (v0.21, v0.4, v0.16, v0.23, v0.26, v0.28) | 0 | 6 | 0 | — | 125 |

Narrow run before committing (on the uncommitted change, working tree = a217722c): `mass_properties::about::walls`, 4 passed, 698 s.

## 7. Windows

I started no hidden window of my own in this continuation. The only windows were those the six demo scripts started through `tools/gate/demos.sh`, with their own stop. All six printed PASS. Afterwards `pgrep -f trialB/target/release/solid` and `pgrep -f aboutdigits1-r4/copy` found nothing.

## 8. Not run

- The app crate beyond the listed modules and guards.
- The kernel's tests and the model crate's tests. I changed nothing under `vendor/`; the merged branches bring their own facade and kernel changes.
- The other demos.
- No window checks of the changelog's sentences.
- The round-4 bar take-outs were not repeated on the merged head.
- Sizes in the table are compared as numbers, not as the window's formatted text.
- I did not touch `loftmatch1` or `timeoutmask1`.

## 9. Git

`git log --oneline 568c0184..HEAD` lists 216 commits: the three merged histories. Its first-parent line is:

```
a217722c Hold the named thin Shells as built on the merged head; the forced 5 mm Block now builds to its hand figures; changelog true for shellmesh1 (N-495)
fc564dd0 Merge branch 'shellmesh1' into aboutdigits1
4ae028cd Merge branch 'shellexact1' into aboutdigits1
16c74f2b Merge branch 'main' into aboutdigits1
```

`git status --short` is empty. Nothing of mine is running.

## Files are in R = /private/tmp/claude-501/s/283008210176/scratchpad/opus/aboutdigits1-r4/

- round4_merged.tsv — the 702-row table
- scan2-a.err, scan2-m.err — the two scans
- r4scan.rs, table2.py — scanner and join
- takeout-n495.log — the take-out run
- final-engine.log, final-modules.log, final-guards.log, final-volumes.log, final-demos.log
- run-walls.log — the narrow run
