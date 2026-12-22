# `chamfersize1` round 11, on the batch: one more record of the class, in a test `main` does not have. The message to the engineer (Opus, by a resume), 2026-12-22 (decision N-690)

Round 10 is reviewed clean (review DJ's second read) and is in the batch. The node's run of the batch before it shows one more meeting of your chain with another branch's test. It is the class you listed in round 10, in a file that was not on your tree. A short round: forty-five minutes.

## What is red

The batch is `ready22b` (`31465347`): today's `main` with your round 10, `shellwalls1`, `shelldrop1` and `propswrap1b`. On the tree before it (the same code but for your round 10's two files and tests) the node's whole run gave, in the engine's crate, one red test:

```
---- far_shells_keep_their_route_and_their_figures stdout ----
panicked at crates/engine/tests/shell_far.rs:242:5:
4 of 54 far rows wrong:
Chamfer2 at 1e6: triangles, "The exact body was not taken (the exact kernel could not verify a normal offset of 2 mm on every shell face), so the Chamfer is cut at its size in triangles on the exact body before it."
Chamfer2 at 1e6: Triangles(""), the table says Triangles("the exact kernel could not verify a normal offset of 2 mm on every shell face")
Chamfer2V at 1e6: triangles, "The exact body was not taken (the exact surface failed its triangle check), so the Chamfer is cut at its size in triangles on the exact body before it."
Chamfer2V at 1e6: Triangles(""), the table says Triangles("the exact surface failed its triangle check")
```

`crates/engine/tests/shell_far.rs` is `shelldrop1`'s test: a table of 54 Shells far from the origin, each held to its route (exact, from triangles with a named reason, or refused) and, where exact, to a hand figure. The two rows are a post of radius 12 and height 20 with a 1.5 mm Chamfer on its top edge and a 2 mm Shell open at the bottom, sketched 1e6 mm out along X and along Y. The exact Shell is not taken there; your chain is entered because the part has a Chamfer; a link builds; the words are the chain's. The run before that one never reached this test: the engine's lib tests did not compile (what your round 10 repaired).

## What to do

Your worktree is switched to a new branch, **`meet22`**, at the batch `31465347`. Work there.

1. **The body first, then the record**, as for the shaft. For both rows, on the batch and on `shelldrop1`'s own head `1d022eca` (no chain): which link built; the raw volume and area; what is shown (figure, doubt, step); against the hand figure the test already works out (`hand(Stock::Chamfer2)`). Is the body right on both trees, and which is nearer? Is the sentence true of it? If the body is wrong on the batch, stop there and report: that is a repair of the product and not of a record.
2. **The test.** If the body is right: the two rows expect what a person now reads, the chain's sentence around the same reason. Do it so that the table's reason stays the table's and the chain's form is recognised around it, not by pasting the sentence in. And these two rows assert on what was built: the shown figure holds the hand figure within its doubt. A row from triangles is held to nothing but its words today.
3. **Only `crates/engine/tests/shell_far.rs` changes.** It is compiled only for tests, so the batch can still merge on the run it is in now (decision N-656 e) if this test is that run's only red. A product line, or a second file, ends that: if you need one, say why before you make it.
4. **The class again, on the batch's tree** (N-595). Your round 10 list was made on your branch. The batch holds three more branches' tests and records. Grep it whole for every reason the chain takes and every pinned sentence, as in round 10, and list what is new since that list with the reason each stays or moves.
5. **The other places of this table.** At 1e7 and beyond the same post keeps the kernel's own words. Say why the chain is not what a person reads there (a link that fails, an end the chain does not take), in one line per place, from a run.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, each waited for: the test red before your change and green after; the engine's whole crate on your head; the model's `chamfer_runs` and `shell_documents`. The app's tests are not owed: nothing they read changes. Read the count of the app's test runs before any you do start, in a call of its own, and start none on a count of two.

## The hand-back

Your last message is the report: what the body is on both trees against the hand figure; what the test now asserts; the class's new entries; every run with its start from `date`, exit, counts and seconds; what you did not run; `git log --oneline 31465347..HEAD`; `git status --short`; that nothing of yours is still running. Commit on `meet22`. No `--help` on the `solid` binary and no window: nothing here needs the app.
