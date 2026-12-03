# Review G: branch `uithread` (f782f236, 5cf2c5ed)

**Verdict: merge after two repairs.** (R1) While a dimension is solving on the worker, a
sketch key (Delete, Backspace, Return) must be held or queued like every other edit. When a
solve's answer is thrown away, what was queued behind it (Save, Quit, Undo, Finish Sketch) must
still run, or be refused in words. (R2) Input that arrives during a solve must be held and
applied afterwards, or refused in words. At present a second typed value, a click in the view
or tree, or a panel button is dropped silently.
The picking index, the section caps, Save on the file worker and the first display passed
every probe I ran. The two faults are both in the new dimension worker (`app/src/dimension_edit.rs`
and the gates it added).

Reviewer: Claude subagent (Opus 5.5), read-only, worktree `.worktrees/v017` at `5cf2c5ed`.
Clock: started 2026-12-02 18:57:58 PST, ended 19:25:44 PST (`date`).

## Findings, most severe first

No finding of data loss, corruption, crash or hang. No wrong geometry or wrong numbers shown.

### 1. CONFIRMED, wrong behaviour (high): a key edit during a solve silently cancels the Save, Quit and commands queued behind it

- Where: `app/src/dimension_edit.rs:183-186` (the answer is discarded with
  `return`, and `pending.after` is dropped with it); the same at `:199-206` when the worker
  fails. The hole that lets the document change is `app/src/main.rs:276`: KeyDown reaches
  `sketch_key` → `drawing_effect` → `delete_sketch_picks` / `backspace` / `close_with`, which
  edit the document at once. Other input is held by `actions.rs:20`, `commands.rs:35` and
  `replies.rs:40`, but this path is not.
- Scenario (test G4, below): a 80-curve sketch has an earlier unsaved edit (a rename). The
  person types 2.5 in Diameter 1 and presses Return. The solve goes to the worker. Return has
  put the key focus on the view. The person presses Delete, which removes the picked dimension
  at once, then presses Cmd+S, which is queued behind the solve. When the answer comes: the
  status reads "The sketch changed. Enter the dimension again", **the Save never starts**,
  the file on disk lacks the earlier edit, and the window is still modified. Nothing says that
  the Save was dropped. A queued Quit, Undo or Finish Sketch is dropped the same way. On `main`
  the UI thread was blocked, so these keys were applied in order after the solve and the Save
  happened.
- Observed: `G4 delete handled true ("Removed Diameter 5. …"); queued after the solve true;
  Save started false; disk has rename false; window modified true; d1 Diameter 1 = 2 mm; status
  "The sketch changed. Enter the dimension again"`.
- On the window: with the 500-curve fixture, the worker answered before the remote client's
  next key arrived, so the race did not show there. The test drives the same functions the
  key path calls. With 1,000 or 2,000 curves the selection of the sketch itself stalled the UI
  thread before the dimension could be reached (see the notes).

### 2. CONFIRMED, wrong behaviour (medium): input during a solve is dropped, not deferred

- Where: `app/src/actions.rs:20-23` (all actions except the toolbar's are thrown away while
  `dimension_edit` is set), `app/src/commands.rs:35` (`commit_fields` returns false),
  `app/src/replies.rs:40`, `app/src/dimension_edit.rs:107-108` (a second commit is reported as
  handled and dropped).
- Scenario (tests G1, G2): the person commits Diameter 1 = 2.5, then before the answer types
  3.5 into the same field and presses Return. After the answer, the document holds 2.5, the
  field shows "2.5" and the status says "Diameter 1 = 2.5 mm …". The 3.5 is gone, and nothing
  says it was ignored. The same happens to a value typed into another dimension's field. A click
  in the view (a line being drawn, a pick), a tree row, or a panel button during the solve is
  dropped too, as the code shows. On `main` these arrived late but in order.
- Observed: `G1 second commit accepted: false; reply Some(false); document Diameter 1 = 2.5 mm;
  field shows Some("2.5")`. `G2 … d2 Diameter 2 = 2 mm; field 2 shows Some("2")` after "4" was
  typed.

