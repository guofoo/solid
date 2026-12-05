# fillet2, taken over: the hand-back (Claude engineer, 13:22 to 14:41), with what the stopped round had done

Received 14:41. Head `19eaec7f`, worktree `.worktrees/audit`, clean. The brief: `fillet2-takeover-brief.md`.

## The hand-back, as sent

**Can this be merged: Yes.** Rulings A and B are done, and their tables fail when the repair is taken out. Nothing under `vendor/` changed.

**Part one** (from the code and tests at `1246fd28`; A and B taken out in a private copy):
- **A: partly.** The measure is general (straight lines and circles sharing an axis on a plane, cone or extrusion), not narrowed to the reviewer's examples. But it was a second measure beside the facade's, and its table was red at the head: `widths::open` failed 14 of 24 cells, while the changelog said only R0.375. With A out, 70 of 168 cells fail, plus 4 other tests.
- **B: done, by (b)** (version 44; record from main `a4f845dd`). With B out, 32 of 48 cells fail on their saved-file fingerprint, plus the upgrade test.
- **C: done.** 96 cells; its repair was not taken out.
- **D: done.**
- **E: done**: the outward-facing check came out with `boss_fillet.rs`.

**Commits after `1246fd28`:** `d42a9717` (merge of main), `a00856af`, `dc66e52b`, `19eaec7f`.

**Radii:** `KERNEL_BUILDS_AT` in `crates/model/tests/lever_fillet.rs` gains 17.125, 17.25, 17.375, 17.5 and 18. The corner test became `the_lever_foot_fillet_with_one_boss_and_one_pick_at_every_bisected_radius`: eleven levers, all build (the old test expected 17.125 and 18 refused). The saved lever at 100/18/8 now builds.

**One measure:** the engine's figure is now `query::least_distance`, the measure behind `face_width_beside`. The engine keeps which face, the words wall or face and high or wide, the angle allowance, the owner's name, and its section only as a check (within 1e-7). A new table, 7 shapes by 4 steps (28 cells), shows engine, facade and drawing equal to 1e-9.

**Volumes:** held to `LEVER_VOLUME_TOLERANCE` = 0.01. The worst is radius 17.03, 6.7e-3 mm3 under its hand figure.

**Recorded failure:** the test is `names.rs::the_ancestors_at_a_named_edge_end_round_trip_inside_a_live_row`. Cause: `437d54d8` watches every end-qualified pick on open, and the watcher went into the plain recipe too; it compares by identity, so the reopened recipe differed. Repair: the watcher goes only into the display's recipe. Table: versions 27 to 44 by two pick kinds, 34 cells; all fail with the repair out.

**Changed sentences (changelog only):** removed: the 17.125 limit, R0.375, the observer known problem; added: the facade's measure, the lever's volumes, status 1007 (where it shows is from reading the code, not seen in the window). Expectations: tolerance 0.001 to 0.01 for the lever's fillet; the off-list refusal check "corner" to starts with "The exact kernel reports that ".

**Runs** (once each, one at a time): every target built; engine and model 1,176 passed, 0 failed; app crate 903 passed, 0 failed; volumes 39 of 39 as recorded; demos 34 passed, 0 did not.

**Left:** no by-hand window check; the facade lacks a per-face width; review-build files are upgraded only on an edit; a boss on a sloping face gets no figure.

## The engineer's notes (`what-was-done.md`), whole

# fillet2, second round (9d852fc4..1246fd28): what was done against rulings A to E

Read from the code and the tests at 1246fd28; repairs taken out in a private copy
(`fillet3/copy`, `git archive 1246fd28`, own target, switches F3_A_OUT / F3_B_OUT; logs `a-out.log`, `b-out.log`).

