# `ribdraft1` stage 2: a wall as thick as asked beside a step. The message to the engineer (Codex, by a resume), 2026-12-22 (decision N-679)

ribdraft1: your measurement is taken as it stands, and the repair is yours, on your branch.

I worked the row again by my own arithmetic (the frustum's integral less the cavity's, and the Rib's box): 8007.1894 for the 0.5 mm wall with one opening. The hand figure is right and the engine's body is wrong, as you say: the wall at the foot of the Rib is thinner than asked.

## The law

On the route from triangles, a Shell's cavity on a body of flat faces is bounded by each face moved in by the wall, and the moved faces meet sharp (`docs/ARCHITECTURE.md`, "Plane intersections give flat stock mitred corners"). **A face that does not meet the face at hand takes nothing from its wall.**

Today `wall_layers` (`crates/engine/src/shell.rs`) sweeps one polyhedron, cut by every normal on the body, over every triangle, so a leaning face at one end of a part thins a wall at the other. How the sweep is made right is yours to design (a polyhedron per face from the faces it meets, the planes moved and cut, or another way), under these conditions:

1. **Nothing that is right today moves.** A convex body and every row of the engine's `shell_flat` tables keep their raw figures to the last digit a test reads; if one moves, the row is listed with its figure before, after and by planes. Every tracked part with a Shell keeps its volume (`tools/gate/volumes.sh`, and the model's `every_tracked_part_round_trips`).
2. **The class is held by a table generated from the lists that define it,** of real documents, on the three routes, each row's volume and area against the figure by planes within its written step:
   - stocks with a leaning flat face: a Draft either way on a rectangle, a Loft between two rectangles, a box with a Chamfer;
   - a step on it: a Rib on XZ and on YZ, a boss by Extrude, a pocket cut in;
   - walls 0.05, 0.5, 1, 2 and 5; one opening and two.
   The figure by planes is your `planes.py` construction, carried into the test as arithmetic of its own that reads no triangle. The 24 rows of the first table and your 90 are in it and are red on `main`.
3. **The six rows refused today** (outward Draft, Rib on XZ, 2 mm): built and right, or refused in words that are true of them; say which and why.
4. **Every other offset in the Shell's code made from a body-wide set of normals** (`shell.rs`, `shell/direct/`): listed, each with a document that shows it right or wrong. A wrong one outside `wall_layers` is reported and not repaired here.
5. **Cost in counts, not in seconds:** the Boolean's tools and the hull's points per Shell before and after, over the table, and the CPU of the engine's whole crate before and after.

Take-outs: the repair taken out turns the table red (give the panic line); the repair made wrong one step to the side (for instance, only the faces a face meets along an edge, and not those it meets at a corner) turns something red or is said to be equal.

## Not yours here

- An exact Draft on a sketch that is not a circle (`exact/recipe.rs`).
- A covered opening and a far-out Boolean: another engineer's stage 2 will change the same function after you (the acceptance after the walls are made, and where the Boolean is made). Keep your change inside how the tools are made, in commits of its own, so the two merge.
- Rounded corners on a stock with a curved face.
- Nothing under `vendor/`. Nothing under `app/`.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in the environment of every cargo command, one at a time, in the foreground: the engine's whole crate; the model's `shell_documents`, `shell_walls` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A program of yours keeps to four threads. A test takes its folder from `TempPlace`. No app and no window: the `solid` binary has no `--help`, and with it, alone or with a flag it does not know it opens a window on the owner's screen; do not start it. `patch` is an alias that fetches from the network in this shell: use `git apply`. The app's tests are not yours to run: name every test file you add (an app guard reads them) and say which app tests read a Shell's figure on a part of this class.

## The report

`report2.md` in the folder beside your prompt, and your last message the same text. First, in a paragraph: how the sweep is made now and what moved. Then conditions 1 to 5 with their tables (as `.tsv` beside the report), the take-outs with their panic lines, every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline main..HEAD`, `git status --short`, and that nothing of yours is still running.
