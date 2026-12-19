# Review CD of fieldundo1 at `91774552`: the Codex reviewer's report

Handed back on 2026-12-19 at 00:58; saved here at once. Kept as it came.

---

Not clean because a refused Apply Row loses the previous value from field Undo on the head, and the changelog and refusal test say it survives.

## Review CD of `91774552` against `1fb6c961`

**1. Refused Sketch Row creation.** In `length.solid`, edit Sketch 1, draw a circle, select it and open Sketch Row. Type Spacing `14.271`, select all and type `oops`. Click Apply Row. Both builds say “Enter a length for Spacing” and move focus to the Apply Row button. Click back in Spacing, press Cmd+Z, click Apply Row and save.

| Separate trials | Base | Head |
|---|---|---|
| Spacing `14.271` → `oops` | Undo recovered 14.271. Saved two circles 14.271 mm apart. | Undo left `oops`. Refused again. No row saved. |
| Count `4` → `1` | Undo recovered 4. Saved four circles. | Undo left 1. Refused again. No row saved. |
| Direction `X` → `Q` | Undo recovered X. | Undo left Q. I retyped X before applying. |

The invalid text survives. The earlier valid entry must be reconstructed on the head. I found no new corruption of a saved part. Pressing Cmd+Z **before** returning to the field undid the circle on both builds, with “Undo Circle” in the bar. Redo restored it.

`unheld.rs:56` sends a synthetic button action without the focus transfer. That makes `law_u_g_a_refused_entry` at line 384 pass. The real press and remote button action both moved focus. On re-entry `panel_text.rs:351–353` clears history. Test the actual focus transfer and preserve the refused visit if Apply is meant to keep Undo. Correct `CHANGELOG.md:120–121`. Evidence is in `loss-*.log`, `rowfocus-*.log`, `direct-*.log` and the `invalid-copy_*/refused.json` snapshots.

**2. Existing Sketch Row with unchanged settings, both builds.** On the same sketch make a row of 3. Select the original circle, type Count 4, replace it with 3, click Apply Row and see “The sketch pattern already has these settings.” Return to Count, Cmd+Z, Apply Row, Save. Both wrote 4. The unchanged-layout return at `sketch_copies/panel.rs:174` leaves the old history available. Simply visiting Spacing and coming back also recovered 4. After a successful change to 4, the head kept 4 and the base reverted to 3. See `existing-*.log`.

**3. Disabled placement, both builds.** In `hole.solid`, select attached Sketch 3 and Tab from Name through Use Pick. All six disabled fields accepted `55` and in-visit Undo. X could display 55 after Return with no star while the saved X stayed 5. Tab away and back before Cmd+Z and the base showed 5 while the head kept 55. Save left the entire file unchanged. Accessibility focus on the disabled control was refused. See `disabled-*.log` and `side-*.log`.

## What held

All five rounded fields reproduced the fault on the base by **Return, Tab, click away and Cmd+S**. I returned to the field, pressed Cmd+Z and Return, then checked the saved file. All 20 head cases kept the first edit. The last four edits removed the final displayed digit.

| Document and field | Stored | Typed or left | Base saved | Head saved |
|---|---:|---:|---:|---:|
| angle, Angle | 359.9999996 | 11 | 360 | 11 |
| two, Box 1 X | 2.123456789 | 2.12345 | 2.123457 | 2.12345 |
| hole, Diameter | 5.123456789 | 5.12345 | 5.123457 | 5.12345 |
| length, Length 1 | 19.987654322 | 19.98765 | 19.987654 | 19.98765 |
| many, worker Diameter 1 | 2.123456789 | 2.12345 | 2.123457 | 2.12345 |

Angle started at 48,000 mm³. The base ended at 72,000 and the head at 35,854.874. Appending and erasing 1 in Box 1 X, then using Cmd+Z and Return in Box 2 X, saved 2.1234571 on the base and kept 2.123456711 on the head.

In `two.solid`, type 3, erase it, type 2 in Fillet Radius, leave, return and undo twice. The base saved 3 mm and the head 2. Count belongs to Linear Pattern. Prefix 3 with 1, erase the 1, leave, return and undo once. The base saved 13 copies and the head 3. In `length.solid` I erased 7 in Line size. After returning and undoing, the base saved a 7 mm segment. The head kept the field empty and used the clicked endpoint (9, 3) from the origin.

## Probes

**(a)** In 175 harness cases per build, select-all typing, Undo, Redo, paste, cut and composition from `e` to `é` worked within one visit. The panel gate kept refused 145 and its Undo to 14. In the real forms, Return on Radius −1 or Count 1 left the refused text and an explanation, with focus gone. On re-entry the head kept −1 or 1 through Undo, the base recovered 2 or 3. Cmd+S after refused −1 restored 2 with “Entry not applied” on both. The changelog’s claim that unapplied text stays needs that qualification.

**(b)** In `two.solid`, add Sphere 1 and focus Name. Empty Undo and Redo kept all three items on both builds. Outside the field, Undo removed the sphere and Redo restored it.

**(c)** Four harness focus routes across 175 cases per build left text, document revision, modified state, Undo availability and disk contents unchanged. 166 compared saved output too. Nine forms used state and disk snapshots, including already modified fixtures. Hidden-window visits and Save also preserved bytes and showed no star or Undo step, including both M4 countersink slots, the grid fields, Section and the feature forms.

