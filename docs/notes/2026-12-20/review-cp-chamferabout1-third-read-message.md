# Review CP of chamferabout1, third read: rounds 4 and 4b (`b0753126`) on their trial (`e6498718`), 2026-12-20 (decisions N-602, N-604, N-612)

Your second finding went back to the engineer (decision N-602) and two
rounds are in. This read is of them, in your hands, and of one thing
they changed that nobody asked for. What you held in the first two
reads is not read again, except where item 4 samples it.

## What changed

Four commits on `chamferabout1` after `657968e6`:

- `f3ff8846`, `crates/engine/src/finish.rs`, `mesh_boolean.rs` and
  `mesh_engine.rs`: `volume_about`, the sum about a given point
  with the sum of magnitudes as its bound; the stock, the tools and
  the result of a step are measured about the middle of the stock's
  box; the cutter is refused only if its volume is not positive by
  more than 1e-12 of that bound, and the volume window is widened by
  the same; `chain_still_on_mesh`'s floor follows the body's span.
  **And, not asked:** in `finish::blend` the Boolean is made with the
  stock moved to its near corner and moved back, wherever the stock's
  box does not reach the origin (the rule of `main`'s
  `boolean_in_stock_frame` for Cut and Join). I have read it line by
  line and ruled that it stays (N-604); it changes how every finish
  on such a body is built.
- `7f8b22a4`, `crates/engine/tests/chamferabout1.rs`: your 100 far
  boxes by name; a class of 1,280 cells with their counts; and
  `moving_the_part_changes_no_answer` (91 cells at three places).
- `d86cb939` and `b0753126`, `CHANGELOG.md`.

The engineer's reports: `docs/notes/2026-12-20/chamferabout1-round4-report-agy.md`
(tables, probes and logs in `chamferabout1-round4-evidence/`) and
`chamferabout1-round4b-report-agy.md` (`chamferabout1-round4b-evidence/`).
It opened no window. What it says: about the stock's middle no
cutter's volume is lost in its rounding (357 were, about the world's
origin); on the 1,280 cells none is refused by the cutter check or
the window and none of 80 cases answers differently by place; the
model's whole crate is green on the head (919 passed, 4 ignored; I
counted the log); of the tracked parts built from triangles, 13 rows
of 5,956 differ from `main`, each by one unit in the last place of
the raw figure, all on one Fillet of the pillow block's family; no
recorded figure in the repository moves; and of all 472 cells of the
three class tables built at three places, 14 answer differently by
place and none shows a wrong body (below, item 3 c).

**You read the trial:**

    trial/chamferabout1-main3 = e6498718
      parents: main 6b670562, chamferabout1 b0753126

No conflict; git joined the changelog, `finish.rs` and
`mesh_engine.rs`. Take it and `main` (`6b670562`) into private copies
as before; your folder and its rules are as in the first read.

## Asked

1. **Your finding again, in hidden windows of the trial and of
   `main`:** the 20 mm box at (100000, 100000, 100000) with Chamfer
   0.01 and with Fillet 0.01; 0.005 at 50,000; Chamfer 1e-9 to 1e-8 at
   the origin and far from it. Each reads on the trial as it reads on
   `main`, word for word, the picked point where your hand figures put
   it, saved bytes as before. And your 100 far documents, through the
   engine's door: what each answers on the trial against your table.
2. **The take-out, by you:** `f3ff8846` reversed in a private copy;
   `cargo test --release --offline -p solid-engine --test chamferabout1`
   red, with its panic lines; restored, green.
3. **One step to the side. These are asked; add your own.**
   - (a) **The frame of the finish's Boolean.** Where is its edge: a
     box whose near corner is at the origin, one that touches a
     coordinate plane with one face, one that straddles the origin on
     one axis only, near corners at 1e-9, 1 and 1,000 mm, negative
     coordinates. On each side of that edge, Fillet and Chamfer of
     ordinary sizes (0.5, 2, 5): the body, its three Properties
     strings and its picks on the trial against `main` and against
     your hand figures. A wrong body, a figure outside its written
     step, or a body right on `main` and refused on the trial is the
     finding.
   - (b) **Later features on a finished body away from the origin.**
     Documents saved by `main` with a Hole, a Chamfer on a new edge,
     a Shell, a sketch on a face, a Pattern or a Mirror after a Fillet
     or Chamfer on a body whose box does not reach the origin: each
     builds on the trial, the later feature's picks still land, and
     it saves byte for byte as on `main`. A part moved and turned by
     the document's own move, the same.
   - (c) **The 14 cells that answer differently by place.** Twelve
     (a 4 mm and a 5 mm Fillet on the plate with a centred R4 slot,
     60 × 20 × 30 mm in the engineer's table, `slot_cutout_R4`) are
     refused as open at the origin and built when the
     plate is moved; two (a Fillet of 1e-7 on a hexagonal prism) are
     built at the origin and refused as unchanged at
     (100000, 100000, 100000). For each kind: what `main` shows at
     both places, whether the sentence a person reads on the trial is
     true of what was built, and whether the built body is right by
     hand (the engineer gives 31583.705 for 31551.773 by hand, written
     as "about 32000"). A part that `main` shows right and the trial
     refuses, at either place, is the finding.
   - (d) **The 13 rows of the tracked parts** (`rib.solid`, the two
     `pillow.solid` and the two `pillow-160-approx.solid`): what a
     person reads in Properties for each on both builds; identical or
     not.
4. **The other side, sampled:** twenty cells of your choosing from
   the 252-cell table, the 80 refusals on bent Sweeps and the tiny
   table, through the engine's door: as on `657968e6`.
5. **The changelog's entry** against what you saw: every sentence
   true of the trial. Three of its new lines are in an engineer's
   words (a stock that "runs its Boolean where it sits"); I rewrite
   them at the merge. Say what a person meets in each of the three
   cases, in the words you would use, so that I can.

**Runs:** the test binary of item 2 and your own probes; no whole
crate (the engineer ran the engine's, the app's `finish::`, the seven
guards and the volume gate on `d86cb939` and the model's on the same
tree, and I have recounted the logs: 493, 116, 44, 39 bodies, 919 and
4 ignored, none failed). `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` for
every cargo command and four threads for any program of yours; one
run at a time, in the foreground. The machine is shared and loaded.

The app is started only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`,
a file path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended
with the remote client's `quit`; never `kill` or `pkill` in any form;
never a window script under `timeout`; `solid --help`, `solid` alone
or an unknown flag opens a real window on the owner's screen. Never
Open, Import STEP, Save As, Export STL or Export STEP; never Save on
a document without a path. A part you keep is named
`.solid.unchecked`. `patch` in this shell fetches from the network:
`git apply` or `/usr/bin/patch`.

## Hand back

Your last message is the report and its only copy: clean or not clean
by the measure (no loss of work, no wrong part or number that the
branch brings), first; then items 1 to 5 with what you saw, the
take-out's lines, "`main` has it too" apart, every window's quit
confirmed, times from `date`, and every probe you did not run.
