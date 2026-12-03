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


---

# Second pass (head `d8b70959`: merge `964acc9e`, repairs `f3b2cb6e`, `d8b70959`)

**Verdict: merge as it is.** Both first-pass faults are repaired, and both pass my own probes,
unchanged, in the harness and on the hidden window. The two new findings below are worth
repairing soon, but neither loses work or shows a wrong number:

- after a solve, held input is let out one item per frame, so a busy person waits;
- one misleading status line.

Nothing I ran found a way around the queue, a double replay, or a wait without end.
The thirty-run loops failed 0 times in every case: radius demo step, the two spherical Hole tests, and the two app tests that failed in the engineer's run unreported.

Clock: started 2026-12-02 20:48:32 PST, ended 2026-12-02 22:11:50 PST (`date`).

## What of the first pass is repaired

| First pass | Now |
| --- | --- |
| 1. A key edit during a solve dropped the queued Save, Quit and commands | **Repaired.** G4 PASS: Delete is held and applied after the answer, then the Save writes the earlier edit, 2.5 and the deletion; the window is not modified. On the window, with 1,000 circles: 2.5, Return, Delete, Cmd+S, then a remote `quit` (answered `{"ok":1}` at once). After the answer the dimension was deleted, the file was written (999 constraints, no Diameter 1), and the app quit by itself, with exit code 0 |
| 2. Input during a solve was dropped | **Repaired.** G1 PASS: 2.5 then 3.5 leaves 3.5, field "3.5". G2 no longer applies: the click on another label is itself held, so there is no second field to type into until the answer, and then label 2 is picked. A tree click, then the Marks box, during a 1,000-curve solve on the window: both replayed (Marks went off) |
| 3. The timing trace never fired on the worker | Repaired in the code: the worker returns `take_frame_request()` and the UI arms the frame (`dimension_edit.rs:186-189`). Not run |
| S1-S3 | The engineer says they are settled. I did not re-probe them. By construction, S1 is settled: Escape is now held and replays after the answer |

## Findings, most severe first

No data loss, crash, hang, or wrong geometry or numbers.

### 4. CONFIRMED on the window, wrong behaviour (medium): held input drains one item per frame, and everything waits behind it

- Where: `app/src/deferred_input.rs:74-92`. `wake_deferred_input` asks for one `NextFrame`, and
  `replay_deferred_frame` → `replay_deferred_input` replays exactly one item per frame.
  `input_is_held()` (`:54`) stays true while the queue is not empty, so every new key, click
  and worker reply (`hold_reply_signal`) is appended behind it.
- Scenario: a 1,000-curve sketch (the solve takes 10-22 s on this loaded machine). The person
  commits 2.5 and, while it solves, presses ArrowLeft 150 times (or holds it down: auto-repeat),
  then Cmd+S. The answer appears at 10.4 s, but "Saved" only at 20.4 s, **10.0 s after the
  answer**. For those 10 s every new input is held too, including a Save, a Quit, and the display
  worker's replies. A drag that emits a `MoveBy` or `SketchDrag` per mouse event during a solve
  would do the same, and it keeps the queue from draining for as long as the input arrives
  faster than frames.
- Repair: after the answer, replay the held items in one turn, stopping only where one item
  starts a new solve or waits for a file, rather than one per frame.

### 5. CONFIRMED on the window, cosmetic: a click in the tree during a solve ends with an untrue status

- Where: `app/src/deferred_input.rs:316-331` holds the platform's focus move as
  `After::Focus(Area(row))`. At replay (`:193-212`), the tree row's area has been redrawn and is
  no longer valid, so the status reads **"The focused control changed while solving the
  sketch"**. That replaces the solve's own answer ("Diameter 1 = 2.5 mm …") even though the
  person did nothing wrong and the click itself was replayed.
- Seen with an accessibility press and with a real mouse click on "Sketch 1" (500 and 1,000
  circles). Without the click, the status is the solve's answer.
- Repair: drop a held focus whose target is gone without a message, or say it only for a text
  field.

### Observation (not this branch's fault)

A long solve cannot be cancelled: Escape and Quit are held behind it. That is 10-22 s at 1,000
circles on this machine, and a 2,000-curve dimension solve was not timed. On `main` the window
froze for the same time, so this is no regression, and orbit, pan, zoom and `ui find` now keep
answering (0.04-0.15 s during the solve).

## 2. The queue itself: where input enters

