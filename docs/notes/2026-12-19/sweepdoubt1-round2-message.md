# sweepdoubt1, round 2: short arcs (message to the Sweep engineer), 2026-12-19 (decision N-576)

Your commit round was read by a fresh reviewer with windows (review CO,
`docs/notes/2026-12-19/review-co-sweepdoubt1-report.md`, its probes
and parts in `review-co-sweepdoubt1-evidence/`). Inside the class you
built for, everything holds: the replays in windows of both builds,
both take-outs red, straight Sweeps byte for byte, twelve end finishes
within a step where `main` has six off, 48 documents saved by `main`
opening with the same picks and bytes, arcs over half a turn, full
circles, opposite bends. Your counts of 3, 6 and 1 outside half a step
were reproduced.

It is not clean on arcs shorter than your class's 10 degrees, and the
cause is one line of the placing (`crates/engine/src/sketch.rs:477`):
the first and the last station of an arc stay at the tangents'
crossings. Where `tolerance().segments` gives an arc two stations or
fewer, no station is on the arc and the body is `main`'s; where it
gives three, one is, and the written doubt shrinks while two legs keep
their excess.

- **F1, new on the branch** (`arc_6deg_R100_round_0.1`, three
  stations): the centre is written (5.23, 0.11, 0) at a step of 0.01
  for a hand figure of y = 0.120284, 1.03 steps off; `main` writes
  (5.2, 0.1, 0) at a step of 0.1, which is within its step. The doubt
  went from 0.028 to 0.0048 and the value moved less.
- **F2, `main`'s as well** (two stations or fewer, bodies identical
  on both builds): seven cells of its 3,600 more than a step off in
  volume or area (1.09 to 1.79 steps), and a quarter bend drawn as
  fifteen tangent arcs of 6 degrees (radius 5, a round bar of 2.5):
  "about 38.57" at a step of 0.01 for 38.553142, 1.69 steps.

## Law G (g3)

**A bent Sweep writes no figure more than one step from the hand
figure, however short its arcs and however many of them are chained:
the doubt it writes covers the legs that ii-a leaves at the tangents'
crossings, whatever the count of stations.** ii-a itself stands: an
end stays square to its wall, and no count of faces or edges that
`main` has right is lost.

## The round

1. **A table first, nothing committed.** The class: the reviewer's
   single arcs (1 to 45 degrees by one, and 60, 120, 150; radii 5, 15,
   30, 100, 200; sizes 0.1, 0.3, 0.5 of the radius; square, round, in,
   out, tube: 3,600 cells) and chains: a quarter and a half bend
   drawn as tangent arcs of 2, 3, 5, 6, 9 and 10 degrees, three radii,
   a square and a round section. Hand figures from your own integral,
   not from the reviewer's. On three routes as before. For the head
   and for each candidate: cells outside the estimate, outside half a
   step, outside one step, for volume, area and centre; and beside
   them your 270 bent cases and 30 straight controls, the 474 counts
   of faces and edges, the 577 later rows, the tracked parts and the
   demo figures (`v0.10`: 700 and 830 for 826).
   Candidates, at least: (a) the doubt gains what the legs at the
   crossings add, computed from the stations; (b) a least count of
   stations on an arc, the end legs still tangent, so that the legs
   are a small part of a short arc; (c) what you find better.
2. **Go on with the candidate under which** no cell of the short arcs,
   the chains or the 300 is more than one step from hand in volume,
   area or centre; no count among the 474 changes; no later row
   changes its state, sentence, stored pick or target; and no written
   figure of a tracked part or a demo fixture changes. A difference
   that is only rounding (raw figures agreeing to 1e-9, written
   figures within a step of hand both times) is not a change: list
   the cells and go on. Of two that pass, the one that changes fewer
   bodies. **Stop with the table if** none passes, or a count or a
   tracked figure would change.
3. **Commits:** the repair; the short arcs and the chains as a
   generated test beside the class's (`crates/model/tests/sweep_measures/`),
   F1's cell and the fifteen-arc chain by name; the changelog's first
   sentence made true of what is now checked.
4. **Done means** the repair taken out turns the new test red on F1's
   cell and on the chain; show the panic lines; put it back.
5. **Runs,** release, offline, four threads, one at a time, your own
   programs at four threads too:
   - first, alone, with nothing else of yours running:
     `cargo test --release --offline -p solid-model --test exact_profiles`.
     The reviewer's whole run of the model's crate on your trial was
     red on two of its tests ("the exact build timed out") while the
     machine's load was over 30; a whole run of another trial passed
     them the same hour at a lighter load. Report what you get;
   - the engine's whole crate; the model's whole crate
     (`--no-fail-fast`); the seven guards
     (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
     `tools/gate/volumes.sh`.

Your sandbox is on as before: no window, no demo script, no listing of
processes; those are the second read's and the node's. `sweepfaces1`
stage 2, which I stopped at 16:46 to lower the machine's load, waits
until this round is handed back; its message stands.

Hand back as `report7.md` in your folder and as your last message:
start and end from `date`; the table with counts for the head and each
candidate; the diff's file list; the take-out; the runs with exit,
passed, failed, ignored; what you did not run.
