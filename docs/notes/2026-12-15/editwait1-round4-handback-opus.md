# editwait1, round 4: the hand-back (the round 3 Opus engineer; 2026-12-14 23:52 to 2026-12-15 04:35)

The engineer's last message, as received. It worked on the trial, `trial/editwait1-port`
in `.worktrees/new/trialC`, which is the branch that merges (decision N-360).

## editwait1 round 4: report

Both closures are built, the new rows were red before and are green now, and every run passed. On branch `trial/editwait1-port`, worktree `/Users/edwardtan/git/solid-new/.worktrees/new/trialC`, head **3f7cec31**. I did not merge `main`. I found no third route of the class, so I built no new door. One door I did not probe is listed under "What I did not run".

**Commits, on 7702fd1f**
- `0408f3a0`: the new rows first, red on the code as it stood.
  - It also makes the view hear each press as the platform's `Event::MouseDown` and count it by the platform's rule. That count is fed to the old `Taps` rule, so it gives the same double click the platform's `tap_count` gave.
  - The tap rows confirm it: their red figures are the reviewer's (9 curves and 3675 mm³ where the control gives 8 and 3600).
- `6f6de5e6`: **A**, a typed field has one door.
- `40f9200a`: **B**, the view's double click is its own count.
- `28d6cb9e`: **C**, what is in hand now includes the key focus and the view's count. The harness draws the window.
- `13f10b08`: C again.
  - A Drag row now gives its press to the view first.
  - The `drive` helper stops on Refused.
- `3f7cec31`: the changelog piece, narrowed.

### A: one door for a typed field
- `commit_fields` now returns a `#[must_use] FieldCommit`: `Taken`, `Nothing` or `Refused`.
- Close and Quit now ask about a field in hand during the check even when the platform says the focus does not take text (`key_focus_takes_text() || field_in_hand()`).

**What each caller of `commit_fields` does on Refused**

| Where | What happens |
|---|---|
| `actions.rs`, `apply_action_batch` | the batch stops, whole |
| `actions.rs`, `property_actions` | Use Points is not started |
| `close_prompt.rs`, `request_window_close` | the window stays, no prompt opens, the text and its focus stay, the bar says the sentence |
| `file_commands.rs`, `allow_close` | Quit or the close is not allowed |
| `commands.rs`, `execute_command` (features, Plane, Use Pick, Pattern, Finish) | the command is not run |
| `main.rs`, `dismiss_dimension_inspector` | the inspector stays |
| `field_choices.rs`, `open_field_choice` | the choices do not open |
| tests: `dimension_edit.rs` ×3, `finish/tests.rs` ×6, `edit_gate/tests.rs` `drive` | each asserts the answer (`drive` stops on Refused) |

The guard is `tests::sources::every_caller_of_commit_fields_stops_on_refused`. It lists every call by file and function. It fails on an answer that is dropped (`let _`, or the call as a bare statement), on a caller not in its table, and on a table row that no longer calls.

Rows with no input that can reach them during the check:
- Use Points, the inspector and the choices exist only in part mode, or for fields that have choices. No check runs there.

### B: the double click is the view's own count
- `Taps` counts each press from its own time and place, using the platform's public `TAP_COUNT_TIME` and `TAP_COUNT_DISTANCE`, with a cycle of three.
- `forget` puts the count back to what it was before the refused press. A second `forget` does nothing.
- `events.rs` counts each press at `Event::MouseDown`. A touch is counted at FingerDown.
- `fe.tap_count` is no longer read.

**The readers of the view's double**
1. The end of a Line chain (`SketchClick.double`).
2. A label's double click with Dimension in hand (`SketchPick.double`).
3. In part mode, `target_at` on a double press.
4. In part mode, Inspect on a part.

The tree's and the text fields' double clicks are the platform's and are unchanged.

### C: what the table now reaches
- `in_hand` now includes:
  - which widget the key focus goes to: a field (named by what it shows), the size bar, the view, the prompt's Cancel, nothing, or another widget;
  - the view's tap count.
