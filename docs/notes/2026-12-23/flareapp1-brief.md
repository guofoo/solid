# `flareapp1`: three of the app's tests are red on the batch that brings law R, all on the part where a cylinder's foot touches a box's edge. To a fresh engineer (agy), 2026-12-23 (decisions N-753, N-717, N-725, N-734, N-340, N-103, N-342, N-551)

## What happened

The batch `ready22z` (`125aaa39`) is `main`'s code with two branches, each reviewed clean: `shellflush2` (the Shell of a flush boss: the engine's `shell` code and the vendored offset code) and `chamferflare2` (law R, decision N-717 c: how a Chamfer or a Fillet is cut from triangles; `crates/engine/src/finish.rs`, `crates/engine/src/finish/rails.rs`, `crates/engine/src/exact/span.rs`). Its whole run on another machine came back this morning: everything green but three of the app's tests. `notes/node-whole-ready22z.md` has the totals and the three failures word for word. Read it first.

Nobody had run those three on the batch. The engineer of `chamferflare2` works without the app, and its review ran the app's `mass_properties::` module and the guard list, which do not hold them. Your branch `flareapp1` starts at the batch's head and makes the batch green, with the cause known first.

## The part

All three tests stand on one part (decision N-340): **Box 1** 60 × 10 × 40 at the origin, **Cylinder 1** of radius 10 and height 10 at (0, 10, 10), **Union 1** of the two. The cylinder's foot circle (centre (0, 5, 10), radius 10) touches the box's front top edge (y = 5, z = 20) at its middle, (0, 5, 20). Four edge ends meet there, all tangent: the two halves of the straight edge and the two arcs of the foot circle. The finish is a Fillet of 2 mm or a Chamfer of 1 mm of the left half, picked at (−15, 5, 20).

- `app/src/finish/reach_table.rs`: the case `branch` (`app/src/finish/reach_parts/branch.solid`, `refused: true`), 10 of 12 cells red.
- `app/src/finish/reach_table.rs`, `all_three_failures_stay_on_the_bar_after_the_stack_chamfer`: the same part with three failed Fillets beside it (`docs/notes/2026-12-14/review-bj-evidence/stack.solid.unchecked`).
- `app/src/refresh/tests/bar_answers/support.rs`, `supports_on_both_routes`, the row `triangle`: a document saved by the app with that Fillet in it (`docs/notes/2026-12-15/finishsay1-stage1-evidence/parts/approx.solid.unchecked`).

**On `main`** the exact kernel refuses the finish ("cannot close the corner at (0.000, 5.000, 20.000)"), the window shows it on a body built from triangles and says that how far it runs on is not known on an approximate body. Decision N-340 records what the window showed then: 27095.478 mm³ for the Fillet and 27119.699 for the Chamfer.

**On the batch** the finish is refused in the kernel's sentence and no body of it is drawn.

## What I have read and computed, and not run

- Law R as ruled (N-717 c): (1) a cut from triangles reaches the ends of both its rails; (2) it is checked there on the body built, a link that fails is not taken, and where none passes the finish is refused in `main`'s words; (3) on a straight run between flat faces the exact body's envelope is what the faces allow; (4) a triangle figure holds the hand figure within its doubt, and the doubt is not widened to do it.
- On the batch `finish.rs` refuses where a rail is not complete on the body built (`if !blend.rails.iter().all(|rail| rail.complete(result, size))`), and `straight_tool` gives "unverified end" where `rails::trace` finds no end. The batch's vendored change is all under `vendor/csg_brep/src/offset/` and `kernel.rs`. So I take the refusal to be law R's check and not the other branch's change. That is a reading.
- My arithmetic for the part. The stock is 24000 + 1000π = 27141.593 mm³. The picked half alone, cut straight from x = −30 to x = 0, removes (1 − π/4) · 4 · 30 = 25.752 mm³ as a Fillet of 2 and 0.5 · 30 = 15 as a Chamfer of 1: 27115.840 and 27126.593. `main`'s figures in N-340 are 20.362 and 6.894 below those; I do not know how much of that is the cylinder's facets. At z = 18, where a 2 mm Fillet's rail runs on the top face, the foot circle covers x from −6 to 6 (36 + 64 = 100): from x = −6 to the end of the pick the rail on the top face is under the cylinder's foot. A straight cut of the picked half would then undercut the cylinder there, and no finish of that edge is such a body.

## Asked

**1. Measure first** (thirty minutes of this; no product code changed).

a. The three tests by name on the batch: red, with the node's panic lines.

b. Through the engine, by a probe in the model's tests (no app needed): the part with the Fillet and with the Chamfer, on `main`'s code (the base folder) and on the batch. For each: the route, exact or not, the sentence, the raw volume and area, the doubt, the written figures. On `main` also what the body is at the end of the cut: the faces within 3 mm of (0, 5, 20) and of (−3, 5, 19), each with its normal and area, and the volume against the two hand figures above with the stock's facets counted (the stock's own raw volume on triangles says how much the facets take).

