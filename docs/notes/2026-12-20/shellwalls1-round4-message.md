# `shellwalls1`, round 4: the message to round 3's engineer (2026-12-20, decision N-650)

Round 4 of shellwalls1: review CW read your round 3 and found everything you repaired holding, and one wrong number that your round now lets a document reach. Two more items go with it.

The review is `docs/notes/2026-12-20/review-cw-shellwalls1-report.md` on `main` (`git -C /Users/edwardtan/git/solid-new show main:docs/notes/2026-12-20/review-cw-shellwalls1-report.md`). Read it whole first. The reviewer's files are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cw/` (`probe/`, `cases/`, `py/hand.py`, `out*/`): read and copy from them, do not write there.

You work where you did: worktree `/Users/edwardtan/git/solid-new/.worktrees/new/shellW`, branch `shellwalls1`, head `1806f58e`. Do not merge `main` in. Do not touch `CHANGELOG.md`: the wording is mine at the merge, and a batch already carries a resolution of it.

## What merges when

Your round 3 is in a batch with the two branches in front of it, and that batch's whole run is queued on the Mac mini for about 18:05. If it is green, round 3 merges with the three items below written into the changelog's still-open list, and round 4 follows as a merge of its own after its review. So nothing waits on you, and nothing is cut short for a deadline: do it properly.

## Item 1 (the reviewer's finding 1): a centre written with a stated error of zero

- Far out (2.8e11 mm and beyond) the centre of mass is written to 0.001 with an error of 0, up to 199 steps from the hand figure: edge stock, scale 1000, wall 0.5, both ends open, at 5.52e12 mm on every axis, Cx written 5519117041771.272 for 5519117041771.471. 55 of 924 built rows of the reviewer's sweep G3. Volume, area and sides are right on those rows.
- The cause as the reviewer read it: `Mesh::size()` (`crates/engine/src/digits.rs:245`) takes the size from `Mesh.min`/`max`, which are `[f32; 3]`; far out they collapse, the size is 0, and `shown_centre`'s error, `2·V.error·size/V`, is 0. Your placement spread is in `V.error` and is multiplied by that 0. `main` has the same code and refuses these bodies; your round is what builds them.
- **The law:** a centre is written within its step wherever the body is built, and a coordinate is never written finer than the doubles at that place are apart.
- **The class, not the row.** List every place in `digits.rs` (and anything else that writes a figure) where a figure or its error takes a size or a bound from the `f32` `min`/`max`, and say for each whether it can go wrong far out. Repair each that can: the size from the `f64` bounds the mesh already carries, and the corners' own rounding at that place in the centre's error. Volume, area, size and centre are all in the class until you have shown otherwise.
- **The table** (`crates/engine/tests/shell_flat/places.rs`): the centre asserted for every stock, draft and edge included (it has none for them today), and the sides for draft and edge; the reviewer's G3 rows just above the edge of the refusal put in; both engines (`mesh_only` and `new()`: the reviewer ran G3 on `mesh_only` alone).

## Item 2 (the reviewer's finding 2): a Shell moved after it is built

- The same fault on `main` and on your branch: 116 rows of the reviewer's G1 off by up to 9 steps from 3.35e8 mm outward; 14 draft rows that `main` writes right are wrong on the trial, and 72 go the other way.
- A document reaches it: a 200 × 240 × 120 Box with a 0.05 wall, both Y ends open, moved to (−334664010.6) on every axis and unioned with a 1 mm Box 2 mm away is written 7678.602 at a step of 0.001, where the body by hand is 7678.6. At scale 1000 and 4.6e10 it is written 76804000 for 76799761 at a step of 1000.
- The cause as the reviewer read it: round 3 counts the rounding of the place only where the Shell is built (`direct::placement` on the Shell's own mesh). `Placed`, `Pattern` and `Mirror` with `keep` do not count it again where the copy stands.
- **The law:** a figure's doubt includes the rounding at the place where the body stands, by whichever construction put it there.
- **The class** is the list of constructions that put a body somewhere else: name them from the engine's own enum and hold each with rows built of real documents, against hand figures: the Shell then moved, the document above, a Pattern of a Shell, a Mirror with `keep`, and a body that is not a Shell moved the same way (so that it is shown whether this is Shell's alone).
- If counting it again costs a digit close to the origin, say how much and where: the reviewer already measured a lost digit at 3 km (finding 4: "about 7677.6" where `main` wrote 7677.600 with a raw miss of 1.1e-5). A bound that is true and a decade too wide near the origin is to be made tighter here if it is cheap, and reported if it is not.

## Item 3 (the reviewer's finding 6 and the table's gaps)

- `places.rs` asks `engine().build()` on `MeshEngine::new()`; a check that a body is exact asks with the last allowance, `build_within` with 120 s of CPU (decision N-638).
- The table's places are diagonal multiples of the size alone: add one axis, a negative place and one that is no multiple of the size, as the reviewer's G1 has them.

## Not yours in this round

- The reviewer's finding 3 (Properties clips Box 3's volume) is queued under another name.
- Finding 5 is `exactdoubt1`, in work elsewhere on a branch that carries your round 3.
- The changelog.

## Runs

- Yours: the engine's whole crate; `shell_flat`; the model's `shell_documents` and `shell_walls`; the app's `mass_properties::` module (decision N-635). Every cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time.
- The app's tests start only on a count of 1 or less, read in the same command and refused otherwise:
  `n=$(ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'); if [ "$n" -le 1 ]; then <the run>; else echo "refused: $n runs"; fi`
  Write the count beside each run.
- Not yours: the model's whole crate, the app's whole crate, the demos. They run on another machine at your hand-back (decision N-648).
- No window is needed. If you open one all the same: hidden only (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), ended with the remote client's `quit`, never a signal; the `solid` binary has no `--help`, and `solid` alone or with an unknown flag opens a real window on the owner's screen.

## The hand-back (your last message, the only copy)

- For each item: the law as you hold it, the class as you listed it, what you changed, and the take-out (the repair out, the test red with its line, the repair back, the tree clean).
- The table's counts before and after, and every row that changed its written figure near the origin.
- Every run: the command, when it started, the count read, its exit, passed / failed / ignored, seconds.
- What you did not run or could not decide.
- `git log --oneline 1806f58e..HEAD`, `git status --short`, and that nothing of yours is still running.