- To make the focus readable, the test window is drawn (1400×900) before a field is typed into. A field's focus is now only claimed for a drawn field. Before this round every area was empty, so round 3's focus checks were vacuous.

**Where each kind of row enters**

| Row kind | Where it enters | What is still given behind the real entry |
|---|---|---|
| Click and pick | the press reaches the view as `MouseDown` at its time | the click action itself, at the test's projection |
| Drag | its press reaches the view first | the drag actions |
| Close and Quit | the platform's `WindowCloseRequested` and `QuitRequested`, through `App::handle_event` | nothing |
| Buttons | their `Clicked` actions, with the field's `KeyFocusLost` in the same batch | the platform's own focus change |
| Field Return | the field's `Returned` action | — |
| Keys | `sketch_key` | — |

Why some rows still enter behind the real entry:
- **Clicks and picks:** the press is marked as handled, so the view makes no hit of it. A hit captures the press, and only the platform's own loop lets a capture go; without that every build waits for the release. My first attempt left the press unhandled and the runs hung on exactly that. Also, the view's camera does not match the test's projection.
- **Buttons:** focus moves only in the platform's loop.
- **Close and Quit after the answer:** the platform cannot say headless that the focus takes text, so in the test Close and Quit take no field after the answer, in the row and in its control alike. The hidden windows show the field being taken.

### New cells, red before
- **Field doors** (`edit_gate::tests::doors`, 7 rows): 6 of 7 red on 7702fd1f.
  - Close, clean document: the close went on (`closes true clean_close true`).
  - Close, unsaved, ×2: the prompt opened (`prompt Some(Asking)/visible`).
  - Quit, clean: the quit went on.
  - Quit, unsaved: it asked "Close again to discard them".
  - Extrude: said "Sketch 3 is already used by a feature…" instead of the refusal.
  - The button row was already green, because the batch entry closes it.
- **Double clicks** (`edit_gate::tests::doubles`, 3 tables × 36 cells): 5 red cells in each.
  - Line end after Undo, r=2 a=2: doubles [F,F] for [F,T]; 9 curves and 3675 mm³ for 8 and 3600; file not the control's.
  - Line end after Undo, r=2 a=3: 8 curves and 3600 for 9 and 3600.
  - Line end after Undo, also red: r=1 a=4, r=2 a=4, r=4 a=4 (on which press is the double).
  - Line end after Redo: the same cells, with 4275 mm³ for 4200.
  - Label with Dimension, r=2 a=2: the value never opened (it should open at the 2nd press); 3600 mm³ where the control gives 5400 (Length 1 = 18).
  - Label with Dimension, r=2 a=3 and r=2 a=4: opened at press 3 instead of press 2.
  - Every paused row was green before.
  - I ran the label table only once A was in. A does not touch the press path, and it shows the same 5 red cells when B is taken out.

### Each repair taken out alone, on content
- **A out** (`commit_fields` never answers Refused): doors 6 of 7 red.
  - Close and Quit as above.
  - Extrude: the field shows "12"; the 14 is lost.
- **Guard subject out** (Close drops the answer with `let _`): the guard fails with "close_prompt.rs:34 in request_window_close: the answer is dropped". Doors 3 of 7 red (the Close rows).
- **B out** (the round 3 rule): all three tables red, 5 cells each, with the same figures as before the repair. The viewport's `a_forgotten_press_is_not_a_tap` is red too. Round 3's single-refusal cell stays green.

The tree was restored after each put-back. The diffs are in `/private/tmp/claude-501/s/283008210176/scratchpad/editwait3/round4/putback/`.

### Hidden windows (release build of the trial)
All routes compare against their waited controls.

