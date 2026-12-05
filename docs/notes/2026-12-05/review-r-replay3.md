# Review R, third read of holes6 (1255dc7b against d809f865)

Reviewer R, read-only, in `.worktrees/tester` (detached at 1255dc7b, built 09:46, `CARGO_BUILD_JOBS=6`).
Every window run was hidden, on a copy in my scratch folder, with its own data and lock folders.
Every app was stopped with `quit` and its exit confirmed by pgrep. Logs and probes are in
`/private/tmp/claude-501/s/283008210176/scratchpad/reviewR/logs/replay3` and `.../reviewR/probes`.

## Verdict

**Not clean. Two faults hold the merge.**

1. **Chamfer on a failed row's part still goes the old way, and its outcome depends on when it is
   pressed** (G2's class, in another command). The steps: on `over-deep-pocket`, select `Row 5`,
   then press Chamfer at once (`chamfer.py`).
   - On 1255dc7b, at once: 3 of 6 made `Chamfer 1` (about 62878.1, saved). The other 3 made
     nothing.
   - Two of those 3 were pressed while the status said `Checking the input to Row 5`, and the
     third after Row 5's words had appeared. Twice the status briefly said
     `The selected body could not be built: Row 5 failed. …`, and once `Building Chamfer` never
     appeared. The refusal is overwritten within a moment by Row 5's own words, so the person is
     not told the command did nothing. The title shows no change.
   - After the final answer: 4 of 4 made.
   - On 8b469dd5 at once: 2 of 5 made. On main 1e01e088 at once: 5 of 5 made.

   So holes6's checking stage takes the body away from Chamfer as it did from the patterns.
   `source::submit` repaired only the three repeat commands. (Fillet, 3 of 3, refused on the rim's
   geometry before it asked for a body. See finding 4.)

2. **The status after a pattern of a pattern ends on its source's words; the new row's receipt is
   gone.** This is new in this round, and of G1's class. It happened 4 of 4 times, twice at once
   and twice after the final answer (`patwatch.py`, logs `patwatch-quick.log` and
   `patwatch-final.log`). The steps: on `over-deep-pocket`, Row 5 → Circular Pattern 1 (6 of 12),
   then select Circular Pattern 1 → Linear Pattern. The status goes through these stages:
   - `Building Linear Pattern`
   - `Linear Pattern 1: Circular Pattern 1 repeated 2 times. … 19 of 36 holes cut. …` (2,593 characters)
   - then, for good: `Circular Pattern 1: 6 of 12 holes cut. At the copy turned 0° …` (1,186 characters)

   The row Linear Pattern 1 (19 of 36 cut) is made and saved, and the panel shows its "19 of 36".
   But the status line describes the input row, and the new row's receipt and its 17 omissions are
   gone from it. Each sentence is true, but it is about the wrong row, at the moment the person
   reads what their command did. On 8b469dd5 the same steps ended 2 of 2 on
   `Linear Pattern 1: 19 of 36 holes cut. …` (`patwatch-8b469dd5.log`), so this came in with the
   G1 repair (`change_notice`/`publish_build_notices`/`in_receipt`). The timing table's third test
   checks only a single-level row (`{receipt}. {heading}{words}`), so it does not cover this.

3. Low. The wall named for one drill differs between a row and the pattern made from it. In
   `tworows.py`, Hole 6 is at z=3, and Row 7's copy 2 sits at (0,20,3) in the pocket.
   - Row 7 says "lands in the opening bounded by the **front** of Pocket tool".
   - Circular Pattern 1 of Row 7 says "At the copy turned 0°, the hole at point 2 of its seed row
     lands in the opening bounded by the **left** of Pocket tool". The copy turned 0° is that same
     drill, at that same place, and the pattern says "left" at every angle.

   Both name a wall of the same opening, so neither is false, but the two sentences disagree.
   It is not held.

4. Off the Hole path, not held. With Row 5 selected, Fillet says "A 2 mm fillet reaches across the
   centre of this 2.000 mm radius rim." That is two forms of a length in one sentence. It is
   Fillet's own writer, not `drill_measure`.

## 1. G2 on the window: ten presses each

The part is `over-deep-pocket` (Block 80x20x40, pocket 10x8x10, Hole 3 d4 depth 5 at x=-20, and
Row 5 linear x 20 count 2, whose copy 2 lands in the pocket). Probe `merge7.py`. In each run the
command was pressed at once after `Row 5` was selected (some presses landed while it said
`Checking the input to Row 5`), and again after the row's final words. Each row is saved, then the
file is reopened.

The hand figures: 64000 − 800 = 63200, and one drill is π·2²·5 = 62.832.

| Command | Presses at once | After the final answer | Row, saved | Volume on the window | Hand figure |
| --- | --- | --- | --- | --- | --- |
| Circular Pattern (y, 6) | 10/10 made | 10/10 made | `Circular Pattern 1 (6 of 12 cut)`, 20/20 saved | 62823.009 | 63200 − 6·62.832 = **62823.009** |
| Linear Pattern (13, 3) | 10/10 | 10/10 | `Linear Pattern 1 (5 of 6 cut)`, 20/20 saved | about 62898.1, approximate ("the exact kernel could not verify this shape") | the drills at −20, −7, 13 and 26, plus the one at x=6 less its 2.4567 mm² segment in the pocket wall, over 5 mm: **62898.124** |
| Mirror (Right plane) | 10/10 | 10/10 | `Mirror 1 (2 of 4 cut)`, 20/20 saved | 63074.336 | 63200 − 2·62.832 = **63074.336** |

The count "6 of 12" is the nominal row repeated. The x=0 drill of all 6 copies lands in the
pocket, and the 6 copies of the x=−20 drill cut. The Linear count is 5 of 6: only x=0 removes
nothing, and the copies at 13 and 26 (from the omitted drill) are cut. That shows every nominal
drill is repeated. All 60 statuses began with the receipt and ended with
`Row 5 failed. 1 of 2 holes cut. Copy 2 …`, each said once. There were no Tracebacks.

**A row that cuts nothing** (`nocut.py`). Row 5 was changed to a Mirror of Hole 3 through Yz at
offset 100 with no seed kept, giving "0 of 1 holes cut". For each of the three commands I ran 3
presses at once and 2 after the final answer, 15 in all. All 15 said
`<Tool> was not made: Row 5 cuts no hole. The mirrored copy lands off the part and removes nothing: check the pattern's spacing, count or plane`.
No row was added and the title showed no unsaved mark. A Save then wrote the same five items and
the same bytes.

## 2. One route?

`patterns.rs` now sends every body for which `is_hole_repeater` is true to `source::submit`, for
Linear Pattern, Circular Pattern and Mirror alike. `is_hole_repeater` walks down through repeats
that are not Whole body to a Hole that is not suppressed. So a pattern of a pattern, and a Mirror
of a Mirror, of a Hole row both take the new route. A Hole by itself, and a Whole-body repeat, still
take the old Body/Source stage, which returns `error.message` raw. One step to the side for each:

- **Pattern of a lone Hole** with one point off the part (`three-points-one-off` without its row;
  `side3.py`):
  - Linear: 3 presses at once and 2 after the final answer, 5/5 `Linear Pattern 1 (6 of 9 cut)`,
    saved.
  - Circular: 3 at once, 3/3 `(12 of 18 cut)`, saved.

  The old route is safe here, because a partial Hole has a body.
- **Pattern of a pattern** (`side4.py patpat`, and `patwatch.py` for 4 more): 6/6
  `Linear Pattern 1 (19 of 36 cut)`, about 62020, saved. This is where finding 1 shows. The 19 of
  36 was not checked against a hand figure.
- **Mirror of a Mirror** (`side4.py mirmir`, Front plane): 2/2
  `Mirror 2 (failed, 2 of 8 cut)` at 63074.336, which is unchanged and right, because the mirrored
  drills fall on themselves. Saved.
- **Whole body ticked** on Circular Pattern 1 of Row 5: 2/2
  `Copying the whole body. Row 5 failed and is left out. Every other feature of Part 1 is built`,
  108218.483, saved. That is the old route, by design, and its words say so. It was ticked only
  after the row was made, and the volume was not checked by hand.
- **Fillet** pressed with the failed Row 5 selected, 3/3: a refusal in words (finding 4). Nothing
  was lost.
- **Chamfer**: finding 1.

## 3. The timing table

`source_timing.rs` builds the pocket part in the test for the three cuts. It holds the display
worker (`set_dragging(true)`) and releases its answers one at a time:
- Pending: none answered.
- First: the preview has been accepted.
- Final: the final answer, any failed previews, and the installed history.

Each wait is on a `recv` of a fact, through `GATE_WAIT`. Nothing sleeps and nothing asserts on
time. The table has 27 cells, which save, reopen and compare documents and statuses.

**Repair put back** (private copy, 1255dc7b, `if false && self.doc.is_hole_repeater(body)`):
- the 27-cell test failed **18 of 27**;
- the batch test failed 3 of 6.

That matches the engineer's figures.

## 4. G1

`merge5.py`, two runs: the status after selecting the row, during Circular Pattern, and after
Escape. Each sentence was said once, with a stop between the parts, and the receipt was followed by
`Row 5 failed. …` once.

The invariant has two parts:
- `tests::status::check` runs on every `write_status` in the test build. It splits the status into
  sentences and asserts that none repeats.
- `check_stops` runs in `join_status`.

Repairs put back:
- `change_notice` and `in_receipt` both out: the batch test failed **6 of 6**. Over the whole crate
  (47,556 statuses audited) the invariant also caught
  `refresh::tests::meanings::a_typed_value_belongs_to_the_cylinder_hole_as_it_was`, with
  "An entry drills into material … Up to Next would go through the part" said twice.
- `in_receipt` alone out: 6 of 6.
- `change_notice` alone out: 3 of 6.
- 16 other failures in that whole-crate run were my own setup: a relative `TMPDIR` for the disk,
  Recent and working-files tests. They are not counted.

Does it weaken anything? No sentence was removed that belongs to a second row. Two failed rows
with the same words (`tworows.py`) gave `Row 5 failed. 1 of 2 holes cut. …` once, beside the
receipt for Row 7. The invariant is stricter than the rule: two rows that are each truthfully
"1 of 2 holes cut" would trip it. That is a test that would fail on a correct status, not a test
that would pass a wrong one.

## 5. The two small ones

`step2e.py` was run on the new head, with 8 seat parts. The tilted mirror (`s2e-tiltz-mir-yz`) now
says "The mirrored copy meets the round face at a different angle from the seed". The other 7 are
the same as last round, and their lengths are written "0.707106781 mm" and "0.001 mm". The close
bores say "0.0001 mm" and "0.00005 mm".

Grep for old forms:
- `{:.9}` remains only in `drill_measure` itself, in the STEP import messages, and in test
  `eprintln`s.
- `show_number(angle)` remains at `patterns.rs:653`, but only as a test for 0 or 360.

The tests now write `format!("is {distance} mm …")`, which is Rust's display, not
`drill_measure`. That is right for the spacings in the table, but it is a weaker oracle than the
writer.

## 6. The kernel under the Holes

- `hole_copies.rs`: the n3 expectation went from `{spacing:.9}` to `{spacing}` (the one-writer
  ruling), and the table finishes at 3740.
- `review_r.rs`: `close_bores` likewise. A `TiltedMirror` seat was added, two cells, for the
  ruling on the tilted mirror.
- None of the changes is a kernel effect.

Close bores on the new head:
- `step3.py`: 40/40 MATCH, identical to this branch in my first replay.
- `step3c.py` (below the constant): identical. The copy is left out, "0.0001 mm".
- `step3d.py`: nested-close unchanged at 8996230.09. For the two lone Holes, Hole 2 still fails
  and the part shows 8998743.36, a single bore, the same as before. The probe read a passing
  "about" while the part settled, and I confirmed the volume afterwards with `look2.py`.

**No number moved.**

## 7. No loss of work

`replay6.py`, the 13 names:
- reopen and Save: **13/13 the same bytes**;
- every window volume equals its hand figure or last round's;
- the STEP export, reimport and volume gave the same numbers as last round.

The only differences are panel y positions (208 → 248).

## 8. The runs

| Run | Result |
| --- | --- |
| engine | 442 passed, 0 failed (39 binaries) |
| model `hole_copies` | 27 passed (table 3740), 1,116 s |
| model `patterns`, `holes_from_planes`, `review_h_grid`, `sketch_holes` | 63 passed |
| app, whole crate | 907 + 2 + 5 = **914 passed**, 0 failed, 3 ignored |
| `tools/gate/volumes.sh` | 39 bodies compared, all as recorded, exit 0 |
| `tools/gate/demos.sh` | **34 passed, 0 did not**, exit 0 |

## Probes not run, and why

- No hand figure for the pattern of a pattern (19 of 36, about 62020), nor for the Whole-body copy
  (108218.483). Their geometry is a turned and stepped union I did not work out in the time.
- Whole body ticked at once, before the row's final answer: not run. `side5.py` tried, but the
  check box is not on the panel until the pattern is made. It was ticked only after.
- Fillet after the final answer, and Chamfer at once on the d809f865 build: not run.
- `merge2.py`'s full exit table for G1: not rerun. `merge5.py` (Escape) and the app's own
  visit-table tests, under the invariant, cover the exits.
- `step3b.py` (the open-ended bores of the first replay): not rerun. `step3`, `step3c` and
  `step3d` were.
- No main binary with kernel1 was built. Main was compared at 1e01e088, before kernel1.
- G2 and G1 were put back only in the private copy (`mutant/bin4`). No other repair of this round
  was put back: the tilted-mirror order, `drill_measure`, `join_status` stops.
