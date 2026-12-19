# sweepdoubt1 stage 2: ii-a is the placing; go on to the commits (message to the Codex engineer), 2026-12-19 (decision N-540)

Your second pass decides it, and the stop was right by the letter of
my rule on two points that I now rule.

## Ruled

**The placing is ii-a.** On an arc the stations lie on the arc, except
the first and the last of each arc, which stay at the tangents'
crossings, so that the leg at each end follows the drawn tangent. Your
measurement is the reason: an end must be exactly square to its walls
for a finish on its edge to come out whole (12 right finishes broken
by ii, 22 by ii-b, 27 by ii-c, none by ii-a; 89.95 degrees still
leaves a strip).

**Law G (g1), as it now reads:** where the engine builds a curved wall
from triangles the vertices lie on the surface the drawing describes;
the one exception is the leg at each end of a Sweep's arc, which
follows the drawn tangent. Say that in the code where the stations are
placed, with the reason.

**The two points of my rule:**
- *The one cell outside its estimate* (the 30 degree bend at radius 30
  with the 15 mm round profile: 2776.358567 for 2775.826238, a miss of
  0.532 against an estimate of 0.359, written "about 2776", right): it
  is the end legs' share on a short arc. Accepted. What a person is
  promised is the written figure within its step, and that holds in
  every cell. It goes into the class test by name, held to today's
  reading, with a comment saying what it is.
- *"No worse than `main`" for area and centre* means: not outside an
  estimate or a step that it was inside on `main`. A written miss that
  grows inside both is rounding. Your table has ii-a better on every
  limit (area 81 / 29 / 0 to 0 / 6 / 0; centre 13 / 10 / 0 to 0 / 1 / 0).

## Go on

Everything under "Then" in the stage 2 message, with ii-a:

- The change as commits on `sweepdoubt1` (`sketch.rs`, `sweep.rs`),
  written as the code's own placing of stations, not as a projection
  applied afterwards if you can make it so without changing a figure;
  if you cannot, keep your form and say why.
- Tests generated from the lists, through the engine's door:
  - the class: every bent cell's written volume, area and centre
    within one step of the hand figure, and inside its estimate except
    the one named cell;
  - the later rows whose counts are right by hand on `main` (the end
    Fillets and Chamfers of the round bar and the tube among them)
    stay right: this is the test that holds the end legs, and it is
    the one that goes red when ii is put in ii-a's place;
  - the Hole after a bent Sweep against your integral;
  - the arms, Draft's four cells marked `draftdoubt1` and held to
    today's readings.
- `tools/gate/volumes.txt`: the one line, with the old raw figure, the
  new one and the hand figure 2870.788033 in the commit message.
- The changelog. What a person sees, with your first cell as the
  example. Still open, three lines: the triangle reading of a drafted
  round Extrude (`draftdoubt1`, your figures); and, found on the way
  and `main`'s (`sweepfaces1`): a Shell, a wall Fillet or a wall
  Chamfer on a bent Sweep is cut into more faces and edges than the
  shape has (your hollow round bar: 26 faces and 5 edges for 5 and 4),
  on this build as before it; give the counts.
- Two take-outs with their panic lines: the placing out (stations as on
  `main`): the class test red; ii in ii-a's place: the counts test red.
- Runs on the final head (`export CARGO_BUILD_JOBS=4
  RUST_TEST_THREADS=4`, release, offline, one heavy run at a time):
  the engine's whole crate and the model's whole crate
  (`--no-fail-fast`); `tools/gate/volumes.sh`. Not yours under the
  sandbox, listed as not run: the demo scripts and any window.

The stop rules of the stage 2 message stand (a Sweep on lines alone
changes; an end face moves; a Sweep that built on `main` fails; a file
outside the list is needed).

## Hand back

`report4.md` in your folder and your last message the same text, as
the stage 2 message asks. `git merge main` first (`docs/` only). The
sandbox and the rules are as before.
