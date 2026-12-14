# Review AW: `facefirst1` at `f82651be` (Opus, a fresh engineer), 2026-12-13: clean by N-101

The reviewer's report, word for word, as it reached the architect at 14:11 (the read ran
from 13:40). Its brief: `review-aw-facefirst1-brief.md`. What followed: decision N-300.

---

**Clean by N-101.** I found no lost work, no wrong part or number, and no red test in what I ran. Head `f82651be`, 13:40 to 14:11 (`date`).

**Replay** (hidden window, Box 100×40×70, nothing selected; I checked the bar said "Nothing selected" first). After the press the bar says "Click a flat face of a part of its own or a plane to start a sketch." and the button shows lit (frame looked at). I clicked the top face and the sketch opened ("Line: click the corners…"). Then a 20×10 rectangle, Extrude depth 5, Save.
- Extrude 1 is 1000 mm3 (20·10·5) and Union 1 is 281000 (280000 + 1000), both matching the hand figures.
- The saved file (2,084 bytes) is equal by `cmp` to select-then-press on the head and on the v0.34.4 binary.

**Rule-outs** (in my worktree with nothing running; restored, `git status --short` empty):
- `f82651be`'s code reversed: 117 cells dropped the tool (9 clicks × the 12 view/display commands and On Face), and the On Face test failed.
- Picking.rs's change out: removing all of it does not compile (6 errors), so I removed only its core (`from_command` back to Fillet/Chamfer/Shell). With per-cell counting added (not committed), all 855 of 855 cells failed: 285 for (c) and 570 for (d), each at the (b) cue. The same counting at head: 0 of 855.

**Side steps:**
- Plane row clicked after the press: sketch opens; file equal (`cmp`) to select-first.
- Round face, empty space, body row, Part heading: refused with the old sentence; tool stays in hand.
- Face of a part not "of its own": not run on the window (the table's Nested cell holds it).
- Click during a view turn: taken.
- Pressed twice, then Escape: "Sketch on Face cancelled"; the next click only selects.
- Fillet, Hole, Plane, Shell, Mirror, Extrude, Sketch Top pressed with the tool in hand: the new tool is in hand, Sketch on Face is no longer lit, and the bar adds "Sketch on Face cancelled".
- All 9 views and display modes: the tool stays and the cue is shown again.
- Section ends the tool, as it ends Fillet. On Face with the tool in hand takes its section click, then a front-face click opens the sketch.
- Undo with the sketch open, and after Finish: same words as select-first on head and tag.
- Save with the tool in hand drops the tool silently, as with Fillet; its file is equal to a Fillet-in-hand save on both builds.
- Rollback on either part: files equal to select-first and to the tag.
- Context menu's Sketch on Face with the tool in hand: opens the sketch.
- Fillet, Hole, Plane with a view change mid-pick: saved files equal to the tag (792, 846, 792 bytes); fillet 279965.664 against the hand figure 280000 − 40·4(1−π/4).

**Findings** (none serious):
1. A press and a click both held behind "Waiting for the body of Stock" leave the tool in hand, but the click is refused as "The displayed part changed while solving the sketch. Pick it again", when no sketch was being solved. The tag says the same. To see it: change Stock's width, then at once press and click.
2. The cue reads ambiguously ("…of a part of its own or a plane…"). The refusal after it drops "or a plane" and does not repeat the cue.
3. The branch's changelog puts v0.34.5 above "v0.34.4 (in work, untagged)". Main has v0.34.4 tagged and lists "Sketch on Face takes two presses" as a known problem: both need fixing at merge.

**The words:** each bar stays one line; the longest was 999 px, and the tag's 937 px fits the same way.

**The record:** the changelog and README sentences I tried on the window are true; the plane-border click is held only by the table.

**Seam:** only `app/src` is changed; no kernel type and no `crates/` or `vendor/` change; no existing expectation changed.

**Runs** (four threads):
- Narrow tests (picking, finish, visit, inspect_view): 164 passed, 0 failed (real 565.95, user 2294.79, sys 95.93).
- The table alone: 4 passed.
- Demos v0.12, v0.21, v0.32 by `demos.sh`: 3 passed (real 90.29).

**Not run:** the app's whole crate and the status modules; the other demos; the volume table; held presses during "Solving sketch" (the button is not shown while a sketch is open); the plane border in the view; pressing inside an open sketch (no button to press).

Worktree clean at `f82651be`; nothing of mine is running.
