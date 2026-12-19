Clean — no loss of work and no wrong part or number found on `removealone1` at `e787d107`. Every pick on a copy still fails with its sentence and never lands on the original. Delete still names every row that stands on a copy. All the volumes I checked match my hand figures. One gap is left on the safe side (finding 1): switching off the inner repeat of a chain still breaks a pick on the original with "is gone". `main` does the same.

(Saved by the architect from the reviewer's final message, 2026-12-18; the reviewer's write of `report.md` was refused, so this is the only copy.)

# Review BZ of removealone1 stage 2 (`e787d107`)

- Started 21:11:09, finished 21:47:20 PST, 2026-12-18 (times from `date`).
- My folder: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bz/`. The write of `report.md` there was refused; the tables, logs, frames and scripts are in the folder.
- Private `main` build: `d601105b`, by git archive into `main/` with its own target. `cargo build --release --offline -p solid -p solid-remote-client`: exit 0, 3 min 28 s.

## Findings (none is a wrong part, a wrong number or lost work)

1. **Safe side, same on `main`: the inner repeat of a chain switched off still breaks a pick on the original.**
   - Document: plate 100x100x10; boss 10x10x10 at (-20,-15), made by sketch on face, Extrude and Union. Linear Pattern P (feature mode, +30 X, 2). Mirror M of P (feature mode, about XZ). Chamfer 1 mm on the original's edge at (-15,-15,20). The other order (Mirror inner, Pattern outer) behaves the same.
   - Deleting the inner alone is refused: "Linear Pattern 1 was not deleted: Mirror 1 repeats it. Delete Mirror 1 first". So switching it off is the only way to take it out.
   - With the inner off, the body is 101000 (the outer makes no copies either). My hand figure for the Chamfer holding is 101000 − 5 = 100995. What came: "Chamfer 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement." No volume.
   - The same happens for a pick on the outer copy of the inner original.
   - Cause, from a diagnosis test: the saved name carries `instance 0` of both repeats (ids 6 and 7). The body carries neither, but the outer is still among the makers (`has_item(7)` is true), so its mark is not taken off. With the outer off, or both off, the pick builds at 100995.
   - `main` never takes a mark off, so it fails there too.
   - Reach: chains only, with the inner switched off; it is N-448's "switched off" case one level down. The sentence "is gone" is untrue, but it is a refusal, not a silent landing.
2. **Words, as on `main`: a failed copy pick is described with the original's words.** It says "Chamfer 1: Extrude 2 edge (Line 2 / end) is gone" while the original's edge with those words is still there. In a row with one pick on the original and one on a copy, the bar cannot say which one is gone. This matches the author's section 3: `pick_description` drops "copy 2 of …".
3. **Observation, not a fault of this branch: a merged edge.**
   - A Mirror whose plane cuts the boss (YZ at x = −17). The fronts and tops merge, and the merged front-top edge has no instance mark at all (`common_surface`).
   - I picked it for a Chamfer at (−11,−20,20), on the image's part of the edge. Delete Mirror asked nothing ("Delete Mirror 1?"), and the Chamfer then lands on the original's front edge.
   - Hand before: 101600 − 8 = 101592. Hand after: 101000 − 5 = 100995. Both came exactly.
   - No `instance 0` is in the name, so `for_body` leaves the name as saved, the same path as `main`. I did not run it on `main`; that is reasoned from the code. The picked edge included the original's part, so I do not count it as a wrong part.
4. **Unheld code: three take-outs of my own choosing break no test.** All engine and model tests I ran, `removealone1` and my probes stay green with each of these taken out:
   - T3: the `hole_instances` repeat ids added in `Makers::from_tags` (edge_match.rs:59–61);
   - T4: the `same_ends` argument swap (edge_match.rs:195);
   - T5: the strip in `Solid::has_origin` (names.rs:426).

## What held

**Item 1, by hand in hidden windows.** Fixture: Box plate 100x10x100, Box boss 10x10x10, Union 1.
- Linear Pattern by the toolbar on Union 1, Whole body unticked, 30 mm, 2: 102000 (hand 102000).
- Chamfer on the original boss's front-top edge, picked in Iso: 101995 (hand 102000 − 5).

On `main` `d601105b`:
- Delete asks "Delete Linear Pattern 1 and what is built on it: Chamfer 1?" with [Delete 2] [Delete Linear Pattern 1 only] [Cancel]. I pressed "only".
- The bar: "Removed Linear Pattern 1. Chamfer 1 failed. Chamfer 1: Boss edge (front / top) is gone. The saved pick needs a replacement. Showing Union 1".
- The tree shows "Chamfer 1 (failed)"; Properties show 101000.
- Undo gives 101995; Redo fails again.
- Saved, then reopened on the branch: Chamfer 1 builds at 100995 (hand 101000 − 5), at the original's edge (`frames/item1-main-reopen.png`). The bytes are unchanged while it is open.

On the branch:
- Delete asks nothing. The bar: "Removed Linear Pattern 1. Shift+Delete removes the whole part".
- The tree shows "Chamfer 1"; Properties show "1 edge picked: Boss edge (front / top)" and 100995.
- Undo 101995, Redo 100995, Save and reopen 100995.

**Roll bar, branch, by hand.**
- Bar above the Chamfer, then Delete the Pattern: it asks nothing. After Roll Forward, Chamfer 1 is at 100995.
- Bar above the Pattern, then Delete the rolled-back Pattern: it asks nothing and the rollback ends. Chamfer 1 is at 100995.

**3a, a pick on a copy, then the repeat removed alone.** Cases: Linear, grid (copy at +30,+30), Circular 90°, Mirror, and Mirror with keep off (its image is slot 1, never 0: `repeat.rs:253`).
- Each time Delete asks "… and what is built on it: Chamfer 1?" and offers "… only".
- After "only", the row fails with its sentence, also after reopen. No blend lands on the original. Undo restores it.
- Before-volumes 101995, 103995, 101995, 101995, 100995: all exactly my hand figures.

**3b, nested repeats: 72 cells.** Both orders; four picks (original, outer copy of the inner original, inner copy, both copies); inner, outer or both taken out; by Delete and by suppression.
- Every survivor by my hand builds at its place with the hand volume: 101995 with one repeat left, 100995 with none.
- The outer copy of the inner original lands on the mirror image, 101995 at (−15,15,20).
- Every pick on a copy of a repeat that went fails.
- Delete names the Chamfer exactly when my hand says the pick stands on a copy.
- Finding 1 is the only exception.

**3c, a repeat removed and another put on afterwards.**
- Linear Y, Mirror, or the same Linear X put in place with `wrap_body`: the Chamfer is refused with "is gone" and never lands on a copy.
- A repeat appended after the Chamfer: 131990 (hand 130000 + 2000 − 10).

**3d, mixed picks.**
- One row with picks on the original and on a copy: Delete names it. After "only", the row fails; it does not quietly chamfer the original alone.
- Three rows (on the original, on a copy, on the original): Delete names only "Chamfer 2". Answering yes leaves 100990 (hand 101000 − 10), also after reopen.

**3f, Holes in a grid.** A Hole on the original's top stays: 100971.7257 (hand 101000 − 9π), floor at z 16 under the pick. A Hole on a grid copy fails: "Hole 1: the end of Extrude 2 is gone".

**Item 4, a document saved broken by `main`.** `MAIN_BOSS_LINEAR1D_CHAMFER` written to `app/main-fixture-boss-linear1d-chamfer.solid` (sha1 b961c950…).
- On `main`: "Chamfer 1 failed … is gone", volume 101000.
- On the branch: it builds at 100995 (hand 101000 − 5).
- The bytes are unchanged while open and after quit.
- Save on the branch rewrote the file byte for byte, carrying the stale `removed_owners [[6,"Linear Pattern 1"]]`.

## Take-outs

Run in a private copy of `e787d107` (`takeout/`, with its own target). Each one was restored afterwards, with `git status` empty. Baseline: engine `absent_original_instance` 2 passed, `removealone1` 5 passed, my probe 7 passed.

- **T1, the engine rule** (`has_absent_original` returns false; `without_absent_originals` returns the name unchanged):
  - Engine: 0 passed, 2 failed. "linear face: Face: the top of Box 1 is gone. The saved pick needs a replacement."
  - Model: 0 passed, 5 failed. For example: "Boss/Linear1D/Chamfer after: row 7 failed: Some("Chamfer 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement.")", and "boss_linear1d_chamfer: row 7 failed".
  - Probe: 2 passed, 5 failed. For example: "second/linear_y_in_place after removal: expected built, failures [Chamfer 1 … is gone]", and "two rows after yes: expected built, failures [Chamfer 1 …, Chamfer 3 …]".
- **T2, the `named_items` skip removed:**
  - Engine: 2 passed.
  - Model: 1 passed, 4 failed. "Boss/Linear1D/Chamfer: Delete should ask nothing, got: Delete Linear Pattern 1 and what is built on it: Chamfer 1?"
  - Probe: 5 passed, 2 failed. "mirror_of_pattern/a/remove mirror: Delete names the Chamfer = true, hand says survives = true: Delete Mirror 1 and what is built on it: Chamfer 1?", and "Delete Linear Pattern 1 and what is built on it: Chamfer 1, Chamfer 2 and Chamfer 3?"
- **T3, T4, T5:** all green (finding 4).

## Item 5, the other side, in the real app

- **Base:** the fixture above cut to its first five rows (plate, sketch, boss Extrude 2, Union 1). A Union of two Box primitives does not work for this: the command refuses with "For Linear Pattern, select a part of its own" on both builds.
- **Steps:** a Fillet picked in Front view on (Line 2 / end), default radius 2: 100991.416 (hand 101000 − (4 − π)·10). Then Union 1 selected, and Linear Pattern from the toolbar.
- **`main` and the branch show the same:**
  - The Pattern goes in between Union 1 and the Fillet. Tree: Extrude 1, Union 1 (Extrude 2, Sketch 2), Linear Pattern 1, **Fillet 1 (failed)**.
  - The bar: "Linear Pattern 1: 2 copies of Union 1. Tick Whole body to copy the part. Fillet 1 failed. Fillet 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement. Showing Linear Pattern 1".
  - Properties: X, 17 mm, count 3, Whole body off. Volume 103000: three bosses and no Fillet. If the Fillet held, my hand figure would be 102991.416.
  - Frame: `frames/item5-branch-pattern.png`.

## Runs

All in `agyE` on a clean tree, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline and release:

| Command | Exit | Passed | Failed | Ignored | Seconds |
| --- | ---: | ---: | ---: | ---: | ---: |
| `-p solid-engine --no-fail-fast` | 0 | 469 | 0 | 0 | 359 |
| `-p solid-model --test removealone1` | 0 | 5 | 0 | 0 | 8 |
| `-p solid-model -- every_tracked_part_round_trips every_part_builds_to_the_recorded_table_of_volumes` | 0 | 2 | 0 | 0 | 290 |
| `-p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources::` | 0 | 26 | 0 | 0 | 5 |

My probe `review_bz_probe.rs` (kept in my folder) was put into `crates/model/tests`, run (7 passed, 0 failed, 1 s), and taken out before the corpus and guard runs.

## Windows

All hidden, with private data and lock folders. Each ended with `solid-remote … quit`, exit 0, and `pgrep` shows none left. The log is `windows.txt`.

| Window | Pid |
| --- | --- |
| explore | 68573 |
| item1-main (two runs) | 69637, 69902 |
| item1-main-reopen (on the branch) | 70038 |
| item1-branch | 70227 |
| item1-branch-reopen | 70371 |
| item5-main | 70599, 75053 |
| item5-branch | 74647, 75115 |
| item4-main | 75287 |
| item4-branch | 75318 |
| item4-branch-save | 75344 |
| roll-chamfer | 81565 |
| roll-pattern | 82133 |

I quit 70599, 74647 and 75344 by hand with `quit` when a script was waiting for something that would not come.

## Probes not run

- New cells of my own for a Hole between two edges, a Shell's opened face, Up to Face, a plane on a face, a sketch on a face and a followed edge. I relied on the author's tables, which I ran and saw go red under T1.
- The Delete question for a copy pick in the real app; I checked it in the model only.
- Item 1 with a feature boss; I used the Box-primitive boss.
- Item 5 with Mirror, Circular or Whole body on.
- The roll bar on `main`.
- Findings 1 and 3 on a `main` build; they are reasoned from the code.
- A built case where taking a mark off swaps the two faces of an edge and moves a Corner or EdgeDistance location. I reasoned it needs two faces of one surface that differ only by an absent mark, and found none, but did not build one.
- A repeat of a Hole with no tag of its own (T3), and a lookup through `has_origin` (T5).
- The model's whole crate, the app's whole crate, the volumes and the demos (the architect's, on the node).

## `git status --short` of `agyE` (21:47:20)

Empty; HEAD is `e787d107`.
