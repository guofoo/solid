# Review CP of chamferabout1, third read: rounds 4 and 4b (`b0753126`) on the trial `e6498718`: the reviewer's report (Opus, 06:02 to 06:57), 2026-12-20

Saved by the architect from the reviewer's hand-back message, whole and as written (the hand-back
is its only copy). The reviewer's tables, window records and logs are in its session folder
(`opus/review-cp/third/`).

---

**Clean by N-101's measure.** Trial `e6498718`, compared with main `6b670562`: I found no loss of work and no wrong part or number that the branch brings. My second finding is repaired. 0.005/0.01 mm finishes far from the origin and Chamfers of 1e-9 to 1e-8 mm now build as on main, word for word and byte for byte. One correction to the record is under item 5 (the `spreadplace1` example is not what a person sees in Properties). It is not a wrong part.

Times are from `date`, 2026-12-20, PST. Builds of both private copies (app and remote client): 06:02:41–06:11:35. Engine probe of 549 documents on two routes (app and triangle-only): 06:11:39–06:14:17. Windows: 06:15:52–06:57:30. Take-out: 06:46:46–06:51:45. Everything is under `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cp/third/`. Probe tables are `out/p/all_trial.tsv` and `out/p/all_main.tsv`. Window records are `out/win*_{main,trial}.out`. Each window's saved file is in `win/<tree>-<group>-<name>/saved.json`.

**Item 1: the finding again**
- **Hidden windows, word for word with main and the same saved bytes:**
  - 20 mm box at (1e5,1e5,1e5): Chamfer 0.01 and Fillet 0.01.
  - Same box at (5e4,5e4,5e4): Chamfer 0.005 and Fillet 0.005.
  - Box at the origin: Chamfer 1e-9 and 1e-8.
  - Box at (1e5,1e5,1e5): Chamfer 1e-9 and 1e-8.
  - That is 8 documents in 16 windows. Every reading is the same on both builds (for example "about 20 x 20 x 20 mm, about 8000 mm3 … centre (100000, 100000, 100000) (approximate)"), and every save has the same sha1. Nothing says "cutter did not form a valid solid" any more.
- **Picks against hand figures, engine:**
  - Far Chamfer 0.01: pick 7.0711e-3, hand 7.0711e-3. Volume 7999.999000000, hand 7999.999.
  - Far Fillet 0.01: pick 4.1507e-3, hand 4.1421e-3. Volume 7999.999569, hand 7999.999571. The gap is the triangle facets; main is within 1e-9 of this.
  - 0.005 mm at 5e4: pick 3.5355e-3 and 2.0753e-3. Both builds agree.
- **The 100 far documents (200 cells), against my second-read table:**
  - 188 were shown before and are shown now. 12 were refused on `557916ce` with "cutter did not form a valid solid" and are shown now. All 200 are shown on main too.
  - Against hand: every far Chamfer volume is exact (0 difference). The worst far Fillet is 1.79e-4 mm³ off (0.1 mm Fillet at 1e5 on one axis), with setbacks 0.2% off from the facets. Main is the same.
- **Status changes, trial against main, over the far, tiny and moved-box documents:** 388 shown on both, 60 refused on both, 8 shown on main and refused on the trial. The 8 are a loft with Chamfer 1e-8 and 2e-8 and Fillet 1e-7 and 2e-7, refused with "did not change one of the selected edges". Main's pick there is 0.0, so the edge really is unchanged and the sentence is true. There is no cutter refusal anywhere in `all_trial.tsv`.

**Item 2: take-out of `f3ff8846`**, reversed in `third/takeout` with `git apply -R` on `git diff 657968e6 f3ff8846`.
- `cargo test --release --offline -p solid-engine --test chamferabout1` was red, 3 passed and 2 failed:
  - `thread 'moving_the_part_changes_no_answer' panicked at crates/engine/tests/chamferabout1.rs:1151:5: 60 translation-invariance faults (max_vol_diff=5.464e-3): tiny:prism_60deg_bend Chamfer s=1e-6 at (1e5,1e5,1e5): origin ok (vol=20784.6097) but moved failed: The 0.000001 mm chamfer cutter did not form a valid solid.` …
  - `thread 'far_from_origin_and_tiny_cutter_table' panicked at crates/engine/tests/chamferabout1.rs:988:5: 323 round-4 class faults: f_diag50000_chamfer0.005 [app]: refused right body: The 0.005 mm chamfer cutter did not form a valid solid.` …