### 3. CONFIRMED from the code, cosmetic (tooling): the dimension timing trace never fires for a solve on the worker

- Where: `app/src/sketch_timing.rs:10-16`. `PENDING` is a `thread_local`. `sketch_timing::dimension()`
  is now called from `apply_field` on the `solid-dimension` thread (`app/src/fields.rs:103-105`),
  but `trace_sketch_frame` reads it on the UI thread. So for a sketch of 64 or more curves,
  neither `[sketch-anchor]` nor the "present" mark is written. A hidden-window measurement of
  the dimension path measures nothing.
- The solver comparison itself (`SOLID_SKETCH_COMPARE=1`) does still run on the path a person
  uses: it sits inside the engine's solver, on the worker. A mismatch panics on the worker,
  `spawn_reply` turns that into "The sketch worker panicked before solving the dimension", and
  `SOLID_SKETCH_COMPARISON_LOG` still records "mismatch". SUSPECTED: no gate exercises it
  there, since `app/tests/sketch_parity.rs` replays demos, and I found no demo sketch with 64 or
  more curves. To confirm, grep the demo fixtures for sketch sizes.

### Suspected

- S1 (cosmetic). The prepared drawing carries the picks and Show Marks captured when Return
  was pressed (`dimension_edit.rs:119-125`), and it is installed as is (`sketch_ui.rs:208-221`).
  If Escape clears the picks during the solve (this key is not held), the highlights come back
  with the answer until the next redraw. To confirm: a harness test with Escape during the
  solve that compares the composed display's picks to `editor.picked`.
- S2 (cosmetic). Sketch points on a Hole: if the selection or the revision changes while the
  face is being looked up, `take_hole_points` drops the request silently
  (`app/src/finish/hole_points.rs`, the first branch of `take_hole_points`). The status
  "Finding the sketch face" can stay up. To confirm: a harness test that changes the selection
  and then reads the status.
- S3 (cosmetic). `publish_scene` leaves out any body whose mesh is not yet packed
  (`crates/viewport/src/view.rs:1349-1352`). This is right for a first display. But when a large
  new mesh for a body that is already shown reaches `set_scene` directly rather than through
  the replacement mailbox, the body vanishes until it is packed. That happens for a failed
  feature's preview (`accept_failed_preview`) and for the history-row fallback in `accept_body`.
  A Fit pressed during packing also frames without that body. To confirm on the window: make
  a fillet fail on the 540k-triangle pattern grid and grab frames.

## Probes and results (a probe that passed is a result)

