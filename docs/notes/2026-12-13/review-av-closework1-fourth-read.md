# Review AV, fourth read of `closework1` at `8e157522` (Opus): one fault left, no work lost, 2026-12-13

The reviewer's hand-back, word for word, as it reached the architect at 06:41 (the read ran
from 06:26). The message it answers: `review-av-closework1-fourth-read-message.md`. What
followed: decision N-284 (the branch is merged on N-101's line, the fault listed and given
to a fresh engineer as `heldcue1`). Its evidence is in the session folder
`scratchpad/reviewAV/` (cleared by a reboot).

---

**Not clean.** One fault of the bar-after-replay class remains. Per N-103 that sends the branch to a fresh engineer.

**Finding 1: F behind a held Save with a Path in progress loses the receipt.**
- Steps: open Sketch 1 and draw a Path of 4 corners, then press Save (it is held), then press F, plain or with Shift.
- Head: the bar ends on the hover cue "Path: click the corners… The point goes on Point 179…". It shows neither "Path added… Saved <file>" nor "Fit to view". My trace never caught the receipt between "Saving …" and the cue.
- Tag: "Saved <file>. Path added: 1 horizontal, 1 vertical, 1 coincident".
- Seen on arcs63-row-pt and comp32-row-pt. Same at 0d75aeff, so round 5 did not add it.
- The file is saved: with NOSAVE it is 15,292 bytes, as on the tag. No work is lost.
- W, E, Q and J behind the same Save: receipt first, then a true answer ("Finish the sketch first", "Pick: click an outline to edit it", or nothing). The tag shows only its Saved line there.

**Items**
1. F, W, E and Q, plain and with Shift, behind Finish: receipt first, then the tag's words, no "no longer applies". All saved files identical to the tag's. Old text guard put back: `shortcuts_that_send_text` failed on all 8 cells with the false sentence, and `an_unbound_letter_is_silent` failed too. Restored.
2. The rule's other side holds. Typing "30 0" then Return says the sentence once. So do "3x" and the keys 3, 0, Space, 0, Return. Nothing changes and the files match the tag's. `starts_line_size` is one function, used by `start_line_entry` and by both replay guards. A space or a second digit adds nothing to the bar. Nothing typed is lost that the tag would use.
3. The keys behind a row press and behind Hole: receipt first, then the tag's answer. Behind Save: see finding 1. A typed size behind a row press or Hole: the sentence once. Behind Save it matches the tag.
4. J behaves as the tag does and adds nothing.
5. With `idle_words.take()` out, the Linear Pattern and Mirror cells both fail, losing "… repeats nothing while it is". Restored.
6. Label: with the silence line out, the cell fails with "Edit a sketch first". Restored. That `Err(_)` silence covers every error during a drawing replay, including "That dimension or relation is no longer in the sketch"; I did not probe it. `TreeInput::Name` carries an id and click flags; a typed name goes through `After::Field`. "Renamed to Plate" behind Finish went through. I found no silent drop of a typed name.
7. Changelog: the first two sentences match what I saw, except finding 1 for a shortcut behind Save. I did not recheck the third sentence (a button that has gone does nothing). The guard comment says it looks one level up, which is right.
8. `r5/whole-output.txt` names 8e157522 and shows 1,177 + 2 + 5 = 1,184 passed, 4 ignored, 72 filtered, real 1905.68 s. That matches the hand-back.

Also seen: a Return behind a row press repeats "Selected Sketch 2". It is true but said twice.

**Runs**
- Build: 5.38 s real.
- Window: 108 runs (54 head/tag pairs), plus 3 NOSAVE head/tag pairs, 3 single runs and 1 head/tag pair with no final save. All exited 0.
- Key cells at head: 6 passed (15.23 / 33.16 / 2.06 s).
- Rule-outs: guard (11.87 / 22.75 / 2.33 s), idle (9.69 / 23.10 / 2.39 s), label (9.97 / 25.24 / 1.88 s).
- Modules `sketch_tools:: sketch_ui:: deferred_input dimension_edit disk:: tests::sources held_exits::`: 331 passed (196.86 / 762.69 / 58.20 s). The engineer counted 346 for its own filter set.

**Not run:** demos v0.34 and v0.33; the whole crate; the status tables; volumes; why the hover cue overwrites the bar; the third changelog sentence; label errors other than the closed editor; the four keys behind Hole and Save on comp32 (only F and W behind Save).

**Worktree:** clean, detached at 8e157522. Nothing of mine is running.