- Restored with `git apply`; the three source files compare equal to the trial's (`cmp`). 5 passed.
- **One step to the side:** I took out only the unasked part, the near-corner shift in `finish::blend`, and the same two tests went red:
  - `26 translation-invariance faults (max_vol_diff=1.001e-2): … Chamfer s=1e-6 at (1e5,1e5,1e5): origin ok … but moved failed: The 0.000001 mm chamfer did not change one of the selected edges.`
  - `expected 63 x 16 = 1,008 changed bodies across 1,280 cells, left: 920`
  - Restored, 5 passed. So the shift is held by tests.
- Logs: `out/takeout_red.log`, `out/takeout_green.log`, `out/takeout_shift.log`.

**Item 3: side probes**

(a) Frame edge of the finish Boolean.
- 152 documents, 304 cells on two routes. Three stocks: a box, a three-section loft and a cut half-ball. Nine places: near corner at the origin, one face on a coordinate plane, straddling the origin on one axis, near corners at 1e-9, 1 and 1000, negative near corner at 1e-9, negative at 1000, spanning the origin. Fillet and Chamfer of 0.5, 2 and 5 (loft up to 2).
- Trial against main: 0 differences in status, volume or pick, on either route.
- On the trial every stock, tool and size gives the same answer at all nine places.
- Box against hand on the app route: exact, for example Fillet 2 gives 7982.831853 with setback 0.8284. On the triangle route the box Fillet is facet-low, for example 7998.922519 against 7998.926991, the same on main.
- Windows of 4 documents (loft at near corner 1e-9 and spanning, ball at negative 1e-9 and at 1000): all three Properties strings and the saved bytes are the same on main and trial.
- Findings: 0.

(b) Later features on a finished body away from the origin.
- 24 documents: a loft at (1010,1000,1010) and at (−30000,70000,1000), Fillet 2 or Chamfer 1, then Chamfer 1 on a new edge, Shell, Hole, Pattern or Mirror. Plus 4 documents of a half-ball under a Cut item that the document moves to (1000,1000,1000) and turns 90° (or 0°).
- Engine: 36 of 48 cells identical. 12 differ at the 10th significant digit (5e-9 mm³ or less, for example Shell 1918.988310783 against …778).
- Windows: 11 documents opened and saved on main, then main's files opened on the trial and saved. All 11 are byte for byte the same, and every row's Properties is the same.
- Findings: 0.

(c) The 14 cells whose answer changes with place. Plate, Fillet 4 and 5, six pick sets, at the origin, at (1e5,1e5,1e5) and at (−3e4,7e4,1e3), plus Fillets and Chamfers of 2, 4 and 5.
- **App route:** exact on both builds at all three places, exactly at hand: 31551.773 for Fillet 4 and 31407.602 for Fillet 5. Windows of the slot plate with Fillet 4 at the origin and far away read "volume 31551.773 mm3", the same on main and the trial.
- **Triangle-only route, at the origin:** main shows an open body with 105 (or 34) open edges, at 31839.686 mm³. That is more than the stock (31795.966), and the picks are unchanged, so it is wrong. The trial refuses: "The 4 mm fillet could not be closed as a solid body." That sentence is true.
- **Triangle-only route, away from the origin:** both builds build the same closed body. Fillet 4 is 31583.705 against hand 31551.773 (+0.10%). Fillet 5 is 31460.851 against hand 31407.602 (+0.17%). The engineer has 31459.526 for this one; my document may differ slightly.
- **Hexagonal prism, Fillet 1e-7:**
  - At the origin it builds on both. The pick is 2.5166e-8 against hand 1.547e-8, the same on main.
  - Away from the origin, main shows the prism unchanged with no word (pick 0). The trial refuses: "The 0.0000001 mm fillet did not change one of the selected edges." That is true.
  - Windows at both places agree with this.
- **Beside it, the branch improves:** at the far places main left Chamfers of 1e-5 to 1e-7 and Fillets of 1e-5 and 1e-6 unchanged (pick 0). The trial builds them to hand: 5.0e-6, and 1.5470e-6 against hand 0.1547·r.
- None is right on main and refused on the trial. Findings: 0.

