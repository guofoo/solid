# `focusheld1`, the go-on before the review (N-643): the engineer's report (Opus), 2026-12-20

The hand-back as it came (its only copy), saved by the architect on receipt.

---

focusheld1, go-on before the review (N-643): all four items are done. Worktree /Users/edwardtan/git/solid-new/.worktrees/new/trialB, branch focusheld1, head d7f0fcaa. Times from `date`: started 15:31:59, ended 16:12:32. All the new and changed tests are green on the head, and nothing of mine is left running.

**My own finding first:** the coverage test's first form counted any click on param2 or param3 as a "click on a choice field", even in a form where that field has no ▾ list. Only two buttons showed up as unheld. Now a click counts only if the row's form shows the field's button, and the true list is six items, below.

## Item 1: a row that was not shown now says nothing

- New test: `tests::focus_held::every_field_button_and_site_is_held_by_a_shown_row`.
- It goes through the rows only until each of the following is held by a row that was shown and held (its `run` came back empty):
  - each of the 28 declared text fields;
  - each choice button, by Button and by Pressed;
  - each field with a choice button, by a Click, only where its form shows the button;
  - each of the 13 Sites.
- It fails and names whatever is left.

**What it turned red before I added any form** (committed red at 598627d7; run 15:34:41–15:35:50, ps=0, exit 101, 0 passed, 1 failed, 0 ignored, 60.56 s). Six items were held by no row:
- choice2 by Button, and by Pressed
- choice3 by Button, and by Pressed
- param2 by Click
- param3 by Click

What they are:
- **choice2 / param2** is the End of an Extrude standing alone. The old Extrude form's Extrude had been combined into a Cut, so its row never showed.
- **choice3 / param3** is a two-direction (grid) Linear Pattern's second Axis. No form had one.

Every text field and every Site was already held by a shown row.

**What I added** (cf19335f):
- The Extrude form is now an Extrude standing alone, so its End (param2 with choice2) shows.
- A new Grid form: a LinearGrid pattern, fields param0–param5.

## Table counts

| | Rows | Held | Red | Not shown |
| --- | --- | --- | --- | --- |
| Before (13:50 run, e19dd6ae) | 906 | 582 | 0 | 324 |
| After (16:06 run, head) | 972 | 642 | 0 | 330 |

The rows added by the Grid form account for the difference. The "not shown" rows remain; the new test is what now makes sure each item is held by some shown row.

## Item 2: an Extrude's End (done)

The table holds it (the new form above). Hidden windows on tab-500.solid (a scratch copy of the tracked part `crates/model/tests/builds-as-tag/tab-500.solid`), strays Backspace, Delete, F, W, Q, E, Cmd+Z:
- **By click:** param2 had the focus with "Blind". After the strays the field read "lind"; the part was untouched (rows and Depth 10, Draft 0 the same). After Escape the focus stayed on param2.
- **By its button reached by Tab** (from Draft): the focus was on "Choose end" choice2. The strays changed nothing.
- **Pressed with the mouse:** the list opened with Blind and Mid Plane (picture v-extpress/pressed.png) and the focus went to choice2. The strays changed nothing.

## Item 3: the Mirror's "Plane ▾" (done; a small guard)

- **The guard:** `field_choices::LIST_BUTTONS = [choose_mirror_plane]`, and `keys_held_by_choice_button` now checks those buttons as well as `CHOICE_BUTTONS`.
- **Its rows:** `tests::focus_held::the_mirror_plane_button_holds_the_keys`, by Pressed (list open) and by Tab (Tab reaches the button from Front plane). It checks the strays change nothing and the Mirror still waits for its plane.
- **Escape is different, as on main:** Escape closes the list and cancels the Mirror. The test only checks the part is unchanged after it.
- **Window (cd2-box.solid):** Box 1 selected, then Mirror, then the ▾ pressed. The focus went to "Choose mirror plane" and the list (Front, Top, Right) opened. After the strays: Box 1 there, Width 60, the bar still waiting, the list still open (picture v-mirror/strays.png). Escape gave "Mirror cancelled" and the part was unchanged.
- **Changelog:** it again names an Extrude's End, and has a new paragraph for the Mirror's Plane ▾ (d7f0fcaa).
- The toolbar's Tab stops are unchanged, as on main.

## Item 4: the two source guards

