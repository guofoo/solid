# Review R, fourth read of holes6 at 8bcd35f9 (no hand-back)

Reviewer R, read-only, in `.worktrees/tester` (detached at 8bcd35f9, built 12:13, `CARGO_BUILD_JOBS=6`).
Every window run was hidden, on a copy in my scratch folder, with its own data and lock folders.
Every app was stopped with `quit` and confirmed gone. Logs:
`/private/tmp/claude-501/s/283008210176/scratchpad/reviewR/logs/replay4`; probes in `.../reviewR/probes`.

## Verdict

**Not clean. One wrong number holds the merge.** It is older than this round (8b469dd5 has it
too), and it is a short repair. The one place is there and holds.

1. **A Mirror of a Linear Pattern of the review part leaves out a drill that cuts, and says it
   removes nothing.** Short repair.
   - The steps: on `over-deep-pocket`, Row 5 → Linear Pattern (13 mm, 3) → Mirror on the Right
     plane (`chain4.py`, 4 of 4 at once and after the final answer; the part
     `replay4/chain-Lin-Mir-quick-1.solid`).
   - Mirror 1 says "9 of 12 holes cut … At the mirrored copy, the hole at point 5 of its seed row
     lands where Linear Pattern 1 has already cut, and removes nothing more (under 0.0005 mm3,
     measured with the drill that cuts)".
   - Point 5 is the drill at x=6, mirrored to x=−6. Its disk (r 2) at y 15–20 lies partly outside
     the x=−7 drill and partly outside the pocket (x>−5). The part outside both is 1.501 mm² × 5 mm
     = **7.51 mm³**.
   - Hand figures: with every nominal drill, 63200 − 5·A = **62682.31**. With x=−6 left out:
     **62689.82**. The window shows "about 62690". So the drill is left out, and both the count
     (10 of 12, not 9) and the sentence are wrong.
   - 8b469dd5 gives the same 9 of 12 and "about 62690", so this is older than this round.
   - Where: the measurement of a coinciding copy, `Bindings::overlap` in
     `crates/engine/src/bindings.rs` (around line 1338), through
     `hole_copies::parallel_removes_material`.
   - The rule: a copy that lies partly over an earlier drill and partly over material is a cut.
     Measure it against the stock as built.
   - The cell: this part, Mirror of Linear Pattern, in `hole_copies.rs`, against the hand figure.

2. Low, a short repair. The settled-receipt invariant (`tests::status::receipt`, called from
   `publish_build_notices` in `app/src/replies.rs`) runs only when `self.s.file.is_none()`. A
   document that has a path is never checked, and the window always has one. On the window I
   found no lost receipt (below).

3. Low. **Save's "Saved …" is replaced by a build's notice that arrives after it.**
   - In `side4b.py edit-circ-save` it happened 2 of 2 times: "Saved …", then "Row 5: 1 of 2 holes
     cut …", then "Circular Pattern 1: 6 of 12 …".
   - In one of the twelve chain runs (`chain-Lin-Mir-final-2`), "Saved" was never seen at all.
     The file was written correctly, byte for byte the same as run 1, and my probe waited 900 s.
   - Nothing was lost, but the person is not told the save happened. Short repair: the notice
     path in `publish_build_notices` should follow a receipt that is not a row's (Save, Undo),
     not replace it.

4. Low, words. "Waiting for the body of Circular Pattern 1 before running the command" appears
   both with and without a final stop (`commands.rs` against the queued status).

## Part one: what was done against `holes6-followup-4.md` and N-116