| Probe | Result |
| --- | --- |
| Differential pick: the indexed pick against the same view with an index that culls nothing (every query returns every triangle and segment). 8 meshes (cube; a 9x7 cube grid; `enclosure`, `flange`, `bracket`, `knob` from tools/gate/parts; `plate`, `handle-and-funnel` from samples, built by the display worker) x 12 configurations (Front, Top, Iso, orbited, perspective, Wireframe, Section in X, Z, Y and an oblique plane, a second body, a body moved and rotated by its matrix). Compared `pointer_target` (face or edge, point), Select Other's list and order, and `surface` | **PASS**: 50,364 pointer positions, 0 differences |
| The same on the engineer's 540,288-triangle pattern grid (3 configurations: Iso; perspective + Wireframe + moved + second body; Section) | **PASS**: 600 positions, 0 differences |
| An independent nearest-front-face scan written from scratch (no view helpers) against `surface` | **PASS** once the body's own unpadded `ray_box` (view.rs:890, unchanged from main) is applied too. Without it, 260 of 50,364 differ, all at exactly projected box corners. This is pre-existing, not this branch |
| Section turned through Top, Right and Top in one go on the 540k part (hidden window, real GPU), offset 15 | **PASS**: the frame taken at once shows only the last orientation's caps. A click at once picks a real edge. No cap of an earlier orientation was drawn or picked |
| Save snapshot: `save_snapshot().into_document().to_json()` against the live `to_json()`, and `prepare_save` acceptance, for all 53 .solid files in the repository and fixtures, as opened and after an edit | **PASS**: 106 of 106 identical |
| Worker dimension edit (`file_snapshot().edit_sketch` + `commit_sketch_edit`) against the in-place `sketch_set_dimension`, for up to 6 constraints of every sketch in all files: document bytes, result, undo name, Undo | **PASS**: 672 edits, 0 differences |
| G1: a second value in the same field before the answer | **FAIL**, finding 2 |
| G2: a value on another dimension before the answer | **FAIL**, finding 2 |
| G3: Undo before the answer | **PASS**: the edit is applied, then undone. One Undo, and Redo restores 2.5 |
| G4: Delete, then Save, before the answer | **FAIL**, finding 1 |
| G5: Finish Sketch, then Save, before the answer | **PASS**: the editor closes and the disk and the window both hold 2.5, saved and not modified |
| G6: values that cannot be solved ("0", "-3", "abc") and a large one ("1e9") | **PASS**: worded refusals, nothing changed, the field reverts. 1e9 is accepted as on main |
| G7: two worker edits in a row | **PASS**: two Undo steps, in order |
| G9: edit, then Save again while a Save is being written | **PASS**: the second Save is refused ("Saving ..."). The disk holds the captured revision, the window stays modified, and a third Save writes the newer one |
| Window G4 on the 500-curve fixture | Not reproduced: the worker answered before the next key. The test above stands |
| Threads, read: `spawn_reply` reports a panic. Every new receiver (scene packing, overlays, hole points, face sketch, dimension) handles `Disconnected`. Nothing is joined on the UI thread. No new clock wait in product code | PASS by reading. Not run with an injected panic |
| Staleness after a change | By construction: the pick index lives in the same `RenderMesh` as the drawn buffers and is keyed by the drawn mesh's pointer. Sections are keyed by the scene `Arc`, overlays by mesh pointer, hole points and dimensions by revision. The differential above shows that the pick uses the drawn mesh. Not driven on the window after an edit |
| Full release suite (`cargo test --release --offline --no-fail-fast`) with the probes present | **PASS**: 1,678 passed, 0 failed, 18 ignored (the extra ignored ones are my probes). An earlier run failed only the clock-check test, on my own mesh-dump probe (`recv_timeout`), which I then removed |

## Notes outside this branch

- Selecting a sketch of 1,000 circles in the tree blocked the UI thread long enough that the
  remote client's action timed out. With 2,000 circles, Quit waited 35 s for the UI thread
  ("ui_cpu=+4903ms … quit completed after 35.1s"). The changelog's "The window can still pause
  when first selecting a sketch with hundreds of curves" is true, but it understates this.
- view.rs:890 (body-level `ray_box`, unpadded) misses a triangle hit exactly at a projected
  box corner (see the probe). This is pre-existing and harmless in practice.

## Tests that should stay (at most six)

1. G4 (`probes/app_probe_g.rs` `g4_…`), turned into an assertion: after Delete and Cmd+S
   during a solve, the Save happens or the status says it did not.
2. G1, turned into an assertion: a second value committed during a solve is applied after the
   first, or refused in words with the typed text kept.
3. The differential pick test (`probes/probe_g.rs`, the `full_scan` helper) on `cube_grid` and
   one real display mesh, at a few hundred positions.
4. Snapshot Save bytes equal live bytes over the samples and fixtures (`probes/probe_g_save_snapshot.rs`).
5. Worker dimension edit equals the in-place edit, with undo (`probes/probe_g_sketch_edit.rs`).
6. G5: Finish Sketch and Save queued behind a solve both happen, in order.

Probe copies: `/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewG/probes/`
(`app_probe_g.rs` is the app module; `window_g.py`, `window_dim*.py` drive the hidden window;
`probe_g_dump_meshes.rs` dumps the display meshes the viewport probe reads from `meshes/`).
Frames: `window/section2/*.png`.

Worktree left clean: probes removed, `app/src/main.rs` and `crates/viewport/src/view/parts/tests.rs` restored, `git status` clean. No app left running.
