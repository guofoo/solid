# toolwrap1: the hand-back (a fresh Opus engineer; 2026-12-14 21:45 to 2026-12-15 06:40)

The engineer's last message, as received. On branch `toolwrap1` in
`.worktrees/new/trialB` (decision N-357).

## toolwrap1: report

The toolbars now wrap, and every button is whole and pressable from 240 points wide. The first version broke four demos. The second round fixes that, but it needed small changes to four demo scripts, which you should look at before merging (see "What changed and where", point 4). Final head on `toolwrap1`: **958a266b**. That commit only merges main's notes (536ba0d9) into 087ebe9f, so the code is identical to 087ebe9f. Every final run below was on 087ebe9f. The tree is clean and no app of mine is running (checked with pgrep). Nothing was changed under `vendor/`, engine, model or `docs/notes/`.

### The table, before and after
Measured on real hidden windows, 820 high, widths 1 and 20 to 1400 in steps of 20. Main's build is `measure.py` label `before`; the final build is label `final`. Counts below are whole / cut / off.

**Before (main 3ef2c71c):**
- Every button is whole only from **1300** (from 1320 in a face sketch).
- **Part at 760:** 40 / 2 / 15.
  - Fit and Union are cut.
  - Off the window: Front, Back, Top, Bottom, Right, Left, Iso, Perspective, Section, Shaded Edges, Shaded, Wireframe, Cut, Intersect, Plane.
- **Part at 1000:** 52 / 1 / 4. Perspective is cut; Section and the three display buttons are off.
- **Sketch at 760:** 40 / 3 / 23.
  - Same top row as part, plus Centre Rectangle cut and Point off.
  - Extrude through Hole are off.
  - Sketch Row is cut; Offset, Sketch Mirror and Revolve Cut are off.
- **Sketch at 1000:** 56 / 2 / 8.
- **Face sketch at 760:** 40 / 3 / 26 (also Convert, Replace Reference and Release Reference off). At 1000: 54 / 3 / 12.
- Section, Plane, Mirror and Delete states look the same as part.

**After (final build):**
- Every control is whole at 760, 1000 and 1320 in every state:

  | State | Controls | All whole from |
  |---|---|---|
  | part | 57 | 200 |
  | section | 62 | 200 |
  | plane | 61 | 200 |
  | mirror | 62 | 200 |
  | delete | 59 | 220 |
  | sketch | 66 | 200 |
  | face sketch | 69 | 240 |

