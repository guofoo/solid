# `shellcover1`, stage 2: a Shell from triangles is built where its stock is, and a Shell whose picked face stays covered is refused. The message to the engineer (Codex, by a resume), 2026-12-22 (decisions N-676, N-679, N-688)

Your stage 1 is ruled (N-676 d). Both causes are repaired, each by a law of its own, in commits of their own.

## Where you start

Your branch has no change of its own left: both trials are reverted. The trunk has moved, and you start on it.

1. **`git merge ready22b`** (`31465347`): today's `main` with `chamfersize1` round 10, `shellwalls1`, `shelldrop1` and `propswrap1b`. It is the batch in its whole run now and is not on `main` yet; if it changes before it merges, I send you the difference. What law 1 stands on is in it: `shellwalls1` counts every step that puts a body elsewhere in the doubt (`moved_through` in `crates/engine/src/exact.rs` on the exact route; `count_moves`, `Blend.moves` and `Exact::triangles_moved` on the route from triangles). Its reports are in `notes-stage2/`.
2. **`git merge ribdraft1`** (`c981bf7a`): a repair in the function you change. In `wall_layers` (`crates/engine/src/shell.rs`) the cavity of a flat-faced stock is now built from the planes that meet at each corner (`crates/engine/src/shell/mitres.rs`, `mitres::cutter`); the old erosion stays as the fall-back where the inset changes which faces meet. Git reports one conflict, in the module list of `crates/model/tests/shell_documents/main.rs`: both sides' lines stay. It is in review; what changes there, I send you. Its two reports are in `notes-stage2/`.

## Law 1: a Boolean on triangles is made where the stock is, not where the part is

- The Shell from triangles is built in the stock's frame and moved back, as Hole and Chamfer already are. Every route of it: the direct builder, the cavity from planes, the old erosion, the sampled route (the platform's `Op::Shell`), and the opening prism's union and difference on each.
- **The list.** Every call the engine makes into the platform's mesh Boolean and into its `Op::Shell`, and for each whether it is local. Rib and Pattern are not, and you measured them right at 1e7: they are in the list with their rows.
- **The move there and back is counted.** It is a move of `shellwalls1`'s class: the doubt pays for it through the functions named above. Rows: a Shell far out, and a Shell sent out and brought back, each written within its step.
- **Your 50 far rows** open; the 25 refusals of trial A build; the 404 clear rows stay clear, every figure inside its doubt.
- **Lofts far out, new since your stage 1.** On `main` a Loft sketched about 1e8 mm out and shelled is written as the whole Loft, to a step of 0.001: an L lofted to an equal L with a lean of 10 and a 0.5 mm wall reads 19999.999996 where 1900.232 is right; at ten and a hundred times the size with a 0.05 mm wall likewise. Another branch's engineer found it (`notes-stage2/loftmatch1-merge-round4-report-opus.md`, finding 2; its rows and its probe are in `notes-stage2/loftmatch1-r8/`). Those rows join your table: each is right within its step, or truly refused. Finding 1 of the same report (the sampled route writing negative volumes 1e8 out) is on that branch alone, through a hand-back `main` does not have. Say whether law 1, as you made it, covers a Shell handed to the sampled route by any caller.

## Law 2: a Shell whose picked face does not open into the cavity is refused

- The sentence: "A picked face is still covered. Try a thinner wall or choose another opening." The body before the Shell stays.
- The evidence is asked of every opening on every route from triangles, and of the exact route by itself: an aperture of area above the rounding, joined to the cavity's air. A hole of the stock's, another island or another opening is not that evidence. A builder's "cannot reach" is kept apart from "not supported". Fixed rays are not the check: trial B refused 17 good Shells.
- **The table** is generated from the lists of stocks, picks, walls and signed places, both sides of every bracket you measured, with clear controls. It asserts on what was built: a volume against a hand figure, or the refusal's sentence.
- The two generated tests that count covered Shells among their successes (`flat_stocks_by_wall_bevel_and_openings`, the cells named in your report) are changed in a commit of their own that names the cells.
- Every tracked part with a Shell is scanned: one that becomes refused is named.

## Nothing that is right moves

The engine's `shell_flat` readings, the model's `shell_documents` (with `ribdraft1`'s 600 rows and `shellwalls1`'s tables), `shell_walls` and `chamfer_runs`, the 109 tracked Shells and the table of volumes: a figure that moves is listed with its value before, after and by hand. A step that becomes coarser because the move is now counted is listed too, with the row.

## Take-outs

Law 1 out: your far rows covered again and the Loft rows wrong again. Law 2 out: the L and the lip built again. The count of the move out: a row red. Each alone, restored after.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in the environment of every cargo command, one at a time, in the foreground: the engine's whole crate; the model's `shell_documents`, `shell_walls`, `chamfer_runs` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A program of yours keeps to four threads, and a probe of yours is bounded: more than an hour of CPU is cut, and its table handed back with the rows not measured named. The app is not built, started or tested: say which of its tests read what you changed (`mass_properties::` and `export::` at least). Nothing under `vendor/` changes. A saved document is named `.solid.unchecked`.

## The report

`report2.md` in your folder, and your last message the same text. First, in a paragraph: what each law does, what it costs, and what is left. Then the list of law 1, the tables, the take-outs, every run with its start from `date`, exit, counts and seconds, what you did not run, `git log --oneline --first-parent be0eed1c..HEAD`, `git status --short`, and that nothing of yours is still running.