c. Which line refuses on the batch: `rails::trace`, the check on the body built, or something else. Shown by taking each out alone and saying what is then built, with its figure.

d. Whether the situation of N-340 still exists on the batch: a finish that the exact kernel refuses and the batch still builds from triangles and shows. Look in the app's and the model's tests for the sentence "not known on an approximate body" and for parts built that way, and try at least six parts a person can make where the kernel refuses a run and the picked edge ends at true corners. Name what you find, or say that you found none and what you tried.

**2. Then repair, by what 1 shows. Both arms are ruled here, so that you do not stop to ask.**

**Arm A: the refusal is law R's check, and `main`'s body on this part is not a finish of that edge** (the cut ends unproven: an undercut under the foot, a figure that is neither hand figure within its doubt). Then the batch is right and the three tests hold what the old triangle route left, as two tests did in N-725 (b). They move, and each keeps its subject:

- *The case `branch`.* On the batch the finish of this part is refused by every route, in the kernel's sentence, with no item added and the part shown as it was. The twelve cells assert that, with each expected sentence written from the code that makes it and not copied from a run. If 1 (d) found a part where the kernel refuses and triangles still build, a case of that part is added and keeps the old subject (the reach said before the build, then "not known on an approximate body", N-340). If none exists, say which lines of the app can no longer be reached and leave them: they are listed for me, not removed in this round.
- *`all_three_failures_stay_on_the_bar…`.* Its subject is review BJ's: the receipt of a finish and three failed features' sentences on one status bar (`docs/notes/2026-12-14/review-bj-chainsay1.md`). It needs a first finish that is created. Take the longest receipt the batch can give on that document and say which it is. The assertion that the hint's width is 0 and whatever follows it stay.
- *`supports_on_both_routes`, the row `triangle`.* Its subject is Sketch on Face on a flat face of a body built from triangles (the sentence `FIXED`). It needs a document whose last body the batch builds from triangles. Make one with the app's own model code, as a file beside the app's other test parts (not under `docs/notes/`), and keep the other 28 pairs untouched.
- *A saved document.* `approx.solid.unchecked` was saved by the app on an earlier `main` with the Fillet in it. Say what a person reads when it is opened on the batch, through the app's test harness and not a window: the tree, the status bar, the Properties lines, word for word; that the document keeps the Fillet and its values; that saving it again changes nothing in the file. Hold that as a test.
- *The engine's answer is held where the engine is tested.* The part goes into the model's tests beside `crates/model/tests/chamfer_flare/` as rows of its own: both finishes, the refusal with its sentence on both routes, and beside them one row that is built (the same Box and Cylinder with the foot 5 mm clear of the edge) at its figure by hand within its doubt.

**Arm B: the batch refuses a cut that is right** (`main`'s body on this part ends where the faces end, with no undercut, and its figure holds a hand figure within its doubt), or the refusal does not come from law R's check at all. Then the batch has a fault. First the failing test in the model's tests: the part, the figure by hand. Then the cause, then the repair where the cause is, in the engine, keeping law R's four rules, with `chamfer_flare`'s tables green and its counts as they are (exact 274, one triangle volume outside its doubt, none newly refused). The three app tests then pass as they stand, and none of them is changed. If the cause is under `vendor/`, change nothing there: write the cause, the smallest patch as a diff file in your folder, and go on with everything else.

If 1 shows a mixture (the Fillet one arm and the Chamfer the other), each finish goes by its own arm, and you say so first in the report.

**3. Take-outs** (N-103), each alone, one panic line each, restored, green: in arm A, the batch's check taken out makes the new model rows and the moved app tests red; in arm B, your repair taken out makes the new model test and the three app tests red.

**4. Runs**, release, offline, four threads, in the foreground, each with its start from `date`:

- the three tests by name;
- the app's `finish::`, `refresh::` and `mass_properties::` modules whole, and the filters of the guard list (`notes/app-source-guards.txt`). Before each run of the app's tests, in a step of its own: `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`. With two there, count again two minutes later; never start a third;
- the engine's unit tests (`cargo test --release --offline -p solid-engine --lib`);
- the model's `chamfer_flare`, `chamfer_runs`, `chamferend` and the binary your new rows are in;
- `tools/gate/volumes.sh`.

This work opens no window: the app is not started, hidden or otherwise.

**5. Not asked.** No change to law R's rules, no threshold moved, no doubt widened, no test dropped, no assertion weakened to pass. A test of the app that you find red and that is not one of the three is named first in the report and left.

## The report

`report.md` in your folder, written as you go. First line: "Arm A", "Arm B" or the mixture, and whether the three tests are green on your head. Then items 1 to 4 in order, each table as a file in your folder and named; every run with its start from `date`, the count before a run of the app's tests, exit, counts and seconds; what you did not run and why; the list of files changed over `125aaa39`, with the guards for those under `crates/engine/tests`, `crates/model/tests` and `app/` (N-551); the branch's head; `git status --short`; and that nothing of yours is still running.

Two hours.
