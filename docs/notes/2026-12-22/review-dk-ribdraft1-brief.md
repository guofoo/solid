# Review DK of `ribdraft1` stage 2 (head `c981bf7a`, three commits on `main`): the brief (a fresh agy reviewer), 2026-12-22 (decisions N-679, N-682)

You are a reviewer on Solid, a CAD application in Rust on Makepad (`AGENTS.md`, `docs/ARCHITECTURE.md`). You wrote none of this code and start without its author's context. Read it, run it, and try to break it. Change nothing on the branch: probes are files of your own, removed before you end.

## What was wrong, and what the branch does

A Shell built from triangles on a part of flat faces made its walls too thin beside a step, wherever the part also had a leaning flat face: a drafted 80 × 60 mm block with a Rib, shelled at 0.5 mm, read 8006.971 mm³ where 8007.189 is right. The engine eroded the stock by one polyhedron cut by every face normal on the body (`wall_layers` in `crates/engine/src/shell.rs`), so a leaning face at one end thinned a wall at the other.

The law given (decision N-679): **a face that does not meet the face at hand takes nothing from its wall**; the moved faces meet sharp.

The branch (`git log --oneline main..HEAD` in your worktree: three commits) adds `crates/engine/src/shell/mitres.rs`: the cavity is built from the planes that meet at each corner, moved in by the wall. Where it cannot ("the inset can change that incidence", its own words), `wall_layers` goes on to the old erosion. Its table is `crates/model/tests/shell_documents/steps.rs`: 600 rows, five stocks by four steps by five walls by one or two openings by three routes, each against a figure worked from the planes.

In `notes/`: the measurement and the repair as reported (`ribdraft1-report-codex.md`, `ribdraft1-stage2-report-codex.md`, the tables of both), the message the engineer was given, the decisions and the common rules. The engineer's figures are claims to check, not facts.

## What is asked

1. **The fault, replayed, in a window.** Build the drafted block with its Rib and the 0.5 mm Shell with app commands in a hidden window, on your worktree's build and on `main`'s (the second worktree given to you is `main`): what Properties reads on each. Then three rows of your own choosing from different stocks of the table, each against a figure by **your own** arithmetic, not the engineer's program.
2. **The repair taken out.** The call to the new cutter removed: the table red, with its line. Put back: green.
3. **Where the old erosion still runs.** This is the part nobody has probed. Find documents of the class (a leaning flat face and a step) on which the new cutter gives up and the erosion is used: a wall thick enough that a face of the cavity vanishes (half a Rib's thickness and more), a neck that closes, a second narrow step elsewhere on the same body, a wall at the size where a bevel just disappears. For each: which of the two built it (say how you know), the figure against a figure by hand, and the same on `main`. Is a wrong figure still written with no word? By how much, at what sizes?
4. **A second Shell.** `wall_layers` takes a flag for a stock that an earlier Shell rebuilt, and the new cutter returns before that flag is read. A Shell on a shelled body of this class, and on a shelled body with no leaning face: right, refused, or wrong; and on `main`.
5. **Nothing that was right moves.** The engine's `shell_flat` tests; the model's `shell_documents`, `shell_walls` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`. Then twenty ordinary Shells of your own on flat-faced parts (boxes, L and T sections, a hexagon, a block with a pocket, with and without a Chamfer), on both worktrees: raw volume and area, the same or not.
6. **One step to the side.** A Draft on a hexagon; a Loft between two rectangles that are not similar; a step whose wall meets a leaning wall exactly; four planes at one corner (a pyramid's tip); a stock with a through pocket; the opening on a leaning face, and on the step's own side; the part placed 10 m and 1 km off, and mirrored; a wall of 0.05 mm on a part 2 m long. Each right, refused in words that are true, or wrong.
7. **Stopping.** A build stopped while the new cutter works ends as a stopped build and not as a wrong body or a hang.
8. **The app.** The app's `mass_properties::` and `export::` modules and every filter of `notes/app-source-guards.txt`.

For every finding say: whether a person reaches it with the app's commands; whether `main` has it too, with `main`'s row; the document, saved beside your report under a name ending `.solid.unchecked`.

## Rules

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in the environment of every cargo command, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A program of yours keeps to four threads. Before a run of the app's tests, count the runs of them on the machine (`ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`); with two there, wait for one to end.

A window is started only as `MAKEPAD_HIDE_WINDOWS=1 ./target/release/solid --remote <file.solid>` with a private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, and ended with the remote client's `quit`; never `kill`. The `solid` binary has no `--help`: with it, alone or with a flag it does not know it opens a window on the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document without a path. `patch` is an alias that fetches from the network in this shell: use `git apply`. A test takes its folder from `TempPlace`.

## The report

`report.md` in the folder beside your prompt, and your last message the same text. Its first line is `Clean` or `Not clean`: clean means no loss of work and no wrong part or number that the branch makes or leaves in what it says it repairs. Then the findings, each as above; then items 1 to 8 with their tables; every run with its start from `date`, exit, counts and seconds; every window opened and how it was ended; the probes you did not run and why; `git status --short` of both worktrees; and that nothing of yours is still running.