| Entry | Now | Right? |
| --- | --- | --- |
| `handle_event` → `hold_window_event`: KeyDown, KeyUp, TextInput, TextRangeReplace, A11y actions (press, set value, replace text), MacOS menu commands | held, in order (A11y is recorded as handled at once, and its effect replayed) | yes |
| A11y SCROLL / SCROLL_INTO_VIEW | live | yes |
| Platform focus moves by the user (`KeyFocus`) | live, **and** replayed as `After::Focus` | intended; see finding 5 |
| QuitRequested (Cmd+Q, AppKit), remote `quit` (`After::RemoteQuit`), window close, menu Quit | held | yes. Remote quit and a close during a Save keep N-078's held quit (checked on the window: the app quit after the write) |
| Clipboard cut, copy and paste, IME, selection handles, OS file drop | refused at once with a status, and `refuse_injected_input` | yes |
| MouseDown, Move, Up, Scroll | live to the view (orbit, pan, zoom, hover; SketchHover handled live, Navigated skipped). Every resulting widget action is held as a batch, with the drawn mesh recorded, and a pick on a mesh that changed is refused in words | yes |
| Panel and tree actions (`apply_actions` → `hold_action_batch`), field exits (`hold_field_exits`, the text saved at hold time), toolbar commands (`command`, `execute_command`), sketch keys (`sketch_key`), label picks, field choices, Hole points, inspector and menu dismissal, close prompt, file dialogs, recovery's Save | held | yes |
| Timers (`working_timer`: the recovery snapshot reads the document; the recovery file worker) | live, read-only | yes |
| Worker replies: file, display, presentation, recovery (`handle_signal`) | the dimension answer is always taken. The others are held as one `After::Replies` (deduplicated at the back) while input is held. `finish_file` still runs while the queue drains, so a held Save or Quit is not stuck behind its own write | yes |
| The remote client | `act`, `type` and `key` go through the held paths; `mouse` goes through the live view and the held actions; `quit` goes through `RemoteQuit`; `ui`, `find` and `grab` are read-only | yes |

- **A Save or Quit waiting for ever?** None found. The solve waits on nothing. A queued write
  is finished by `hold_reply_signal` when the file worker signals. The queue waits for a file
  only when its front is not Close, RemoteQuit or Replies (`deferred_input_waits_for_file`).
  The window run of value, Delete, Save and Quit ended by itself.
- **Can it grow without end?** Only with input. Replies are deduplicated, and nothing replayed
  re-queues itself, because `replaying` makes `input_is_held()` false unless a new solve
  starts. But it drains one item per frame (finding 4).
- **Replayed twice?** Not found. Field exits are taken from the batch at hold time, and the
  batch replays with `fields_done = true`. A held accessibility press is replayed with `req = 0`.
  The focus is applied live and again at replay, which is intended.

## Probes and results, second pass

| Probe | Result |
| --- | --- |
| G1 a second value in the same field | **PASS**: 3.5 kept |
| G2 a value on another dimension | n/a now: the label click is held, so no field exists until the answer; then label 2 is picked, values unchanged |
| G3 Undo before the answer | **PASS** |
| G4 Delete then Save before the answer | **PASS**: saved with the rename and 2.5, not modified |
| G5 Finish Sketch then Save | **PASS** |
| G6 values that cannot be solved | **PASS** |
| G7 two edits, two Undo steps | **PASS** |
| G9 edit, then Save during a Save | **PASS** |
| N1 three values in a row (worker held by the test gate) | **PASS**: 4.5. Undo walks 3.5, 2.5, 2. Field "4.5" |
| N2 value, Delete, Save, Quit | **PASS**: the Quit is held. Disk: rename, 2.5, Diameter 5 deleted. Not modified; clean close |
| N3 value, Undo, Redo | **PASS**: 2.5. One more Undo gives 2, then nothing |
| N4 Finish Sketch pressed twice | **PASS**: the editor closes once with 2.5. The second press says "Select a sketch to edit" |
| N5 a tree row, then a panel button (window, 500 circles) | **PASS**: both replayed. Status: see finding 5 |
| N6 the worker made to fail (gate dropped) with 3.5 and Save queued | **PASS**: the failed edit leaves 2. 3.5 replays on a new worker, and the Save writes it. The failure's message is overwritten by the later ones |
| Window: value, Delete, Cmd+S, remote quit (1,000 circles) | **PASS**: the deletion and the write happen, then the app quits by itself |
| Window: 150 keys during a solve, then Cmd+S | **FAIL**, finding 4 (Saved 10.0 s after the answer) |
| Differential pick, same positions (meshes re-dumped at the new head are byte-identical) | **PASS**: 50,364 + 600 positions, 0 differences |
| New exact round-size inspection (`round_sizes::inspect_exact`) against the QR solve, 300 random circle sketches with free, single and duplicate radii | **PASS**: 0 differences |
| Selecting a sketch: 500 / 1,000 / 2,000 circles (hidden window) | **PASS**: `ui find` answered at once (slowest 0.11 / 0.19 / 0.04 s). Edit Sketch was offered after 0.01-0.51 s, with "Selected Sketch 1" and the right freedom (1,000 / 2,000 / 4,000), and the editor opened in 0.07-0.76 s. A person sees the sketch selected at once; nothing froze |
| A dimension solve at 1,000 circles | 10-22 s on this loaded machine, with "Solving sketch" shown. `ui find` answered in 0.15 s during it |

