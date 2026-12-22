# chamfersize1, round 8: the chain ends in `main`'s own build (to the round-7 engineer), 2026-12-20 (decision N-640)

Review CU's third read of your round 7 is in and is **not clean**,
on one finding. Its report:
`docs/notes/2026-12-20/review-cu-chamfersize1-report3.md` (shared
checkout). Read it whole first.

**What held, and it is nearly all of it.** Its own finding replayed
at two places and in windows on parts `main` saved: every edge cut,
"about 10900 mm3", Undo, Redo and the saved bytes as before. Your
three take-outs red. Two runs at once, a Shell before, a Mirror
after, a Sweep's and a Revolve's runs: all cut, the truth inside.
Three of the constant-angle rows match its hand figure to every
digit written. The seven new Rev270 builds are right. Its own hand
figure for the run is 23.72178 against your 23.720488.

**What did not.** Near the size that fits, on the Loft and the
leaning Loft with the 2 mm Fillet: at Size 1.95, 1.97 and 1.99
`main` builds exact on all three edges (10812.287349 at 1.95), and
the trial fails on the arc and on all three ("The edge is no longer
at the stored point. Pick it again."), cuts the bottom edge alone
from the bottom pick (shown 10883.943 ± 22.787, the run at Size is
10806.086: outside the figure), and leaves the bottom edge sharp
from the side pick. A part `main` saved at 1.95 opens with
"Chamfer 1 failed". Turned and scaled by 2.3 it is fine at 1.95 and
breaks at 1.99. When the triangles cannot cut on the exact stock,
`exact_stock_preview` falls back to the plain triangle route, which
is the route the second read broke.

## My reading of the break (to be measured, not taken)

At scale 1 it breaks from 1.95, where the Fillet's radius less Size
is 0.05, the chord of `Exact::triangles`; at scale 2.3 the same
quantity is 0.115 at 1.95 (fine) and 0.023 at 1.99 (broken). Four
points fit "the radius left is under the chord". If that is it, a
finer chord moves the break and does not end it: there is always a
Size nearer the fit.

## Ruled (N-640): the chain ends in `main`'s own build

A Chamfer is built by the first of these that can:

1. the kernel, exact at Size (an edge of constant angle);
2. triangles at Size on the kernel's triangles of the body before
   it, "about", with the kernel's sentence (your round 7);
3. **the kernel's own build as `main` makes it**, where 2 cannot be
   made or does not cut every edge of the run: shown "about", with a
   reason in plain words that this Chamfer is set back by less, or
   more, than Size where its faces do not meet at a right angle, and
   an allowance that holds the volume of the run cut at Size;
4. a failure only where `main` fails.

So the rule holds by construction and not size by size: whatever
`main` builds the branch builds, on every edge `main` cuts. Two
things follow:

- **Link 2 knows when it has not cut the whole run.** The check
  your table makes (every edge of the run cut along its length)
  belongs to the route, not only to the test: a result on fewer
  edges is not returned, it goes on to link 3.
- **Link 3 is not a new solver.** The kernel still has `main`'s
  build behind the refusal the branch added
  (`vendor/csg_brep_model/src/ops.rs`, "an exact chamfer needs an
  edge whose angle stays the same along its length"). What is asked
  of the facade is a way to ask for it by name. That is a change
  under `vendor/`: commits of its own, small, and I read it line by
  line before anything else happens to it (N-085).

**The allowance of link 3 must be true at every angle.** The whole
removal, which link 2 uses, is not enough here: `main`'s setback is
Size / tan(α/2), so the removal at Size is tan²(α/2) times `main`'s,
and past about 109.5 degrees that is more than twice. Say what bound
you use, from what the kernel or the engine knows of the angle along
the run (the facade measures the rails since N-511), and why it
holds.

## Stage 1: the measurement (no stop on what it finds)

1. The break: Sizes 1.90 to 1.9999 by stock (Loft, Lean, Taper, a
   Box as a Loft), scale (0.37, 1, 2.3, 10), place, and the chord:
   where link 2 stops cutting the whole run and what the cut's own
   error is there (the reviewer could not reach it from a test).
   Confirm or refute my reading.
2. What makes `main`'s build reachable on the branch, in lines of
   the facade; what the kernel knows of the angle along the run.
3. The class table with the near-fit sizes added (1.95, 1.97, 1.99,
   1.999 of the Fillet's radius, at each scale): the four counts
   before.

## Stage 2: the repair, in the same session

The chain as ruled; the near-fit rows stay in
`crates/model/tests/chamfer_runs.rs`, asserting the route each row
took, every edge cut, the truth at Size inside the figure, and the
reason's words; a take-out for each link, each alone, red on
content. And three smaller things from the review:

- the changed test's R = 2, S = 2 row names the sentences it
  accepts, and no others;
- after a Mirror or a Pattern of the chamfered body the shown
  figure's centre is 42 low (inside its 91): the kernel's normals
  are not carried through the copy. Carry them if that is small;
  if not, say what it costs and I queue it;
- Properties says "How far Chamfer 1 runs on round the edges
  tangent to it is not known on an approximate body", where `main`
  said "runs on … 3 edges, 48.054 mm in all". Links 2 and 3 walked
  that run on the exact body: say it, if the engine can hand it to
  the app through its own interface (no kernel type in `app`); if
  not, say what it costs.

The changelog's three sentences the review found false are made
true (I word the entry at the merge).

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one at a time; a command the harness moves to
the background after three minutes is still one at a time: none
overlapping, none left running at the hand-back.

- `chamfer_runs` before and after; the engine's whole crate; the
  model's whole crate; `tools/gate/volumes.sh`; the tracked parts
  with a Chamfer on `main` and on the head, as in round 7.
- With the change under `vendor/`: the facade's whole crate
  (`cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast`,
  inside `ulimit -t 7200`) and the kernel's
  (`cargo test --release --offline --manifest-path vendor/csg_brep/Cargo.toml --no-fail-fast`).
- In the app: `mass_properties::` whole and the seven guards.
  **Before every run of the app's test binary** read
  `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`,
  start only while it prints 0 or 1, and write the count you read
  beside the run.

No window; never `kill` or `pkill`; `solid` has no `--help`
(`solid --help`, `solid` alone or an unknown flag opens a real window
on the owner's screen); `/usr/bin/grep`, `/bin/cp`, `/bin/rm`;
nothing under `docs/`; nothing pushed, installed or fetched; no
other agents; commit on `chamfersize1` in `agyC` only; `chamferM` is
still yours for `main`'s behaviour.

## Hand back

Your last message is the report and its only copy: times from
`date`; a finding of your own first; the break as measured and
whether my reading held; the chain as built, link by link, with
where each is in the code; link 3's allowance and why it is true;
the four counts before and after with the near-fit rows; the
take-outs with their panic lines; the three smaller things, each
done or costed; the changelog's sentences; the change under
`vendor/` by commit; every run with exit, passed, failed, ignored,
seconds, and for the app's the count you read; what you did not
run; `git log --oneline --first-parent e8f9239a..HEAD`;
`git status --short` (empty).