Run 15:53:47–15:59:18, ps=1, exit 101, 59 passed, 1 failed, 0 ignored, 326.94 s.
- **`refresh::tests::approx1::`:** all green.
- **`sketch_tools::relations::close_tests::worker::exits::`:** one red, `chain_commit_callers` (panic at `chain_exit_tests.rs:218:5`). I compared the two lists: the code has only `sketch_ui.rs sketch_command_result finish_sketch`, and the record has only `sketch_ui.rs sketch_command finish_sketch`. That is exactly fieldundo1's stale entry; nothing else is red, so nothing in either guard is mine. I did not touch it.

## Take-outs (each alone, then restored with `git checkout`; status clean after each)

| Take-out | What came out | Run | Result | Panic |
| --- | --- | --- | --- | --- |
| M | the Mirror guard | `the_mirror`, 15:40:06–15:40:17, ps=0 | exit 101, 0.43 s | `focus_held.rs:996:5`: "6 red: Pressed: Backspace changed the document, the selection ... Pressed: Backspace ended the Mirror: Deleted Part 1 (Box 1). Mirror cancelled ... Tab: (the same)" |
| F | the Grid form | `every_field_button`, 15:40:18–15:41:53, ps=0 | exit 101, 82.68 s | `focus_held.rs:928:5`: "3 held by no row that was shown and held: choice button choice3 by Button, choice button choice3 by Pressed, choice field param3 by Click" |
| X | the standalone Extrude form | `every_field_button`, 15:59:32–16:00:49, ps=1 | exit 101, 71.89 s | `focus_held.rs:928:5`: "3 held by no row that was shown and held: choice button choice2 by Button, choice button choice2 by Pressed, choice field param2 by Click" |

My first attempt at X, at 15:41:53, was refused by the count (ps=2) and not run. The "restored, green" check for all three is the final head run below.

## Runs (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time; ps = the count read before each)

| Time | ps | Run | Exit | Passed / failed / ignored | Seconds |
| --- | --- | --- | --- | --- | --- |
| 15:32:43–15:33:56 | 0 | `every_field_button`, first form (four items) | 101 | 0 / 1 / 0 | 50.38 |
| 15:34:41–15:35:50 | 0 | `every_field_button`, the finding above | 101 | 0 / 1 / 0 | 60.56 |
| 15:37:08–15:38:54 | 0 | `every_field_button` + `the_mirror` + `choice_fields_of_features` | 101 | 2 / 1 / 0 | 90.85 |
| 15:39:08–15:39:17 | 0 | `the_mirror` | 101 | 0 / 1 / 0 | 0.68 |
| 15:39:36–15:39:50 | 0 | `the_mirror` | 0 | 1 / 0 / 0 | 0.58 |
| take-outs | | as in the table above | | | |
| 15:53:47–15:59:18 | 1 | item 4 | 101 | 59 / 1 / 0 | 326.94 |
| 16:00:57 | 2 | the final run | refused, not run | | |
| 16:06:11–16:12:23 | 1 | `tests::focus_held::` whole, `tests::sources::`, the other six guards, `field_choices::` | 0 | 73 / 0 / 0 | 365.07 |

- The red Mirror runs: at 15:38 both strays-free routes were flagged only for Escape (it closes the list and cancels the Mirror); at 15:39:08 I confirmed Escape was the only key that ended the Mirror. The test now allows Escape to do that, as on main, and checks only that the part is unchanged.
- **Build:** `cargo build --release --offline -p solid`, 15:42:00–15:42:07. The remote client was not rebuilt; its code did not change.

## Windows

All hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a scratch part, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`. Each was ended by the remote client's quit and confirmed gone ({"ok":1}).

| Window | pid | Opened | Ended |
| --- | --- | --- | --- |
| v-extend | 52539 | 15:42:36 | 15:42:37 |
| v-extbtn | 52592 | 15:42:37 | 15:42:38 |
| v-extpress | 52644 | 15:42:38 | 15:42:39 |
| v-mirror | 52922 | 15:42:51 | 15:42:52 |

## Not run

- The whole app crate.
- The other 15 filters of the 24-filter guard list in N-644; I ran the seven guards and the two named here.
- `dimensions::` and the other modules from the last round; their code is unchanged since.
- The demos, for the same reason.
- The Mirror's Tab route in a window (the test covers it).
- A visible GPU window.

## git log --oneline b5dc19e9..HEAD

```
d7f0fcaa focusheld1: the changelog names an Extrude's End and the Mirror's Plane button, as the table and a window now hold them
cf19335f focusheld1: an Extrude standing alone and a grid pattern in the table; the Mirror's Plane button holds the keys as a choice field's does (N-643)
598627d7 focusheld1: the table holds every field, choice button, choice click and site by a row that was shown and held, red before the forms are added
```

## git status --short

(empty)
