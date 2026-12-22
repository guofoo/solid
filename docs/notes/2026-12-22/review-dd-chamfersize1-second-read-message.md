# Review DD, the second read: `chamfersize1` round 9 (`566c0563`) on the trial `dfa8c3d7` against `main` `cac12ebf`. The message, 2026-12-22 (decision N-670)

You are review DD. A second read: the engineer answered your finding (a near-fit Chamfer on a circular draft, away from the origin, failed where `main` builds) and the class ruled on it: every way a Chamfer's exact attempt can end.

## What came back

- The engineer's report: `docs/notes/2026-12-22/chamfersize1-round9-report-opus.md` on `main`, copied into your folder as `read2/notes/`. The message it worked from is `chamfersize1-round9-message.md`, beside it there. Its scratch folder is not given to you: you measure with your own programs.
- First it merged `main` (`a1c7c519`), then five commits: `e693d170` (the chain takes every end but running out of time), `4f824a22` (your 36 rows and the near-fit stocks far out, as tests), `91e61a73` (a test repaired), `1d2e9e98` (two of `main`'s Shell tests moved to the branch's law), `566c0563` (link 3 takes `main`'s body only where `main` took it). Nothing under `vendor/` changed this round.

## The two trees

- `reviewS` is now at `dfa8c3d7`: `main` with the branch's head. `reviewSm` is now at `cac12ebf`: `main`. Both are clean. `main` has moved since your first read: it now holds two rounds of a Shell branch and one of another, and the branch has merged them.

## What is ruled on the engineer's own first finding

The engineer found one end it did not chain. A Chamfer whose Size is more than the width of the face beside an obtuse edge is refused on the branch and built on `main`. Its recipe: the path (0,0), (20,0), (20.75,1.299), (20.75,10), (0,10) extruded 10, a Chamfer on the 120° or the 150° edge; exact at 1, 1.4 and 1.49; at 1.6 and 2 "The face of Extrude 1 is 1.5 mm wide beside this edge. A 1.6 mm chamfer needs 1.6 mm."

Ruled (decision N-670): **the refusal stands.** Under the branch's law a Chamfer of Size S stands S along each face, and no such Chamfer exists on a face 1.5 mm wide; `main` built one smaller than asked (0.924 mm for 1.6). "Built wherever `main` builds" is about a route that fails, not about a Chamfer that is not the one asked. What it must be is true. So:

- the width the sentence names, against your hand figure, on edges of 100°, 120°, 150° and 170°, and on a face whose other neighbour is curved;
- Size just under the width, equal to it and just over: where it turns, and that it turns at the width and not at `main`'s setback;
- at the named width the same edge builds exact, with the volume right by hand;
- what the build gives for the document when the Chamfer is refused: is the stock before the Chamfer still built, and what happens to a feature after it;
- the other side of the same law: an acute edge where `main` refuses and the branch builds. Right by hand?

## What I need, in this order

**1. Your finding, replayed.** Your 36 rows on your own programs: built wherever `main` builds, the truth inside the figure, the words.

**2. The class.** The engineer lists 13 kinds of end and holds them by a test of 68 rows that forces each end through test-only hooks (`forced_end`, `passed_over`). The hooks show the wiring. They do not show that a real document reaching that end is built right. For every end a real document can reach, reach it with one (model commands only) and give the body, the figure with the truth inside it or not, and the words. Say which ends you reached and which you could not.

**3. Link 3's new hold** (`566c0563`). Twelve rows that round 8 built now fail "as `main` fails them" (the steep Loft at scales 2.3 and 0.37, your Hole row at 1.99 away). Confirm each on `reviewSm` with the same sentence. A row `main` builds and the trial fails is a finding. One step aside: the same stocks at other places and scales.

**4. The gap the engineer could not find** (its finding 6): the kernel fails to make the bevel at Size, `main`'s builds, and links 2 and 4 both fail. Hunt for a real row: tapered, leaning and lofted stocks with Fillets, near-fit sizes, far places.

**5. The chain is wider** (its finding 7). It is now entered for any recipe with a Chamfer whose exact build ends otherwise than by time, whichever feature ended it. Real documents where the Chamfer is not what failed: a Chamfer and then a Shell that is not exact; a Chamfer and then a Hole, a Rib, a Pattern; a stock that is itself not exact and then a Chamfer. For each: is the body right, is the truth inside the figure, and are the words true? They say the Chamfer was cut in triangles on the exact body before it. A body that `main` shows with one reason and the trial with another that is false is a finding.

**6. The Shell meets the chain.** The merge kept `main`'s Shell cache beside the chain's fields. A Shell after a Chamfer built by link 2 and by link 3: is each allowance in the figure once, not twice and not left out? The truth against the figure.

**7. Two of `main`'s tests moved** (`1d2e9e98`): the bevel's leg from c/tan(a/2) to c in `generated_bevel_shell_table…` and `thin_kernel_shells…`. Work a cone row and a wedge row by hand. Did any row lose an assertion?

**8. Take-outs.** T1 to T8, N1 to N5 and L3, each alone: red on the test it names, restored.

**9. The changelog's new sentences:** true?

## How a finding is weighed

Say for each finding whether a person reaches it with app commands or only hand-made input does. The first holds the merge; the second is listed and repaired after (decision N-645).

## Runs

As before: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one cargo command at a time, the engine and the model only. No app tests, no window. `MeshEngine::build_within` with 120 s of CPU for a build. A program of yours keeps to four threads. A saved document is named `.solid.unchecked`. No change is left in either tree: both `git status --short` are empty at the end.

## The report

`read2/report.md` in your folder, its tables beside it, and your last message the same text. Its first line is `Clean` or `Not clean`: clean means no loss of work and no wrong part or number that a person can reach. Then, first, anything you found that this message did not ask for. Then the ruling's five checks and each of the nine with what you ran and what it showed; every take-out with its panic line; every run with its start from `date`, exit, counts and seconds; the probes you did not run; `git status --short` of both worktrees; and that nothing of yours is still running.
