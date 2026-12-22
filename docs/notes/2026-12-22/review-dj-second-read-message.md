# Review DJ, the second read: `shellwalls1`'s merge with `main` and `chamfersize1`, its go-on, and `chamfersize1` round 10, on the trial `6d198137`. The message to the reviewer (agy, its own conversation), 2026-12-22 (decisions N-681, N-684)

Review DJ: your report is ruled, and there is a second read, of what was added since.

Your four findings are `main`'s, as you showed, and do not hold this branch's merge (decision N-681); they are the next round of the class, with its list taken from the code, for a fresh engineer. Your section 6 goes into the changelog in your words.

## What is new since `40d617b9`

Your worktree is now detached at the trial **`6d198137`**: today's `main` with `chamfersize1` round 10 (`4f313589`) and `shellwalls1`'s head (`21b00369`), merged by git with no conflict. Your second worktree is `main` as before. In it, since the head you read:

- **A. The merge** (on `shellwalls1`: `49d8c4ba` merges `main`, `70f82d45` merges `chamfersize1` round 9, `93bab075` adds rows). The two branches met in five places of `crates/engine/src/mesh_engine.rs`. A Chamfer's exact attempt that fails is now built by a chain of four links (`chamfersize1`), and each link that cuts in triangles is to count the moves where it puts the body (`shellwalls1`). 44 rows send a Chamfer through links 2, 3 and 4 out to 1e9 and back.
- **B. The go-on** (`21b00369`, tests only): of eight counts that no test held, four are pinned by two documents that differ in one step (Revolve, Hole, the stock's count in link 2 and in link 3). Four are not (the blend's moves on the plain route and in link 2, the Shell's turn), as you found.
- **C. `chamfersize1` round 10** (`d0d74fea`, `4f313589`): two ends that `main` gained (an exact worker that could not start, or stopped) are kept out of the chain; one record of the app (`app/src/refresh/tests/approx1/cells.txt`, the shaft with its Pattern at 5) is moved to the chain's sentence, after its body was checked.

The three hand-backs and the messages they answer are in `notes/` (`shellwalls1-merge-chamfersize1-report-opus.md`, `shellwalls1-counts-goon-report-opus.md`, `chamfersize1-round10-report-opus.md`). They are claims to check.

## What is asked

1. **The five places.** Read each on the trial against both sides (`40d617b9` and `566c0563`): does each side's law still hold there? Then both sides' own tests: the chain's tests in the engine's lib and `crates/engine/tests/chamfer_size.rs`, the model's `chamfer_runs`; the model's `shell_documents` and `shell_walls`, the engine's `shell_flat`.
2. **The worker's two ends.** The engineer of `shellwalls1` wrote that the chain is not entered for them; on its head it was. Round 10 keeps them out. On the trial: the exclusion taken out of `chamfer_chain_entry`, the test red with its line; put back, green. Is keeping them out right? Say what a person sees with it and without.
3. **The links' counts.** Replay the 44 rows. Take out, one at a time: the stock's count in link 2, in link 3, the blend's moves in link 2, the blend's moves on the plain route. The engineer says the first two are red since the go-on and the last two stay green. Then a step to the side:
   - a Chamfer built by link 2 and one by link 3 (the rows say how they are made), out at 1e7 and brought back, in a hidden window: what Properties reads, figure and words, against the hand figure;
   - a Shell after a Chamfer that the chain built, far out and back: within its step? The engineer added no such row.
4. **The go-on's pins.** The four take-outs red. Link 3's row is held to a quarter of its hand figure where the others are held to 1e-4 or better: is the 4.5% what the engineer says (the kernel's own build on a stock a few last places off), or a count that is 4.5% wrong? Measure it at other distances and say which.
5. **The shaft, in a window.** The document of `refresh::tests::approx1::table_shaft_pattern_at_5`: opened in a hidden window, the Linear Pattern's spacing typed to 5. What Properties reads, against the engineer's hand figure (28279.78 mm³) and the same on `main`. The sentence names the Chamfer where it is the Pattern the kernel could not verify: is it true, and what would a person take it to mean?
6. **Owed runs on the trial:** the engine's whole crate; the model's three above; the app's `mass_properties::`, `export::` and `refresh::tests::approx1::` and every filter of `notes/app-source-guards.txt`.
7. **Anything else** in `40d617b9..21b00369` or in round 10's two commits that the above does not name.

For every finding: whether a person reaches it with the app's commands; whether `main` has it too, with `main`'s row; the document saved beside your report under a name ending `.solid.unchecked`.

## Rules

As in your brief: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one command at a time in the foreground; the count of the app's test runs read before each of yours, and with two there you wait; a window only as `MAKEPAD_HIDE_WINDOWS=1 ./target/release/solid --remote <file.solid>` with a private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, ended with the remote client's `quit`, never `kill`; the `solid` binary has no `--help`, and with it, alone or with a flag it does not know it opens a window on the owner's screen; never Open, Import STEP, Save As, Export STL or Export STEP, and no Save of a document without a path. Take-outs are restored and `git status --short` is empty when you end.

## The report

`report2.md` in your folder, and your last message the same text. Its first line is `Clean` or `Not clean`: clean means no loss of work and no wrong part or number that these changes make, or leave in what they say they repair. Then the findings, items 1 to 7 with their tables, every run with its start from `date`, exit, counts and seconds, every window and how it was ended, the probes you did not run and why, `git status --short` of both worktrees, and that nothing of yours is still running.
