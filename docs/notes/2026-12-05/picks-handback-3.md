# picks, after review Q: the hand-back of the fourth message, and the architect's reading

By the Codex engineer of `picks` (gpt-6.2-astra, the same session), 02:46 to 04:16 on
2026-12-05, from `picks-followup-4.md` (review Q's findings F1 to F6 and three routes
that are on `main`). The engineer's message, as it was given:

**No.** The model round-trip rejects the same nine archived `.solid` files on `main` and `picks`. Six contain STEP text. Three contain deliberately invalid patterns. Archive correction and independent replay remain. [Main reproduction](/private/tmp/claude-501/s/283008210176/scratchpad/picks/q/main-roundtrip.log)

Repairs `2a791838`, `9d4ae628`. Tested head `440c47eb`. `visit.rs` shrank from 153 to 146 lines. **5,552 table cells passed.** [Commits and gates](/private/tmp/claude-501/s/283008210176/scratchpad/picks/q/gates.log)

| Hidden-window result | Failures with fault restored |
|---|---|
| F1 Select Other saved a Chamfer on Box 1’s hidden bottom/front edge | 486/2,697 menu cells |
| F2 Hole 1 explained its repair and saved the replacement at 5 mm on click | Five single-reference cells, sketch replay, both wording checks |
| F3 Width 33 mm saved, Fillet cancelled, Box 2’s face stayed selected | 18/18 cancellations, two lost-face cases |
| F4 Properties distinguished Selected from Picked. File unchanged | One count |
| F5 Cancel and refused Delete preserved the file | Two colour checks, three refusals |
| F6 After Plane/Escape, Delete removed only Box 2 | Two guard mutations, two private-field reads |
| Second Delete preserved survivors | Three routes |
| Undo/Redo named what Delete removed | 84/84 |
| Double-click named Box 2. Shift+Delete called Sketch 1 a sketch | One each |

N8 asked on four routes.  
N7 deleted Second.  
Axis Escape preserved sketch editing. M1, V1–V3 and all five tagged losses held. [Saved results and failing cells](/private/tmp/claude-501/s/283008210176/scratchpad/picks/q/proof.log)

**34/34 unwrapped demos.** App 903 passed, four ignored. Engine 442 passed. Model 715 passed, one failed, four ignored. All 39 volumes matched. Every target built.

Ordinary counts changed Picked→Selected. v0.2 names five rows. v0.15/17/22/24 drop the second repair press. v0.28 names the dimension row. v0.34 selects the survivor before measuring. [Demo changes](/private/tmp/claude-501/s/283008210176/scratchpad/picks/q/demo-expectations.diff) · [Test changes](/private/tmp/claude-501/s/283008210176/scratchpad/picks/q/test-expectations.log)
## The architect's reading (04:19)

- **The "No" is the architect's fault, not the branch's.** The one failing test,
  the model's `every_tracked_part_round_trips`, walks every tracked `.solid` file, and
  fails the same on `main`: at 03:51 the architect saved review R's parts into
  `docs/notes/2026-12-05/review-r-work/parts/`, and nine of them are not Solid documents
  (six are STEP text under a `.solid` name, three are documents the reader refuses on
  purpose). The engineer rightly did not touch the notes. Renamed on `main` at 04:18
  (`.step`, `.solid-refused`) and the test run there: it passes. `main`'s model tests
  failed between 03:51 and 04:18 for that reason only. **The rule from now on: a
  reviewer's file is saved under `.solid` only if it opens.**
- **What the round reports**: F1 to F6 and the three routes each repaired, with the
  cells that fail when its fault is put back (486 of 2,697 menu cells for F1; 18 of 18
  cancellations for F3; 84 of 84 for Undo and Redo); 5,552 table cells; 34 of 34
  demos; the app's 903 tests; 39 volumes as recorded. The demos' changed expectations
  follow the rulings (Use Pick done at the click drops the second press; after a Delete
  nothing is selected, so v0.34 selects the survivor before it measures).
- **Next**: the replay by reviewer Q (the same Claude reviewer, worktree `reviewA`) on
  `440c47eb`, then the merge with the architect's check of the merged tree.