## 3. "Earlier radius-field and spherical-Hole failures passed on rerun"

What they were, from the engineer's logs:

- The "radius field" is not an app unit test. It is the demo `v0.1.1-checks.sh`, step "4 field".
  In `reviewG-validated-demos` it failed: `field 1 (radius) is "", expected "15"`. In the frame,
  nothing is selected after "press Cylinder 1; press Undo".
- The spherical Hole is `holes_from_planes.rs::up_to_next_does_not_nick_a_spherical_wall_behind_the_first`,
  which failed with `0.01: Exact geometry timed out. Try the build again.` in two of the
  engineer's runs.
- Not in the report: the same 20:18 run (after `d8b70959`, committed 20:10) also failed two app
  tests: `field_choices::…choosing_a_word_from_the_list_edits_the_field_as_typing_it_would`
  (`assertion failed: !app.take_menu_command`) and
  `measurement::…measuring_the_visible_cap_during_an_offset_change_survives_exact_replacement`
  ("Pick the first point to measure"). Both passed at 20:21. I looped them as well.

Thirty runs each, with full runs of the model's tests beside them (a fixed-count loop of three).
The machine was also loaded by other agents' test runs:

| Test | Runs | Failed | Beside it |
| --- | --- | --- | --- |
| `demos/v0.1.1-checks.sh` step "4 field" alone (a copy in `pass2/radius-step4.sh`, with a private data folder and no `kill`), hidden window | 30 | **0** | model runs 1-2, the spherical loop, and my window probes (20:53-21:03) |
| `holes_from_planes::up_to_next_does_not_nick_a_spherical_wall_behind_the_first` | 30 | **0** | model runs 1-5 (20:53-21:47), then other agents' builds only (21:47-22:11) |
| `up_to_next::a_tool_grazing_a_spherical_second_wall_never_nicks_it` | 30 | **0** | same |
| `field_choices::…choosing_a_word_from_the_list…` | 30 | **0** | model run 2 and the spherical loop |
| `measurement::…measuring_the_visible_cap_during_an_offset_change…` | 30 | **0** | same |

Five full model runs beside them: 531 passed, 0 failed each time.

Reading the spherical failure: the test builds with `MeshEngine::new().build` (`holes_from_planes.rs:101-103`), which has only the first allowance, 5 s of CPU (`crates/engine/src/mesh_engine.rs:16`, `:105`). Its message, "Exact geometry timed out", is that allowance running out. It does not come from the queue or the workers of this branch, which do not touch `solid-model` tests. The cause is an older weakness in the test: AGENTS.md says an exactness check uses the display worker's final answer, because a busy machine runs builds on its efficiency cores. That would explain a failure under the engineer's load, and none under mine. I did not reproduce it, so I did not compare with `main`.

The radius-field demo failure was not reproduced in 30 runs. Its frame shows nothing selected after "press Cylinder 1; press Undo". I could not tell from one frame whether the tree press was lost or undone. This stays open: "not reproduced in 30 runs under load", not "shown to be a race" and not "shown not to be".

Probe copies: `probes/app_probe_g_pass2.rs`, `probes/window_select.py`, `probes/window_g4quit.py`, `probes/window_drain.py`, `probes/round_sizes_probe_g.rs`, and `pass2/*.sh`. The worktree is clean and no app is running.

