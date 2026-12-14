# Review AX's second look: `savehand1` on a trial merge with `main` (Opus), 2026-12-13, received 23:24: clean by N-101

Saved by the architect from the reviewer's message (the reviewer could not write its
report file; the message is the report). Its message: `review-ax-savehand1-second-look-message.md`.
It read `2c090f21`, a trial merge of the engineer's head `1a612247` into `main` `197afee8`.
Its evidence: `reviewAX/look2/` and `reviewAX/ro2/` in the session's scratchpad. What
followed: the merge `5d63584c` (its tree equal to the trial's outside `docs/`) and decision N-320.

---

**Clean by N-101.** I found no loss of work, no wrong part, no wrong number and no red test on `trial/savehand1` at `2c090f21`.

**Finding (words, and it comes from `main`):**
At 640 wide the Save receipt can be cut to its first line.
- Steps: hidden 640x900 window, copy of `w2/after-finish.solid` → Linear Pattern → click the Fillet 1 row → type 65 → Cmd-S.
- The bar reads "Spacing 65 mm. Saved…" with two lines free. The file name and "Linear Pattern is still open and is not in the file" are not shown. It happened 3 times in 3.
- A plain Save with a long path shows only "Saved…" on `main` 197afee8 too (I built it in my private copy). So this is smalls2's stale fit, already listed (N-301).
- The branch's "Still open" note says a receipt ends in "…" on the third line. Here it ends on the first.

**What I checked:**
1. **The regression is gone.** Seven Line and seven Path trials, pointer on the last corner or moved into the view: every one showed the right receipt. The check that holds it is in `demos/v0.33.sh`, not a Rust cell. With the old Save layout put back in a private copy (status box 40 high), v0.33 fails with "2 corners…".
2. **One bar.** The search finds none of the engineer's own bar code. Against smalls2's side there are two small hunks: the Save button's focus settings and `show_edit_status` made `pub(super)`. `fields.rs` is identical. `bar_fit` passed 11 of 11. At 1320, 900 and 640, every status took three lines or fewer and the hint came back after Cancel.
3. **The 88 cells are words only.** A script found 0 changes outside the bar: 63 cue, 22 units, 3 drag. I read 12 cells off a window and they matched.
4. **The cue comes back after Save** for Sketch on Face, Hole and Shell, and the next click is taken by the tool.
5. v0.33 passes. The Hole button left unlit and "Click a part or sketch…" with Hole 1 selected are the same on the frozen v0.34.4 build, so the branch made neither.
6. **approx1's link at 5.5:** after Save with a sketch line begun, or with an Edges visit open, the receipt is Save's. The failure stays on the row and in the panel, and the reopened file shows the same failure and 20318.584. Typing 5.5 after a Save shows no "about". `approx1` passed 31 of 31, including `routes_come_from_the_code_s_list`; `savehand` passed 6 of 6.
7. **Rule-outs** (private copy, own target folder):

| Put back | Cells that fail | Other tests that fail |
|---|---|---|
| Cue | 79 | 2 |
| Units | 22 | 1 |
| Drag words | 3 | 0 |
| Receipt kept | 14 | 0 |

8. **One step to the side:** a fillet the worker refuses, with Save pressed in the same instant. The receipt plus the refusal is shown, the title is not marked changed, the file is unchanged and there is nothing to undo.
9. **The record:** the changelog piece matches what I measured, apart from the finding above. `first_save.txt` has 262 asked and 3 drags, consistent with rule 1 as written. One small thing: Save during a drag on a document with no path says nothing.

**Runs:**
- Build 26.7 s; test binary `--no-run` 28.2 s.
- Narrow tests: 76 + 6 passed.
- Demos v0.33, v0.34, v0.12: 3 passed (151.6 s).

**Not run:**
1. A path shorter than 85 characters at 640.
2. A sketch tool at 640 and 900.
3. An Edges visit with an edge actually added (my click missed the edge).
4. The whole app crate, other demos, model, engine, volumes.
5. Rule-outs on the first Save.

**`report-2.md` is not written:** the tool refused it ("Subagents should return findings as text"). This message is the report; the evidence is in `reviewAX/look2/` and `reviewAX/ro2/`.

The worktree is on `trial/savehand1` at `2c090f21` and clean. Every hidden window is confirmed gone with pgrep, and nothing of mine is running.