- **A: partly.** One function writes the fillet/chamfer refusal (`engine/src/finish_refusal.rs::refusal`). Every mesh figure in `finish.rs` is gone (the ray's `h`, the rim, the box face, the diagonal, the edge length: now "The triangle model could not verify the N mm fillet." with no figure); `root_clearance` (a triangle ray) is gone. The measure (`exact/finish_width.rs`, `sections.rs`) is general for what it covers: the common normal between two trims of one face, lines parallel or circles coaxial (a B-spline certified circular), on a plane, cone or extrusion; anything else gives no figure. Not narrowed to the seven examples. But it is the engine's own measure, a second one beside the facade's `query::face_width_beside` (since N-117 there is to be one).
  Table: `model/tests/lever_fillet/widths.rs`, 7 shapes x steps 0.5/1/2/3 x radius 0.75/1/1.25 of the width x 1 or 2 picks = 168 cells, plus the R0.999 cell, the two-boss naming cell and a 6 mm plate cell. **At the head the table is red: `widths::open` fails 14 of 24 cells** (the kernel's corner refusal at steps 0.5 to 3, in the engineer's own last run, `fillet2/round2/post-all.log`); the changelog lists only "R0.375 on a 0.5 mm step".
  With A out (mesh figure back in `fit`, exact shortage off): all 7 shape tests fail, 70 of 168 cells (6 x 8 + 22), and 4 more tests (the lever's sentence, R0.999, the 6 mm plate, the corner test). **Fails without the repair: yes.**
- **B: done, by (b).** Version 44 only for a file holding a `split_junction` name; version 43 refused in this build's words. Record `main-reader.tsv`: 48 B rows (saved bytes by FNV-1a, main's refusal or picks/volume/row) and 96 C rows, made with `git archive` of main at a4f845dd built in `fillet2/round2/frozen` (`replay.txt`). With B out (no marker, no version 44): `branch_saved_picks_against_the_frozen_reader` fails 32 of 48 (every large-boss cell; by the fingerprint: the bytes are not the bytes main was recorded refusing) and the upgrade test fails. **Fails without the repair: yes.** First-round review files are upgraded on an edit only (437d54d8), by an observer that 1246fd28 found leaks into the plain recipe.
- **C: done.** A split-junction name that finds nothing falls back to its stored point (`edge_set.rs::finish_edge_index`), only for such names (N-097 kept for others). Table: 24 orders x 4 steps = 96 cells against main's picks. Not taken out by me (the B switch leaves it green).
- **D: done.** The changelog says 17.09 builds, 17.125 and above fail for R1 to R4; the facade's corner sentence is left to the facade (now rewritten there by kernel2).
- **E: done by removal.** `boss_fillet.rs` with its outward-facing test came out in 7ea20dc6.

# Part two (head 19eaec7f)

Commits after 1246fd28: d42a9717 (merge of main at 6df70852, kernel2), a00856af (radii, volumes, one measure),
dc66e52b (the recorded failure), 19eaec7f (changelog wording).

- Radii: `KERNEL_BUILDS_AT` in `crates/model/tests/lever_fillet.rs` gains 17.125, 17.25, 17.375, 17.5, 18.
  `the_kernel_corner_refusal_needs_only_the_web_one_boss_and_one_pick` (radii 15, 17.09, 17.125, 18; 17.125 and 18 refused)
  became `the_lever_foot_fillet_with_one_boss_and_one_pick_at_every_bisected_radius` (the eleven levers of exact1, all build);
  the saved lever at 100/18/8 with both halves now builds. Off-list refusal check: "exact kernel" + "corner" ->
  starts with "The exact kernel reports that " (the facade now says "cannot end at ...").
- One measure: `finish_width::strips` takes the figure from `query::least_distance` (the facade's measure behind
  `face_width_beside`); its own section stays only as the gate that a straight common normal exists on that face
  (|section - least distance| <= 1e-7, else no figure), with what stays in the engine: which face, wall/face and
  high/wide, the setback needed at the angle, the owner's name. Unit table
  `the_engines_figure_is_the_facades_for_every_shape_of_root`: 7 shapes x 4 steps = 28 cells, engine = facade
  `face_width_beside` = drawing to 1e-9 (each cell checked to speak: 28 of 28 fail with the drawing moved by 1e-6).
- Volumes: LEVER_VOLUME_TOLERANCE = 0.01; hand figures two ways (fillet_fill and exact1's table agree to 2.2e-6).
  Built - hand: 15 -1.8e-4, 16.5 -5.4e-3, 17 -4.7e-4, 17.03 -6.7e-3 (worst), 17.06 -6.6e-3, 17.09 -5.8e-4,
  17.125 -5.8e-4, 17.25 -4.8e-4, 17.375 -4.7e-4, 17.5 -4.2e-5, 18 -4.9e-5.
- Recorded failure: `names.rs::the_ancestors_at_a_named_edge_end_round_trip_inside_a_live_row`, reproduced. Cause:
  437d54d8 observes every end-qualified finish pick on open; `recipe_using` attached the observer (LegacyPicks,
  equal by identity) to every tagged recipe, and a recipe is tagged whenever an item holds a name, so the plain
  recipe differed (already so in main for a named pick beside a point pick). Repair: attach only when the display
  requests tags (`document.rs`). Table: versions 27..44 (43 not read) x 2 pick kinds = 34 cells; with the repair out
  all 34 fail (68 findings), and the old test fails. The display's recipe still carries the observer (asserted).
- Runs (once each, one at a time): every target built (exit 0); engine + model 1,176 passed, 0 failed, 4 ignored,
  109 binaries (13:36-14:17); app crate 896 + 7 passed, 0 failed, 4 ignored (14:17-14:26); volumes 39 compared,
  all as recorded; demos 34 passed, 0 did not (14:28-14:40).
