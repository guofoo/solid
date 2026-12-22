# Review DC, second read: `focusheld1` round 3. The message to the reviewer (agy, by a resume), 2026-12-22

Round 3 of `focusheld1` is handed back. Read it as you read round 2: you change nothing on the branch, and what you find goes back to its engineer.

## Where things stand

- Your report on round 2 went to the engineer as `notes/focusheld1-round3-message.md`: what was ruled on your two findings and on the click with a list open. Its hand-back is `notes/focusheld1-round3-report-opus.md`; its runs and windows are in the engineer's folder under `r3/`.
- Round 3 is `980d2d29` on `focusheld1`. Its own commits are `1de0f63f`, `e5e08a02`, `2db4774d`, `8727c4bf`, `072cdd2f` and `980d2d29`, after a merge of `main` (`e14b128e`). Round 2's head was `5af3020c`.
- **Your worktree is now at `0e1c23ac`**: `main` as it will stand when three branches on their way in are merged (the Shell's check, the Properties panel's wrapping, the Chamfer at Size), with round 3 on it. **The same tree without the round is `ee569082`**: read it with `git show ee569082:<path>` and `git diff ee569082 HEAD -- app crates`. Where this message says "the tree before", it is that one. To run something on it, check its files out over yours (`git checkout ee569082 -- app crates`), run, and put yours back (`git checkout HEAD -- app crates`); say so in the report and end with `git status --short` empty.

## What to do, in this order

1. **Your findings.** The menus test green on this tree, with its count of cells: 2,997 before; say for the 60 cells and for the 18 what a cell asserts now, and whether any cell is dropped or asserts less. Your four windows of finding 2 and `p3b_click_other_field`, replayed in hidden windows: the field keeps the keys, Backspace and Delete change the field and not the document.
2. **Three tests the engineer moved.** Round 3 found three tables red by its own runs and repaired each in the test alone (its report, items 1a, 1b, 1c: the visit table, the operations table's `send`, the ask's corrections). A test moved to pass is a finding. For each, in a hidden window: does the window do what the test now expects?
   - Revolve with its axis list open, left by an exit that ends Revolve, then Delete.
   - The sketch of 64 circles: a Diameter emptied and Return, with keys typed while the worker has it. The typed keys land in the kept field; nothing waits for ever.
   - After an answered ask, Size 40 and Return with no first point: the keys stay on Size and it shows 40.
3. **The take-outs.** Round 3's five (R3P, R3S, R3C, R3H, R3W), each alone: red on a named row, restored, green. The menus table has none (R3N was not run): say what would be taken out for it, and do it if it is a product line. Of round 2's eight, two of your choice.
4. **One step to the side.**
   - The class is every text field of the window that can refuse. The engineer lists 28 from `layout.rs` and none that cannot refuse. Check the list against the layout yourself, and name any field the table does not hold.
   - Texts the table does not type: empty, spaces only, a number out of range, a very long text, a second refusal straight after the first.
   - **Tab.** The report says that from the last field of a form a refused Tab takes the keys to the next Tab stop outside the form, and that with a body selected Backspace there deletes it, "exactly as from that field with no refusal". Replay it on both trees. If the tree before does the same from the same field, it is not the round's; if the round sends a key to the part where the tree before did not, it is a finding.
   - **With the Properties panel's wrapping in the tree** (it is in both trees): a refusal in a Properties field in a narrow window, where the panel is laid out again after the refusal. The field keeps the keys and the old value stays selected whole.
   - Escape after a refusal; Undo and Redo with the keys in a refused field; a refusal while a choice list of the same form is open; a name refused because another row has it.
   - The engineer's four smaller things (item 1d): each as said, and whether any loses work that Undo does not bring back.
5. **The changelog's draft** (`CHANGELOG.md`, the `focusheld1` entry): each sentence against a window. "A field that refuses what you typed keeps the keys" is true of every text field, or the entry says which. The still-open list holds everything of items 2 and 4 that stays.
6. **Runs.** The filters of the engineer's item 9 (its per-filter table) and the 25 filters of `notes/app-source-guards.txt`, on your worktree. Read the count of the app's test runs on the machine in a step of its own before each, and start only on 0 or 1.

## The rules, as in your brief

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a time, in the foreground. The app is started only hidden (`MAKEPAD_HIDE_WINDOWS=1`), with `--remote`, a file path and private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, and ended with the remote client's `quit`; nothing is ended by a signal. The binary has no `--help`: with it, alone or with a flag it does not know it opens a window on the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document that has no path. Read no file outside your worktree and the folders named in the header.

## The report

`report2.md` in your folder, and your last message the same text. Its first line is "Clean" or "Not clean": a review is clean when it confirms no loss of work and no wrong part or number. Then the findings, most serious first, each with its steps, what was expected, what happened, and whether the tree before does the same; then items 1 to 6, every run with its start from `date`, exit, counts and seconds, the windows opened and ended, every probe you did not run, and `git status --short`.
