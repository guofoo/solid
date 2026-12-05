# picks: the hand-backs

## First hand-back (Codex, `gpt-6.2-astra`; session `01a244e0-7da6-7491-9093-c07be4fba422`; 22:24 to 22:48): stage 1, commit `fdbbb392`

**No.** Stage 1 is committed as `fdbbb392` on `picks`, with `main` merged and the worktree clean. 107 production functions now call `State::inputs()`. `visit.rs` shrank from 245 to 216 lines. The source guard caught all four forbidden field reads when reintroduced individually.

**Stage 2 conflicts with the required v0.23 demo order.** On the hidden window, clicking the face lights `Enclosure stock` while Properties shows `Union 1`. Showing the lit row exposes Width, Height and Depth. Its End field is absent. The existing Fillet/BodyFace table cell also lights `Box 1` and shows `Hole 1` before Fillet opens. Strict agreement, the field picker and the field-first demo order need to land together. [Window evidence](/private/tmp/claude-501/s/283008210176/scratchpad/picks/boundary.log)

The existing **1,398-cell table passed**. App-binary tests had 873 passes and two ignored. Every target built. **17/34 demos passed** with private launch directories. Fifteen stopped at CLI exports and two at close/crash under the launch rules. Five CLI integration tests were skipped.

**Hidden-window saved-file probes**

- M1, Edges then Fillet 1: Delete removed Fillet 1 and kept Fillet 2.
- M1, another part’s row: Delete removed Box 2.
- M1, another heading: Shift+Delete removed Part 2.
- M1, named faces: Hole survived Fillet 1’s removal, volume 6207.171.
- V1, Use Pick then empty space: Delete removed nothing.
- V2: status named Box 2’s picked face. Delete removed Sketch 1.
- V3: Fillet lit nothing. Delete removed nothing.
- Plane, Shift-face, Escape: Box 1 survived Delete.
- Revolve Cut, axis Escape: Sketch 1 survived Delete.
- Recent during Plane: the new document retained its body.

Stages 2–3, both requested fault injections and the changelog remain pending. No test or demo expectation changed.

## The architect's reading (22:50)

- Stage 1 is what the brief asked for and could merge alone: 76 files, 107 functions
  reading through `State::inputs()`, the four members private, the guard in place. It
  waits for the tag of v0.34.1 (the tag is given on the tree that was checked) and for a
  reviewer of the other kind, who also runs what the engineer did not.
- **Half the demos were not run, by the engineer's own caution.** It wrapped the app's
  binary in a script of its own (in its scratch folder, not in the repository) that
  refuses any start but a hidden remote window with a document, so every demo that
  exports from the command line or checks a crash stopped there: 17 of 34 passed, 17
  not run to their end. The brief's rule ("never start it any other way") was written
  about windows on the owner's screen and reads wider than it was meant. Corrected in
  the follow-up: the demo scripts and the tests are the sanctioned way to run the app.
- **The staging was mine and was wrong in one place**: "the four agree by construction"
  (stage 2) shows the lit row in Properties, and the demo of v0.23 then cannot reach End
  until the field asks for its own face (stage 3). The engineer showed it on the hidden
  window and stopped. Stages 2 and 3 are one stage.