(d) The 13 tracked rows.
- Five parts: `docs/notes/2026-12-02/by-hand-4/pillow{,-160-approx}.solid`, `docs/notes/2026-12-05/review-w-work/parts/rib.solid`, and `tools/gate/parts/pillow{,-160-approx}.solid`.
- I opened each in windows of both builds and read Rib 1, Mirror 1, Mirror 2, Cut 2 and Chamfer 1. All are the same, for example Rib 1 "160 x 75 x 50 mm, volume 219357.888 mm3 / area 36605.061 mm2, centre (0.265, 24.37, 0)". The saved bytes are the same.
- The engineer's differences (7e-12 mm² in area) cannot be seen.

**Item 4: the twenty sampled cells**, 40 cells on two routes, against the run of round 3:
- `cube_f1_fillet0.5`, `cube_f3_chamfer1.5`, `cube_f1_chamfer1`, `cube_f2_chamfer1`, `cube_f2_fillet0.001`, `cube_f5_fillet5`, `cube_f5_fillet0.001`
- `sw_closed_in_wallchamfer_e153/e88/e122/e17_fillet0.05/0.01`, `sw_closed_in_wallfillet_e84/e211_fillet0.01`, `sw_90_round_e00_fillet0.05`
- `t_box20_fillet2e-08`, `t_box20_chamfer5e-09/1e-09/2e-09`, `t_loft_chamfer1e-10`, `t_loft_fillet1e-07`

36 cells are the same: the same sentence or the same volume to 1e-6. The 4 that differ are `t_box20_chamfer1e-09` and `2e-09` on both routes, refused before by the cutter check and now shown as on main (8000.000000 and 7999.999999).
- Whole tiny table: 164 cells the same, 44 cutter refusals now shown, 20 changed far-place cells. All 20 are now at hand where round 3 and main were not. For example, Chamfer 1e-5 at 5e4: pick 7.0711e-6 and volume 8000.000000. Before it was pick 1e-5 and volume 7999.997333.

**Main has it too (not the branch's):**
- Chamfers of 1e-8 or less on the box give pick s instead of s·sin45 and remove about 1e-6 mm³ instead of about 0.
- Hex Fillet 1e-7 at the origin has a pick 63% above hand.
- Area "about 2000 mm2" for the box's true 2400 after a Chamfer of 1e-8.
- The ball with Fillet 5 reads "about 2000 mm3" for 1824.8.
- The triangle-route Fillet facets.

**Item 5: changelog**
- **Main paragraph.** "Evaluates its cutters and Boolean steps in the body's own frame" overstates. The cutters are still built in world coordinates, as the entry's own second open line says. The Boolean is moved to the stock's near corner, and not at all when the stock spans the origin. Only the checks are taken about the stock's box middle. The refusals it lists are as I saw them. I did not re-run the 2 mm example in this read; its test, fault_1, passes.
- **What a person meets in the three open lines, in my words:**
  1. `oneframe1`: In the app, nothing, for the example given. The slotted plate builds exactly, to the hand figure, at the origin and far away. Only when the exact kernel gives up and triangles take over can one place refuse the finish with "could not be closed as a solid body" while another builds it. A wrong body is not shown either way.
  2. Cutter in world coordinates: A finish of about a ten-millionth of a millimetre on a part some 100 m from the origin is refused with "did not change one of the selected edges", where the same part near the origin builds. Main showed that part unchanged with no word.
  3. `spreadplace1`: **The example is untrue as written.** In the window, on both builds, the 0.01 mm Fillet on a 20 mm box reads "about 8000 mm3" at the origin too: with the box's corner at the origin and with it centred there. A person sees no difference between the two places. The engine's allowance does grow with distance: 0.000433 at the origin and 0.0976 at (1e5,1e5,1e5) on the trial, against 0.313 on main. The line needs an example that Properties actually shows, or no figure.

**Windows:** 68 opened (main 33, trial 35) and every one ended with the remote client's `quit`: answer `{"ok":1}`, exit 0, process gone (`quits.txt`). No app of mine is left running (pgrep at 06:57:38).

**Not run:**
- The app's test binary, by order.
- The engine's and the model's whole crates (only `--test chamferabout1` and my own probe).
- The engineer's 1,280-cell and 472-cell tables, except through his test.
- A window of the centred box on main (only the corner-at-origin box on main).
- Windows of the slot plate with Fillet 5, of hex at the mixed place, and of the triangle-only route. The app cannot choose that route.
- "Sketch on face" as a later feature.
- Turns other than 90° about z.
- Places beyond 1e5.
- The 2 mm cube example in a window in this read.
- Performance or CPU time.