| Route | What happened | Result |
|---|---|---|
| Close, clean (once and twice), from cancel.py | Close during the check: no prompt, still checking, the 14 keeps the focus, the disk is unchanged. After the answer, Close opens the prompt; Cancel | 14.0 and 4200 mm³, sha 10b11b33…, the same as the control |
| Close, unsaved 16 (once and twice), from cancel-again.py | the same | 14.0 and 4200, sha d4dfa6cb…, the same as the control. The reviewer had 16 and 4800 |
| tap-effect, Undo | (2,2): 8 curves and 3600, the same as (0,2); the reviewer had 9 and 3675. (2,3): 9 and 3675, the same as (0,3); the reviewer had 8 and 3600. | as the controls |
| tap-effect, Redo | (2,2): 4200; (2,3): 4275 | as the controls |
| label-after, Dimension (n 0–2 × m 1–3) | the value opens at the 2nd accepted press for every n. m=2 gives 18 (sha 7667…), m=3 gives 12 (sha a508…), the same for every n | as the controls |
| label-after, field (n 0–2 × m 1–3) | every window ends at 14 (sha 10b11b…). The reviewer's n=2 m=3 window opened late and wrote 18 | as the controls |

37 windows in all. Every one was ended with `quit` (exit 0) and seen gone with pgrep. I chose only Cancel in a prompt. The scripts are in `/private/tmp/claude-501/s/283008210176/scratchpad/editwait3/round4/w/`. The reviewer's `fieldside` helper was not kept, so I rebuilt `driver` and `ready` from its uses.

### Runs
All at head 3f7cec31 except `edit_gate::`, which ran at 13f10b08: the only later commit is the changelog. All runs used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline.

| Run | Result | Seconds |
|---|---|---|
| Release build: `cargo build --release --offline -p solid`, then `-p solid-remote-client` | ok | 8 and 1 |
| `cargo test --release --offline -p solid --bin solid -- edit_gate:: tests::sources::every_caller` | 22 passed, 0 failed | 589 |
| `… -- sketch_tools:: savehand dimensions:: file_commands::` | 390 passed, 0 failed | 222 |
| `cargo test --release --offline -p solid-viewport` | 140 passed | 3 |
| Guards: `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 35 passed | 97 |
| Whole crate: `cargo test --release --offline -p solid --no-fail-fast` | 1381 passed, 0 failed, 2 ignored; integration tests 0+2+5 passed, 2 ignored; exit 0 | 10395 (the machine's load was 38 to 57) |
| `tools/gate/volumes.sh` | 39 bodies compared, all as recorded; exit 0 | 473 |
| `tools/gate/demos.sh` | 34 passed, 0 did not | 1421 |

### Still open (in the changelog)
- Every Undo and Redo makes the sketch wait for the check again (`gatefew1`).
- The remote `ui type` transient: text written into a second field shows until the panel is refreshed.

The changelog piece now says only the three worked cases (a waiting relation's pick, a value typed in Properties at every input that takes it, and the double click), with their figures and the Close behaviour.

### What I did not run
- **A second door, not probed:** `commit_reply_field` (`replies.rs`) takes a field's text without asking `commit_fields`. Its callers:
  - Save's `write_document`: Save is already refused at the command's door.
  - The file dialog answers.
  - Feature replies: these wait while a typed field has the focus.

  I found no route through it that loses the 14, and I built no door for it. It is worth a reviewer's probe.
- A deferred field exit replayed by `apply_deferred_field` while a check runs: not probed.
- The headless reach limits listed under C.
- I put the Close, Quit and feature-command repairs in A's commit rather than giving each a separate put-back.
- No private-copy rule-outs: every put-back was done in the tree, with nothing running.

### Housekeeping
- **Orphaned test processes:** two of my hung test processes outlived TaskStop. They were from the first attempt at the harness, before the press was marked handled. Both ended on their own at the round's 900 s limit, and I confirmed with ps that they were gone.
- **Final state:** the trial's tree is clean (`git status --short` is empty). Nothing of mine is running. The only `solid` process left is the owner's pid 53890, which I did not touch.
