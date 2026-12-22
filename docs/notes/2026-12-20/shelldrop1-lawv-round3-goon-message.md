# `shelldrop1`, law V round 3, the go-on: the message to its engineer (2026-12-20, decision N-658)

A go-on for round 3 of law V: review CQ's third read found your five repairs closed and one regression on real parts, from the rounding term of the plane bound.

The report is `docs/notes/2026-12-20/review-cq-shelldrop1-report3.md` on `main`, with its tables and two saved parts in `review-cq-shelldrop1-evidence3/` beside it. Your worktree's `docs/` is older: read it with `git -C /Users/edwardtan/git/solid-new show main:docs/notes/2026-12-20/review-cq-shelldrop1-report3.md`. The reviewer's probes are in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-cq/read3/` and may be reused.

## What held

All five hand-made faults are closed by the reviewer's own cases, not your tests: its three reproducers and one step on from each, a spline read as planar, and the axis tilt at half a turn. All four take-outs went red. It isolated `base_turn` where you could not: the cutter in the R12 stock shifted 3.3e-10 in X is refused with the term and accepted without it. 165,969 edge evaluations on disc, D and slot floors stayed inside their face boxes, so `face_reach` holds under arcs. Its 456 table rows show no route change. `e50ebddd` is right and asks more.

## The finding

**Ten Shells a person can make lost their exact result.** A rectangle sketched with its centre at X = 35 to 100 million mm, extruded and shelled: seven plain rows and three filleted ones are exact on `ready8b` and come from triangles on your head. The plain ones show the same figures; the filleted one reads "about 300000" where it read 309278.583, and loses its X and Z centres. A STEP export leaves the body out.

The cause is line 330:

```rust
let d_round = 128.0 * UNIT_ROUND * (p_mid.length() + origin.length() + wall.abs() + reach);
```

It charges the point and the origin 128 units each, so a small part 35 million mm out uses the whole distance budget on rounding alone. You measured the same threshold on a long bar and offered 16. The reviewer put 16 in and all ten routes came back.

## Ruled

1. **The constant is a count, not a guess.** Write down the operations between the stored numbers and `d_mid`, `tilt` and the plane through `p_mid`: the kernel's evaluation of the face's point and normal at the middle, the three differences, the dot, the wall, the cross. Give each its bound, sum them, double the sum. My own count is about fifteen units on `|p_mid|` (ten of them the evaluation of the point) and five on the rest, which doubled is 32. If your count is lower, the comment says why. The constant that comes out is the one in the code.
2. **One stated limit.** With that constant there is still a distance from the origin beyond which a plane cannot be verified. Say it in the function's comment in mm for a small part. I put it in the changelog's still-open list.
3. **Every term that charges the place.** Line 330 is new; lines 840 and 1175 are round 2's and charge the place too (16 and 128 units). List each such term with what it charges and the distance at which it alone uses up its budget on an ordinary part. If one of round 2's refuses a real chamfered or revolved Shell nearer than the limit of item 2, bring it to the same count.
4. **The table that holds it.** A generated test of real Shells far out: plain, filleted, chamfered cylinder and one revolved stock, sketched (not placed) at 1e5, 1e6, 1e7, 3.5e7, 5e7 and 1e8 mm, each asserting the route and the figures against the hand figures. Every row that is exact on `ready8b` is exact on your head up to the stated limit, and the reviewer's ten rows are among them. It goes red with 128 put back.
5. **The words of the refusal.** At lines 1923 to 1930 a rim that could not be verified is reported as "the inward offset does not reach the selected shell opening". That is the wrong sentence for a face that was not verified: the opening message is for an opening that is truly not reached. Nine of the ten rows read it.
6. **The guard.** `rev_bound_against_cone` accepts a budget up to 1/2 while leg (i) of its proof is good for small ones only. Refuse above `ANGLE`: all three callers pass at most that.
7. **The reviewer's case for `base_turn`** becomes a committed test with its take-out.

## Not in this go-on

- The three arms of the fast path (your finding C; the reviewer got 1.6 times the distance and 800 times the angle through them on both trees). They are queued as `lawvarms1`.
- The covered opening on a filleted block sketched at 1e7 mm, present on `ready8b` too. It belongs to `shellcover1`.
- The safe tilt of 2e-11 that the head refuses: a hand-made input, refused on the safe side.

## Runs owed

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a time, and the count before any run of the app's tests, as in your brief. Two reviewers and an engineer are running the app's tests on this machine now: a refusal is waited out.

- The facade's `ops::shell_check` tests, then its whole crate.
- The engine's whole crate.
- The app's `mass_properties::` and the 25 filters of `docs/notes/2026-12-20/app-source-guards.txt`.
- `tools/gate/volumes.sh`.
- Your four tables before and after once more, by the same program.
- Each take-out of this go-on, alone, red, restored, green.

## The hand-back

Your last message, as before: the count of item 1 line by line and the constant it gives, the limit, the list of item 3, the new table's rows, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, what you did not run, `git log --oneline e50ebddd..HEAD`, `git status --short`, and that nothing of yours is still running. Commits under `vendor/` are separate from any other.