**(d)** Window loss parks focus and can commit a property. With Angle 12, focus returned, document Undo was available and field Undo left 12 on the head. The base showed 360. In the close-prompt harness I entered X 47, cancelled close, returned and undid. The head saved 47 and one document Undo restored 2.123456789. The base saved 2.123457 and failed the single-step check. Edit Sketch kept the name Widget. Accessibility replacement of 17 by 18 undid to 17, redid and saved 18. During a worker solve of 2.5, a queued replacement of 3.5 followed by 1 gave 3.51, undid to 3.5 and redid to 3.51 on both builds. Save wrote 3.51. Exactly two document Undos restored 2.5 then 2.123456789. In the driving-dimension harness both builds kept the pending Width 47 separate from the driver’s 60. Typing 51 in the driver undid to 60, redid to 51 and saved 51.

**(e)** Making a row and reselecting its circle left Count 3 on the head. The base’s next Undo and Apply saved 2. Switching between Hole 1 and attached Sketch 3 in the window committed 19 to each of Hole 1’s six placement fields on both builds. Sketch 3 stayed put. Forcing both binding directions under focus for all five copy and six placement fields gave 22 single resets, no second break, and working Undo and Redo on new typing. A direct harness selection bypassing the window’s commit left the stock unchanged on both.

**(f)** The guard caught a direct second TextInput template, a nested uniquely named field and another app file’s script block. It passed a template derived from Field, a qualified TextInput, an anonymous field, a runtime child ID, a nested duplicate of Name and a field merely mentioned in a function publishing another field. These were scanner inputs. I found no omitted declaration among the current 28. See `guard.log` and `guard2.log`.

**(g)** For 1,000 key-down/text/key-up triples the head ran the visit check 3,000 times. Name added 3,000 current-focus checks, 12,000 bound lookups and zero list lookups. Grid Second Spacing added 3,000, 12,000 and 27,000 respectively. Including the old scan, grid lookups rose from 8,000 to 50,000. Name totals were 22,000 and 23,000, with different hash iteration orders. For 1,000 field drag moves the head added 1,000 current-focus checks and no scans. The 15 entries are an upper bound.

**(h)** The conflict harness changes a file on disk, gives the in-memory document a sphere, opens the copy field by synthetic action, types a private path, and compares the copy bytes and existence of `copy.solid` and `copy.solid1`. It covers four simulated focus routes and four Undo/Redo sequences. It does not independently verify the original’s bytes, every possible stray path, native focus or a system dialog.

## Runs and take-outs

Release, offline, four build jobs and four test threads. Seconds from `date`. P/F/I means passed, failed, ignored.

| Run | Exit | P/F/I | Seconds | Panic or result |
|---|---:|---:|---:|---|
| Seven requested module filters | 0 | 178/0/0 | 2373 | Passed |
| Seven guard groups | 0 | 44/0/0 | 111 | Passed |
| Remove exit break | 101 | 0/1/0 | 37 | `visits.rs:971` 20/48 faults, X 0 for 2.5 |
| Remove bound visit start | 101 | 0/1/0 | 18 | `visits.rs:497` 100/432 faults |
| Remove binding break | 101 | 0/2/0 | 9 | `visits.rs:548,596` X 2.1234571 and Depth 1001 |
| Empty UNHELD | 101 | 1/3/0 | 22 | `sources.rs:503` four missing, `unheld.rs:342,410` 40/144 faults and stale 2, 3 |
| Omit feature_pick_count | 101 | 0/2/0 | 21 | `sources.rs:503`, `unheld.rs:342` four writes of 13 for 3 |
| Remove refusal exception | 101 | 0/1/0 | 8 | `doors.rs:298` 145 for 14 |

Private probes used the archived tree. Two initial compile failures (exit 101 after 15 s and 11 s) came from my Debug formatting of Field. I corrected it. The combined window-focus runs gave base 5/1/0 in 68 s and head 6/0/0 in 60 s. I interrupted one private replay driver that dispatched actions before focus settled. The corrected isolated runs passed 5/0/0 each in 49 s on base and 21 s on head. The final driver and transfer runs passed 1/0/0 on base in 47 s and 2/0/0 on head in 39 s. The known N-461 failures did not appear.

## Limits and state

I did not switch macOS apps, use the system clipboard or a native IME, exercise native dialogs, or open a real conflict prompt. Window focus, close, driving dimensions, clipboard, composition and solve replay used harness events. The four harness routes share focus primitives. I did not physically traverse every field by every route. Choice clicks can open menus, and a direct click and one Tab from Spacing did not enter Direction. I used accessibility focus there. I retried Count via Spacing, and recreated the circle after a missed pick on reopening. I did not compile the guard mutations, time CPU, measure viewport drags, or run the architect’s merged suite, demos, volumes or kernel tests.

Reviewed 00:03:08–00:57:50 PST on 2026-12-19. 108 hidden private windows, 47 base and 61 head. All received remote `quit`, exited 0 and were confirmed gone by `pgrep`. PIDs are in `windows.tsv`. No commits or worktree edits. `git status --short` was empty.

