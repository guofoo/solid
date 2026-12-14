# `savehand1`, the last round: the engineer's hand-back (Codex), 2026-12-13, ended 22:50

The engineer's final message (report3.md), word for word. The round's message:
`savehand1-last-round-message.txt` (decisions N-307, N-312). Head `1a612247` (it holds
`main` at `c9788dd0`: `smalls2`, not `approx1`). What followed: a trial merge with `main`
as it is now and review AX's second look (`review-ax-savehand1-second-look-message.md`).

---

**savehand1 · 1a612247 · N-307**

**1,311 app tests and all 34 demos passed.** I merged `main` at `c9788dd0` and resolved four conflicts.

- `CHANGELOG.md` combined our Save entry with main’s revised Sketch on Face heading and removed the obsolete Save caveat.
- `fields.rs` kept main’s row piece and dropped our Save flag.
- `layout.rs` kept main’s status box, ground and hint in place of our named bar and filler. Save retains its field-focus handling.
- `refresh.rs` kept main’s fitting, lifting and hint allocation. Our fixed height, negative padding, line cap, hidden hint and separate message writer are gone. Save uses the shared receipt and `status_text()`. Deferred input preserves the receipt when a build answers immediately.

**Regression held.** New v0.33 cells leave the pointer over the second corner and check the bar after redraw. On a private `1cd889f2` build, Line showed “2 corners…” and Path showed “Path: click the corners…” instead. Disabling only the Save layout passed both. In a hidden 900-point window, Cmd-S showed “Saved … The unfinished outline was not saved” for Line and “Path added: 1 horizontal. Saved …” for Path. No Save sentence was cut at 900 in the table.

**88 of 265 cells changed**, words only. Form 47, Visit 30, Pick 6, Drag 3, Face 2. The shared picker function restored 79 cues. New form receipts include units in 22 cells. Three drags say “Release the mouse button to save”. Four private rule-outs caught missing cue, units, drag wording and pending receipt.

Before Save, both v0.34.4 and this head left Hole unhighlighted. Escape said “Hole tool closed. Click a part or sketch to select it.” Hole 1 remained selected. Both issues are listed. The demo checks both Escapes.

Rule 1 now specifies a path. First Save and Save As remain open. With native dialogs disabled, `first_save.txt` records 262 filename requests and three blocked drags.

**Real/user/sys seconds**

- Recording runs had 15 passes and three snapshot mismatches before updating records, 144.95/227.80/10.33.
- Six intentional failures, 134.77/235.94/11.26. Layout control passed, 11.44/6.70/1.64.
- Focused checks 20 passed, 121.40/236.68/14.14. v0.33 passed, 11.18/7.19/1.72.
- Savehand and bar_fit 17 passed, 100.22/121.43/8.33.
- App 1,311 passed including 91 status tests, 0 failed, 4 ignored, 5750.13/20732.06/484.69.
- Demos 34/34, 889.24/661.66/68.88.

Main’s unused `field` warning remains. Model, engine and volumes skipped. Tree clean. Nothing of mine running.