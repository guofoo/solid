`v0141k` is merged and tagged as v0.14.2: fourteen demo scripts and 950 tests pass on `main`.
Fourteen for fourteen again, and "Use Pick" is a better repair than I asked for. Thank you.

One thing is left from today, and it is the one you flagged yourself: the exact build has
become slow. I measured it on `main` at v0.14.2 with nothing else running on the machine
(`SOLID_ENGINE_TRACE=1 ./target/release/solid --export-stl out.stl samples/<name>.solid`):

| Sample | Exact build at v0.6 (your table that morning) | At v0.14.2, idle machine |
|---|---:|---:|
| flange | 629 ms | 2,994 ms |
| bracket | 670 ms | 2,684 ms |
| plate | 115 ms | 704 ms |

That is four to six times slower, on a machine with nothing else to do. During the afternoon,
with other engineers building, three of them saw the flange pass the five-second deadline and
`demos/v0.6.sh` fail once and pass on the rerun. A person feels this as exact numbers that
take three seconds to arrive on a part that took well under one this morning, and on a
slower or busier machine as a part that stays "approximate: the exact build timed out" until
they edit it again.

## Rulings

1. **Find where the time goes, then take it back.** Profile the flange and the bracket at
   v0.6 and now, and account for the difference by cause (the triangle acceptance check, the
   boolean bounds and volume checks and their integrals, the finish guard, names and tags,
   the raised limits, anything rebuilt twice). I expect most of it to be work done more than
   once per body, or a check that integrates where a bound would do. The checks stay: every
   one of them answers a confirmed fault, and none may be weakened to get the time back.
   Target on an idle machine: the bracket and the flange under one second again, the plate
   under 200 ms. If a check cannot be made cheap, say what it costs and why it must.
2. **A build that times out is tried again.** When the document is quiet, a body whose exact
   build ran out of time is built again, a bounded number of times with a longer allowance
   each time (you choose; say what), and meanwhile its row says that it is being tried
   again. Only after the last attempt does it settle as "approximate: the exact build timed
   out". An edit supersedes the retries as it supersedes any build.
3. **The deadline measures the build's own work**, not time spent waiting for a processor
   behind other builds or other programs, as far as the two can be told apart. Say how far.
4. **Proof**: `demos/v0.6.sh` twenty times in a row on the release build while
   `CARGO_BUILD_JOBS=8 cargo build --release --offline` of a second copy of the workspace
   runs in a loop beside it (clone your worktree's sources into DIR for that; do not build in
   another engineer's worktree). All twenty pass, or you tell me which did not and what its
   reason row and the app's log said.

## How to work

Continue on a new branch from `main`: `git checkout -b v0143k main` in your worktree. Nobody
else is working right now, so `main` will not move under you. The test first where a test
can show it (a timing budget as a test must be generous enough not to flake: say how you
chose it). Then the release build, the whole suite, every script in `demos/`, the vendor
suites if you touch the facade. Do not edit `CHANGELOG.md`, `README.md` or `docs/`. Commit on
your branch. Same environment rules as before.

Report (final message, also appended to your REPORT under "Exact build time"): can the branch
be merged, yes or no; the table of where the time went and what each change took back; the
three samples before and after on an idle machine; the retry rule as you built it; the
twenty runs; the test and demo results. Do not paste source.
