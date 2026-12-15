# editwait1, round 3: the hand-back (a fresh Opus engineer, 2026-12-14, 17:32 to 22:20)

The engineer's last message, as received. Branch `editwait1`, head `93df360b`, in
`.worktrees/v016` (the old platform's copy; the branch does not hold the port).

## editwait1 round 3: picks, fields and clicks are refused whole where they enter, and a retry writes the control's file

**Head:** `93df360b` on `editwait1`, worktree `.worktrees/v016`. Main merged twice (`339d9fac`, `ab7c5abb`); main's new commits are documents only.

On the final head:
- the app's whole crate: **1371 passed, 0 failed** (4 ignored), 8145 s;
- `tools/gate/demos.sh`: **34 passed, 0 did not**, 970 s.

**Commits:**
- `63300d48`: the table and the view's tap rule;
- `8c2ca5a2`: the repair, and the changelog;
- `67badc79`: the sweep corrected;
- `b2fec62e`: the old table counts `Pick`;
- `93df360b`: keys and the size bar asked as they enter;
- `ddf395af`, `c717b0e2`: changelog.

**Two things for you to rule on:**
- **The changelog.** v0.34.5 was tagged without editwait1. I left that entry exactly as main has it and put my piece in a new "v0.34.6 (in work, untagged)" entry. It covers picks, fields and clicks, and the three "Still open" items you asked for (cue on a rolled-back sketch, cue under a still pointer, failed-build stored geometry). Move it if you want it elsewhere.
- **`pick-aim.py`'s `-wait` runs are no longer controls.** They give the command's first pick during the check, which the law now refuses. The reviewer's build took that pick. So their files differ from the reviewer's, by design.

### Where the gate is asked first
- **View click and drag** (`viewport_actions`): a click with Select is `Input::Pick`, otherwise `Click(tool)`. A refusal also makes the view forget the press.
- **View pick:** `sketch_pick` and `pick_label`.
- **Typed field:** top of the action batch (`refuse_field_entry`); `commit_fields` and Save ask again.
- **Key:** top of `sketch_key` (`key_input`).
- **Size bar Return and Apply:** top of `size_action`; a copy's Apply in `sketch_pattern_actions`.
- **Button command:** top of `dispatch_command`.
- The inner doors stay.

**What `Input` gained:** `Pick`, which edits only while a command gathers picks or Replace chooses a reference.

### The three mechanisms
1. **Picks:** a pick a command is waiting for is refused before the selection is touched.
2. **Fields:** while a typed value is in hand, its Return, its blur and any input that would take it first (a button, the view, the tree, Save) are refused. The text and the focus are kept. Escape is not refused.
3. **Taps:** the viewport counts taps itself (`Taps`, tested). A refused click is forgotten, so the next click is a single one.

### The table
- **Named cells:** 41 in all.
- **Sweep:** 37 states, **1003 cells**.
  - Every pick goes through `sketch_pick`.
  - A press first blurs a typed field.
  - I added a pick row: the reviewer's rows had none, so the sweep could not see finding 1.

**Before the repair** (head code with the table): every named cell failed (taps 4/4, picks 4/4, fields 22/22, retried picks 11/11). The sweep had 39 faults: 13 waiting picks, 25 fields, 1 tap.

| Put-back (taken out alone) | Fails | Figures |
|---|---|---|
| 1. Picks | picks 4/4, retried 11/11, 13 sweep cells | Horizontal(7)+Horizontal(10), Point 9 at (-30.96, 35.19); Fix(9)+Fix(10) |
| 2. Fields | fields 22/22, 25 sweep cells | Length 1 = 12, 3600 mm³ for 4200 |
| 3. Taps | taps 4/4, 1 sweep cell | 8 curves, 3600 (4200) for 9 curves, 3675 (4275); no 19 written |

With the repair: 0 faults.

### Hidden windows
All the scripts you listed ran on my build, plus two probes of mine; 204 windows quit cleanly.
- **Clicks:** the refused closing click now gives 9 curves and 3675/4275 mm³ (`loss`, `trace-click`); the reviewer's run gave 8 and 3600/4200.
- **Fields:** `field-commands` 19/19 match their controls (the reviewer's: 0). `field-more` 21 at 14 with one digest per part; `field-repeat` on the marked part 6/6 at 14.
- **Picks:** `body` and `retained` equal their controls; `paired` 10/10, `accurate` 4/4.
- **Other:** `keys` 16/16 equal; `rolls` and `seven` hold.
- **Large part:** the scripts' Save during the solve reads "Solving sketch", as in the reviewer's own controls. My `heavysave.py` waits for the receipt: all three runs write 14, same digest.
- **Tree row and Save** with 14 in hand (`fieldways.py`): both refused, the 14 kept, then the control's file.

### Other runs
- `edit_gate::` with the guards, `sketch_tools::`, `savehand` and `dimensions::`: 419 passed.
- Viewport crate: 140 passed.

**Not run:** the reviewer's mutant and tracing builds. My `trace-click` used my own build.

The tree is clean and nothing of mine is running. Pid 53890 is the owner's. Notes and outputs are in the session's folder `editwait3/`.
