Clean

# Review AE, second read: `step2`'s words round at `d66ba971` (read-only)

Reviewer AE, 2026-12-06, from 09:06 by `date`. Worktree
`/Users/edwardtan/git/solid-new/.worktrees/v019` detached at `d66ba971` (clean), built at
09:06 (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
I read `d4f6c8e3`, `b2344071` and `d66ba971`, and `docs/notes/2026-12-06/step2-handback-4.md`.
The logs are in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewAE/r2/`. Each log
starts with its binary or tree and the commit. Every document I exported or opened was a copy
in `r2/parts` or `r2/reads`.

Clean means no loss of work, no wrong part or number, and no false sentence. I found none of
the three. Two new findings are small: one is a loss of detail, the other is a known leftover.

## The first read's findings

| Finding | State | Replay on `d66ba971` (`r2/export.log`) |
| --- | --- | --- |
| 1. The whole part left out was named by its last feature | **Repaired**, also off the reported case | `link.solid`: "No exact bodies to export. Left out Part 1: it would not read back from STEP (Solid 1 'link' was left out: face #1346: a boundary edge lies off its surface). Nothing of it was written". `lever-changed.solid`: "Left out Part 1: it would not read back ... face #831 ...". No feature is named as the cause. The tree shows "Part 1" for both. |
| 2. `STILL_REFUSED`'s comment gave a cause the words did not show | **Repaired** | The comment now says only what was shown. The table holds each of the three cells to its exact words, the same words I recorded at `c0f91bf0`. `step_seams` passes on the head (2 of 2). |
| 4. A sketch's name said twice; a tool named as failed but missing from the list | **Repaired** for the reported case and its fallback | `M-seedfail.solid`: "...; Sketch 5 (failed: the side of Extrude 1 along Line 3 is gone.); Cut 3 (failed: its tool Extrude 5 waits for Sketch 5, which failed)". The window agrees: on `M-on.solid` it says "Sketch 5 and Cut 3 failed and are left out" and marks only those two rows "(failed)". Its Part 1 reads 78691.584 mm3, and the exported file reads back at 78691.584 mm3. |

## The changed sentences on real documents (`r2/export.log`)

- **The five places of the hand-back:**
  - **Sketch's reason** (`step.rs` 29): the M-seedfail sentence above. The name appears once.
  - **Cut's tool** (45): the same sentence. "Extrude 5 waits for Sketch 5, which failed" is
    true, and Sketch 5 is in the list.
    - The fallback ("its tool X failed: <reason>", 46) was not reached. My attempt (Sketch 5
      emptied in `M-tool-fails.solid`) still failed Sketch 5 first.
  - **"Left out Part N"** (160-173):
    - `hf.solid` and `handle-and-funnel.solid`: "Left out Part 1: approximate: this sweep needs
      a straight path for an exact build; Part 2: approximate: a loft between a round and a
      straight-sided section uses triangles". Two parts are left out and both are named.
    - `failed-first.solid` (a part whose only body is a failed first Extrude): "No exact bodies
      to export. Left out Part 1: Extrude 1 failed: Sketch 5 has no closed outline". The
      window says "Extrude 1 could not be built: Sketch 5 has no closed outline" and shows
      the row "Extrude 1 (failed)".
    - `failed-first-beside.solid`: "Exported 1 body ... Left out Part 1: Extrude 1 failed:
      Sketch 5 has no closed outline". Part 2 is written.
  - **"Hole 1 failed: ... The part without Hole 1 ..."** (247-248): not reached on a real
    document by me. The app's table holds it, and the engineer ran that table (942 passed).
  - **`StepOmission::Refused`** (engine 281, 288): the link and the changed lever above.
    "Part 1:" comes before the reader's words, and no feature does.
- **One step to the side:**
  - **Three parts, the middle one left out** (`three-middle-out.solid`, built from hf.solid):
    "Exported 2 bodies ... Left out Part 2: approximate: a loft ...". The tree shows Part 1
    (Extrude 1), Part 2 (Loft 1) and Part 3 (Extrude 2). The right part is named.
  - **A part the designer renamed** (`link-renamed.solid`, `part_name` "Link arm" on the
    link's stock, in format 44): the tree's heading reads "Link arm". The export says "Left out
    Link arm: it would not read back from STEP (Solid 1 'Link arm' was left out: ...)". It uses
    the name the tree shows.
    - My first try put `part_name` into hf.solid, which is format 9. The app answered "1
      unrecognised field (part_name). Save will not keep it" and kept "Part 1", so that try
      tested nothing.
  - **Several failed features:** `why.solid` and `LL-seedfail.solid` give three each, each with
    its own reason once. Every name in the sentences is either in the list or the cause of
    a listed row.
- **Words left as they are:** a part that writes still names its failed features
  ("without Fillet 1 (failed: The wall of Extrude 3 is 1 mm high ...)", on
  `lever-firstround.solid`). The encoding error still names the last feature: the hand-back
  and the changelog both say so. I did not reach it.

## The changed expectations

- **`demos/v0.18.sh`, line 42:** now expects 'Left out Part 1: approximate: this sweep' and
  'Part 2: approximate: a loft'. The command line says exactly this on
  `handle-and-funnel.solid`. Each expectation still fails if the part is named by its last
  feature.
- **Lines 60 and 64:** 'Left out Part 2: approximate: more than 32 copies' in the mixed
  document (Pilot is Part 1; Tooth and its Long rack are Part 2), and 'Left out Part 1: ...'
  in the other. These are the tree's numbers. I did not run the demo; the engineer ran it
  among the 15 exporting demos.
- **`step.rs`, `only_settled` (line 282):** now expects "Left out Part 1: Box 1 failed: The
  face is missing". This is true to the rule: the part is named, then the feature that failed.
- **`step.rs`, the shell test (line 520):** "Left out Part 1: approximate:" with neither
  "Mirror 1" nor "Shell 1". This is stricter than before.
- **The old fault put back** in a private copy (`copy2` = `git archive d66ba971`, line 162 set
  to `let part = root.name.clone();`), `cargo test --release --offline -p solid -- export::`
  (09:15 to 09:18), `r2/run-app-fault.log`: **3 failed, 22 passed**. The failures:
  - `only_settled_build_reasons_exclude_an_otherwise_writable_recipe` (step.rs:280);
  - `step_explains_an_approximate_surviving_shell_the_same_way_in_the_window_and_cli`
    (step.rs:516);
  - `a_step_export_names_what_it_left_out_and_why_one_part_or_two` ("8 of 16 cells differ").

  Both changed tests catch the old fault, so they are as strong as before for it.

## New, small

1. **A loss of detail, CONFIRMED, small, new with this round.** When a part is left out as
   approximate, the words no longer name the feature that made it so. Before, the export said
   "Long rack: approximate: more than 32 copies" and "Sweep 1: approximate: ...". Now it says
   "Left out Part 2: approximate: more than 32 copies" and "Part 1: approximate: this sweep
   ...". The demo's new comment says "its reason saying which feature". That holds for "this
   sweep" and "a loft" but not for "more than 32 copies": a part with two patterns would not
   say which one. Nothing in the sentence is false. The commit also gives a reason for the
   change: the old name was the last feature, which may not be the cause. A sentence that
   keeps both would be "Left out Part 2: approximate: Long rack: more than 32 copies", where
   the approximation reason knows its feature.
2. **The encoding error still names the last feature** ("Could not export Chamfer 1: ...").
   It is listed in the hand-back and in the changelog. I did not reach it.

## The changelog under v0.34.2 (`d66ba971`)

- **True on this head, by my runs:**
  - The lever writes and reads back at the window's 24131.42 mm3. I read it at `c0f91bf0`;
    the kernel's source has not changed since (the hand-back and the architect agree), and
    the head writes the lever (exit 0, the sentence above).
  - "35 refused before, 3 now", and the three tables. My counts were 35 of 128, 0 then 1 of
    64, and the kernel's 12 plus 112.
  - The read-back compares the count of solids, the volume and the area (read in the code).
  - The part-naming and the once-named reasons (above).
  - The known problems: the link and the changed lever are still refused and only their words
    change (true). The three 1e-7 cells are refused in words. An approximate rebuild after
    noise is known.
- **Not claimed:** the changelog does not say the link or the changed lever are repaired. It
  says they are not.
- **Not checked by me:** "an edge fitted 0.000024 mm off the fillet's torus, in a file that
  states 0.00001". That figure comes from another note (`review-ac-work`).
- **Loosely worded, not false:** "35 refused before" counts as "refused" the lever cells that
  were not written at all.

## Runs (one at a time, in the foreground of my turn)

- Worktree at `d66ba971`: `cargo test --release --offline -p solid-model --test step_seams
  --test step_parts --test opens_as_main --test sketch_file_roundtrip` (09:11 to 09:15),
  `r2/run-model.log`:
  - opens_as_main: 3 passed.
  - sketch_file_roundtrip: 6 passed.
  - step_parts: 1 passed (83.6 s).
  - step_seams: 2 passed (244.7 s).
  - Exit 0.
- Command-line exports: 16 documents (`r2/export.log`), plus M-on on the frozen `main` for
  comparison ("without Sketch 5, Cut 3 (failed)").
- Hidden app: 6 opens, each stopped with `quit`. Nothing of mine is left running.

## Not run, and why

- Not repeated, as asked: the app's, the engine's and the volumes table's runs, and the demos.
- The fallback "its tool X failed: <reason>": I made no document that reaches it.
- The "Hole 1 failed ... The part without Hole 1 ..." sentence and the encoding error on a
  real document: neither reached.
- The window's Export button: not pressed, by the rules. The app's own table holds the
  window to the command line's words.
- A new read of the lever's file in the hidden app on this head: the kernel is unchanged
  since my first read.