- Where the view's top sits:

  | State | 760 | 1000 | 1320 |
  |---|---|---|---|
  | part | 189 | 155 | 121 (main's) |
  | section, plane, mirror | 229 | 195 | 161 |
  | delete | 245.2 | 195 | 161 |
  | sketch | 257 | 223 | 121 |

- The view's bottom stays at 779.
- At 1320 and 1400 every control's rectangle is main's in all seven states, with one exception: in the face sketch at 1320, Extrude through Hole stand **2.96 points left** of main's. Main's row had run about 3 points into the bar's right margin.

### What changed and where
1. **`app/src/layout.rs`**
   - `Toolbar` is now a wrapping, fit-height row.
   - New `ToolRun` groups (Fit, with the parent as the maximum width) keep runs of buttons together; new `ChoiceBar` is used for `mirror_choice` and `plane_choice`.
   - The top row became `file_run` + `view_run`, spread apart. The part's bars are split into `shape_run`/`plane_sketch_run` and `profile_run`/`finishes_run`/`combine_run`. The sketch bar is `draw_run` + `feature_run`, and `part_sketch_bar` is a `ToolRun`. The `Filler`s are gone.
   - `part_ready`, the words about the part's edges, now has a fixed room: 167 wide (the width of "Pick a support edge or face") and 34 high. A longer sentence takes two lines in it (line spacing 1.1).
   - New `WRAPPING_BARS`, plus `hold_toolbar_rows`, `settle_toolbar_rows` and `set_toolbar_rows_held`. From a press, or a sketch gesture's first corner, until the release and the end of the gesture, the visible wrapping bars keep the height they were drawn with.
2. **`app/src/main.rs`**
   - Two new fields: `pointer_held` and `toolbar_rows_held`.
   - `handle_event` calls `hold_toolbar_rows` first and `settle_toolbar_rows` last, on every path. `hold_window_event` no longer returns early.
3. **Tests**
   - New `app/src/tests/toolbar_wrap.rs`, its fixture `toolbar_wrap/main_1320.txt` (main's rectangles at 1320, 436 lines), and `mod toolbar_wrap` in `app/src/tests.rs`.
   - `app/src/commands/tests.rs`: the button-name walk now goes into the nested runs. Its expected lists are unchanged.
4. **Demos** (please review):
   - `view_click` in v0.3, v0.8 and v0.10, and `top_click`/`top_double_click` in v0.12, now call `find_view` before each click.
   - v0.12 takes its `hole-rim` picture after Circle is chosen.
   - Why: in a sketch on a part at 1320, Circle's caption "Diameter" needs a second toolbar row, so the view legitimately moves down 34 points. On main the toolbar ran off the right edge there, Hole first.
5. **`CHANGELOG.md`**: a piece under v0.34.6 plus a "Still open" list. The merge conflict with main's rectsize1 piece was resolved by keeping both.

**Why there was a second round:** the full demo run on the first head (1fb2c029) failed v0.3, v0.8, v0.10 and v0.12. In a sketch on a part at 1320, two things changed the toolbar's row count and moved the view under the demos' clicks:
- the edge words changing ("Checking support edges", "Part references need an exact support body");
- the size caption changing ("Diameter", and "Length / angle" between the corners of a line).

The fixed room for the words and the hold through a gesture fix the cases that need no user action. Choosing Circle still moves the view, which is why the four demos were changed.

### The table test (`tests::toolbar_wrap`, 6 tests)
- **Width table:** 10 states × 59 widths (240 to 1400) = **590 cells**. The states are part, section, plane, mirror, delete, sketch, and a face sketch under each of its 4 sentences. Each control must be:
  - counted and in order;
  - whole on the window, at its own size;
  - above the view, overlapping nothing;
  - with the view ending at 779;
  - at 1320 and above, where main has it;
  - in rows that one row holds on main, unmoved.
- **Click table:** a real press and release through `App::handle_event` at the centre of every control, at 760 and at 240, compared with that control's own action on a twin window: **1286 cells**.
  - The centre must be on the window.
  - The seven file-panel commands are press-only.
  - A click on the section plane field opens its list (N-077).
- **Held pointer:** in a face sketch at 1200, the reference buttons arrive while the pointer is held; the view stays put until the release, then moves down 34.
- **Line gesture:** in a face sketch at 1320, the view holds from the first corner until Escape while the caption reads "Length / angle".
- **Edge words:** the four sentences move no control and not the view, at any width.
- **Pick at 760:** a real click on a sketch circle at its 760 position picks it; the point where it was drawn at 1320 picks nothing.

### The put-backs
Each was run on the final code, edited in the tree only while nothing else was running, and restored with `git status` confirming. Logs are in `putback/`.
- **Wrapping removed** (`wrap: false`):
  - Width table: **540 of 590 cells fail**. Part, Plane, Mirror, Sketch and Delete fail 53 of 59 widths each (only 1300 to 1400 pass); Section and each face sketch fail 54.
  - At 760 the failing part buttons are the view buttons, Perspective, Section, the three display buttons, Union, Cut, Intersect and Plane.
  - Click table: **697 of 1286 fail**, for example "view_front: its centre x 778.2 is off the window".
  - The pick, held-pointer and line tests fail too.
- **Hold calls removed:** the held-pointer test fails ("the view moved under the held pointer": top 155 instead of 121) and the line test fails.
- **Only the gesture part of the hold removed:** the line test fails.
- **Fixed room for the words removed** (main's label back): the words test fails and the line test fails. The width table still passes.
- **Room widened to 170** (main's natural width with its right padding): everything passes. So that number is not load-bearing between 167 and 170. An earlier padding put-back, run before the room was fixed, failed one cell (face sketch at 1320).

### Pictures
In `/private/tmp/claude-501/s/283008210176/scratchpad/toolwrap1/look/`: before/after/final, part and sketch, at 760, 1000 and 1320. The before pictures are from the real hidden window on main.
- **1320:** final and main's are byte-identical for both part and sketch (checked with `cmp`).
- **760:**
  - Part has 5 rows: the top row in 2, shapes in 1, operations in 2. Union, Cut, Intersect and Plane are on their own row, and a 1-point separator leads it (Union at x 19).
  - A sketch has 7 rows.
  - Every button is whole and the box is drawn lower.
- **1000:** part has 4 rows; the sketch's relation bar puts Revolve Cut alone on its second row.
- **Two-line words** (`final-fixed-face-1320.png`, from the v0.22 demo): "Fixed sketch: no snaps or / dimensions to the part" sits whole on two lines. The toolbar holds one row and Hole is on the window; on main this state ran off the right edge.

### Runs
All runs at 4 threads; times are from `date`.

| Run | Head | Time | Result |
|---|---|---|---|
| Toolbar tests | first head | 22:27–22:29 | 4 passed, 125.16 s |
| Guards (`tests::seam`, `tests::clocks`, `tests::temp_places`, `tests::sources`, `tests::new_features`, `tests::window`, `tests::demo_lines`, plus `refresh::tests::bar_fit`, `bar_history` and the commands toolbar test) | first head | 22:34–22:37 | 53 passed |
| Whole crate, `cargo test --release --offline -p solid --no-fail-fast` | 1fb2c029 | 22:37:20–00:32:29, 6909 s | 1363 passed, 0 failed, 2 ignored |
| `tools/gate/demos.sh` | 1fb2c029 | 00:32–01:50, 4648 s | **30 passed, 4 did not** (v0.3, v0.8, v0.10, v0.12) |
| The four demos, after the fixed room for the words only | | 01:55–02:55 | **0 passed** |
| The four demos, after the gesture hold and the demo edits | | 03:05–03:06 | 3 passed; v0.12 failed its pixel check |
| v0.12 again, with the hole picture moved | | 03:06–03:07 | PASS |
| Toolbar tests + guards, final code | | 03:07–03:10 | 59 passed, 0 failed, 201.80 s |
| Put-backs | | 03:11–03:22 | as listed above |
| **Whole crate** | **087ebe9f** | 03:25:42–06:19:45, **10443 s** | **1372 passed, 0 failed, 2 ignored** (other binaries: 1 ignored; 2 passed, 1 ignored; 5 passed) |
| **`tools/gate/demos.sh`** | **087ebe9f** | 06:20:04–06:36:14, 970 s | **34 passed, 0 did not** |
| **`tools/gate/volumes.sh`** | **087ebe9f** | 06:36:29–06:38:49, 140 s | 39 bodies compared, all as recorded |

### What I did not do
- No least window width is set. I propose about 480 points for 820 high: below that the two side panels take the whole width and the view is gone. Every button stays whole down to 240 (200 for most states); below that the rows run past the bottom of the window.
- The Delete question, the recovery offer and the status bar still keep one row.
- A separator can lead a wrapped row.
- No overflow menu, no smaller buttons.
- The demos v0.4, v0.5, v0.7 and v0.11 still read the view only once at start; they pass.
- barfit4 is not on main yet. `refresh::tests::bar_fit` (16 tests) and `bar_history` (2) pass on this branch and I changed nothing in `refresh.rs`, but I did not run them against barfit4's branch.

### Where the code does not quite meet the law
- **"Every button on the window at every width"** does not hold:
  - below 240 points wide at 820 high;
  - while a pointer is held, or a sketch shape is being drawn, if the toolbar needs another row meanwhile. During a line in a face sketch at 1320, Extrude through Hole sit clipped under the first row until the line is done.
- **"At 1320 the frame is main's"** does not hold in a face sketch: Extrude through Hole are 2.96 points left of main's there. Also, choosing Circle in a sketch on a part at 1320 gives the toolbar a second row, so the view moves down 34 until another tool is chosen. On main, Hole was off the window in that state.
- The demos assumed the view never moves within a run; four of them were changed to read it at each click.

Scratch files (`measure.py`, `pictures.py`, the before/final tables and raw JSON, `putback/`, logs) are in `/private/tmp/claude-501/s/283008210176/scratchpad/toolwrap1/`.
