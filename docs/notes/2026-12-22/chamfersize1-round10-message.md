# `chamfersize1` round 10: what the node's whole run of the batch found. The go-on to the engineer (Opus, by a resume), 2026-12-22 (decision N-680)

chamfersize1: round 9 is reviewed and ruled clean for the merge (N-674), and the node's whole run of the batch with it is red in two places that are yours. A short round, on your branch.

The run (`docs/notes/2026-12-22/node-whole-ready19-92cf6f4c.md`): `main` with `workerfinal1` in it, `shelldrop1`, `propswrap1` and your head `566c0563`. Model, volumes, 34 demos, the kernel's and the facade's crates green. Red:

## 1. The engine's lib tests do not compile on `main`

`every_end_of_a_chamfers_exact_attempt_is_taken_by_the_chain_or_kept_as_on_main` matches on every end, by your design without a wildcard, and `main` gained two with `workerfinal1`: `Approximation::WorkerStart` and `Approximation::WorkerStopped`. Cargo then ran none of the engine's tests on the batch.

- `git merge main` first (a merge commit, no rebase).
- The engineer of `shellwalls1` met this when it merged your head (`70f82d45` on `shellwalls1`) and put both in your list as ends that give up the way time does: the chain is not entered and they keep their own words. Read what it wrote (`git diff 566c0563 93bab075 -- crates/engine/src/mesh_engine.rs`, that test only). Judge it: is that right for each of the two, or should the chain take one? Say why. If it is right, write the same lines, so that the two branches merge without a conflict.

## 2. A recorded line holds `main`'s words for an end the chain now takes

`refresh::tests::approx1::table_shaft_pattern_at_5`: the four cells (Open, TypedNear, UndoBack, Redo) agree with one another and read "about 60 x 28 x 28 mm, about 28000 mm3 (approximate: The exact body was not taken (the exact kernel could not verify this shape), so the Chamfer is cut at its size in triangles on the exact body before it.)". The record `app/src/refresh/tests/approx1/cells.txt` holds "(approximate: the exact kernel could not verify this shape)".

- **Is the body right?** In that document the Chamfer is an earlier feature and the row is the Linear Pattern after it. What ends the exact attempt there, the Chamfer or the Pattern? What does the chain build, by which link, and what did `main` build: both volumes raw, against a figure by hand. If it is the Pattern that the kernel could not verify, is the sentence true of this body, and is the Chamfer on it now at its Size where `main`'s was not?
- If the body and the words are right, move the record's line the way the file's comment says (`APPROX1_TABLE`). If not, stop there and report: do not move a record to fit a wrong body.
- **The class** (N-595, for words as for figures): every record, pinned sentence and expected line in the repository that holds the words of an end the chain now takes: the app's tests and their records, the demos' expected lines, the README and the changelog. List each, moved or not, and why. Only one test was red on the node; say what else you found that no test holds.

## Runs

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time. Before each run of the app's tests count the runs of them on the machine in a call of its own; with two there, wait for one to end.

- The engine's whole crate (its tests have not run on the batch at all).
- The model's `chamfer_runs`.
- The app's `refresh::tests::approx1::` (the whole module), `mass_properties::` and `export::`, and every filter of `docs/notes/2026-12-20/app-source-guards.txt`.

No window is needed. If you start one: only as `MAKEPAD_HIDE_WINDOWS=1 ./target/release/solid --remote <file.solid>` with a private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, ended with the remote client's `quit`; the `solid` binary has no `--help`, and with it, alone or with a flag it does not know it opens a window on the owner's screen.

## Report

As your last message: what each of the two is now; the answers of item 2 with their figures; the class's list; every run with its start from `date`, exit, counts and seconds; what you did not run; `git log --oneline --first-parent 566c0563..HEAD`; `git status --short`; and that nothing of yours is still running.