1. **One body, decided in one place below the commands: the first way.** The Hole row's own
   build (`land` in `crates/engine/src/bindings.rs`) no longer refuses a row whose repeated
   copies remove nothing. The "makes nothing" error and the `repeat_seed` flag are gone, so the
   fresh build and the display build are the same build. A row that adds no new cut passes its
   placed input body on (`HoleLayout::passed_body`, used in `mesh_engine::lower` and
   `exact::recipe::lower`).
   - In the model, `tagged_solid_of` and `build_history` drop their "nominal seed" special case.
   - `app/src/patterns/source.rs` is deleted, along with its three `PatternResult` arms. The
     "cuts no hole" refusal now reads `hole_counts` of the one body (`patterns.rs`).
   - Every app caller (`mass_properties`, `parts`, `face_sketch`, `features`, `combine`,
     `export`, `planes`, `sections` and the others) asks `Engine::build*`, which goes through the
     same `land`. I found no caller with a second answer.
   - Added: `pending_command_body` (`deferred_input.rs`). A picking command pressed while its
     row's body is pending is held, and says "Waiting for the body of X before running the
     command".
2. **The timing table**: `app/src/visit/tests/body_timing.rs`. It walks the visit's own
   `TOOLS` (17) across 4 sources (Hole, Row, Pattern, Mirror), 3 cuts and 3 times: **612
   cells**. It drives the real display worker, waits on facts and `GATE_WAIT`, and asserts the
   same saved bytes and settled receipt in the three presses of a cell, as well as what was
   made. Loft and Sweep are cells that say they take no body.
3. **The settled status is the receipt.** In `refresh.rs` the edit status is now kept for every
   answer, not only when Undo is possible. `publish_build_notices` appends rather than replaces
   (`build_status`). Under test, `tests::status::receipt` asserts the prefix; see finding 2. Each
   table cell asserts it too.
4. **One opening, one name**: fixed on the window (`tworows.py`). Row 7 says "front", and
   Circular Pattern 1 at the copy turned 0° now says "front".
5. **The last two commits** (`e4a4304c`, `8bcd35f9`): when the first allowance (5 s) gives up
   on a drilled part, `MeshEngine::build` builds again under the last allowance (120 s), for
   every caller, not only the preview. What a person reads can therefore move from "about …"
   (approximate) to the exact figure on a slow machine, and a command on such a part waits
   longer. No number moved in my checks. The engineer's last logs were chasing timing cells
   where "the exact build stopped at its elapsed time limit" under load.

## Part two

### 1. Presses on the failed row's part
The part is `over-deep-pocket`, with Row 5 now "1 of 2 cut" and no longer failed.

| Tool | At once, or as early as the tree allows | After the final answer | Outcome |
| --- | --- | --- | --- |
| Chamfer (`chamfer.py`, `tools4.py`) | 10 + 3 | 4 + 1 | 18/18 Chamfer 1, about 62878.1 (the figure main gives), saved |
| Fillet | 3 | 1 | 4/4 the same refusal ("A 2 mm fillet reaches across the centre of this 2.000 mm radius rim."), which stays |
| Mirror (Right plane) | 3 | 1 | 4/4 made, 63074.336 = hand. Early ones said "Waiting for the body of Row 5 …" first |
| Linear Pattern | 3 | 1 | 4/4 made, 5 of 6, about 62898.1 (hand 62898.124) |
| Circular Pattern | 3 | 1 | 4/4 made, 6 of 12, 62823.009 = hand |
| Shell, Hole, Extrude Cut, Plane, Sketch on Face | 3 each | 1 each | each asks for its face or sketch, the same words every time; nothing saved |
| Measure, Section | 2 each | – | the same prompt every time |
| Export STEP (command line) | – | – | `seat-over-fillet` now exports 1 body without "without Row 4 (failed)", at the same volume, 17813.252 |

### 2. Chained repeats (`chain4.py`)
Each chain was run twice at once and twice after the final answer:
- Circular → Linear: 4/4 settled on "Linear Pattern 1: Circular Pattern 1 repeated 2 times … 19 of
  36"; last read's finding 2 is fixed.
- Linear → Mirror: 4/4 settled on Mirror 1's receipt (but see finding 1).
- Mirror → Linear: 4/4 settled on Linear Pattern 1's receipt.

### 3. Repairs put back
These were done in a private copy, `mutant/bin5`.
- **The one place out.** `bindings.rs`, `bindings/sketch.rs`, `repeat.rs`, `document.rs` and
  `history.rs` went back to 1255dc7b. `source::submit` stays gone.
  - The table, Row source only: **69 of 153 cells failed** (Some 33, None 36). They failed
    across 14 commands: Chamfer, Circular, Cut, Edges, Fillet, Hole, HoleEdges, Linear, Mirror,
    Plane, Revolve, RevolveCut, Rib and Shell, with 2 to 3 cells each per cut. By time: Pending
    14, First 14, Final 5 (Some).
  - On the window, Chamfer pressed early was made 1 of 3. The other two refused with "The
    selected body could not be built: Checking the input to Row 5", which stayed.
- **The wait out** (`pending_command_body` returns None): early Chamfer 3/3 and early Mirror 3/3
  were still made on the window. The one place carries it. I did not run the table on this build.

### 4. One step to the side (`side4b.py`, each twice; the two commands three times)
- **Spacing typed as 21, then Chamfer at once.** "Waiting for the body of Row 5", then Chamfer 1
  is made. The saved file has spacing 21 and Chamfer 1.
- **The same, then Undo while it waits.** Chamfer is made, then undone ("Undo creation of
  Chamfer 1"). Spacing 21 is kept, and nothing is lost. The input order is kept.
- **The same with Circular Pattern, then Save while it waits.** The Save is queued and written
  after the pattern ("Saving …", "Saved …"). The title is clean afterwards, and a reopen-save
  gives spacing 21 with Circular Pattern 1.
- **Circular Pattern, then Linear Pattern pressed at once.** 3/3: Circular Pattern 1 (6 of 12),
  then "Waiting for the body of Circular Pattern 1", then Linear Pattern 1 (29 of 36), about
  61874. The status settles on Linear Pattern 1's receipt.

### 5. No loss of work, no wrong number
- `replay6.py`, 13 names: **13/13 the same bytes**. Every volume equals last read's or its hand
  figure. The only change: `seat-over-fillet`'s Row 4 is "1 of 2 cut" rather than "failed" at
  the same 17813.252, and STEP no longer says "without Row 4 (failed)".
- Close bores: `step3.py` (40 cells) and `step3c.py` (6) are identical to the third read.
- Hand figures: Circular 62823.009, Linear 62898.124 and Mirror 63074.336 hold. Mirror of
  Linear holds 62682.31 against "about 62690": finding 1.

### 6. The runs, one at a time
Run one after another, 12:13 to 13:03:

| Run | Result |
| --- | --- |
| engine | 443 passed, 0 failed |
| model `hole_copies` | 28 passed, 943 s |
| model `patterns`, `holes_from_planes`, `review_h_grid`, `sketch_holes` | 63 passed |
| app, whole crate | **916 passed**, 0 failed, 4 ignored. This includes the 612-cell timing table and 47,914 statuses audited |
| `tools/gate/volumes.sh` | 39 bodies compared, all as recorded |
| `tools/gate/demos.sh` | **34 passed, 0 did not** |

## Probes not run, and why
- Draft: there is no Draft button in this build.
- Shell, Hole, Extrude Cut and Plane with an actual face pick on the window: the table's cells
  cover them, and I did not repeat them by hand.
- The table with the one place out over the Pattern, Mirror and Hole sources: time, about 43
  minutes per whole table here. I ran the Row source only. The engineer's own log
  (`holes6/h/worker-mut-out.log`) shows other sources, but I did not take it on trust.
- Put-backs of the receipt rule and of the final-allowance commits: time.
- No hand figure for the chained repeats (19 of 36, 29 of 36), nor for Chamfer (it matches main).
- Relatives of finding 1, only two tried, and both right:
  - A Linear Pattern (1 mm, 2) of Row 5, whose copy x=−19 partly overlaps the drill at −20:
    63117.378 = hand, 2 of 4.
  - A Mirror of Row 5 about x=−19.5, whose copy at −19 partly overlaps the seed drill: 63066.83 =
    hand, 3 of 4.

  So the fault needs a copy near two earlier cuts (a drill and the pocket). No wider search was
  made.
