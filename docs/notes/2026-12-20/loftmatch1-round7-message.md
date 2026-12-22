# loftmatch1, round 7: a Shell on the new Lofts, on top of the batch that repairs the Shell (to the same engineer), 2026-12-20 (decision N-628)

Review CC's third read of your round 6 is in and is **not clean**.
Its report: `docs/notes/2026-12-20/review-cc-loftmatch1-report3.md`;
its tables, logs, scripts and 47 saved parts:
`docs/notes/2026-12-20/review-cc-loftmatch1-evidence3/`. Both are in
the shared checkout (`/Users/edwardtan/git/solid-new/`), not in your
branch: read them there. Read the report whole first.

**What held, and it is a great deal.** The class of 84,672
combinations (away from the origin, three scales, three planes,
sixteen orders): 60,480 bit for bit `main`'s, none the same triangles
in another order, 24,192 other triangles. Eight Lofts in 1,345 tracked
parts bit for bit. 188 measures in preview and final, all right on
your build against 151 and 180 on `main`. The nine Chamfers and the 84
generated ones. The three take-outs red. Round 6 did what it was asked.

**What did not** is mostly not your code, and that decides the shape
of this round.

## The findings

1. **The opening is filled.** Four rectangular sections (40 × 20,
   30 × 20, 20 × 20, 20 × 30 over 25 mm), the top open, walls of 1.7
   and 1.9 mm (`proof-E-2-4-0-17.solid.unchecked`,
   `proof-E-2-4-10-19.solid.unchecked`): the final answer is
   14166.667 mm³ to a step of 0.001. That is the Loft itself. The
   history row says success. By hand 5037.533 and 5634.168. `main`
   writes 5000 and 10000 at steps of 1000 and 10000, which hold.
2. **A leaning wall is too thin at the opening.** 3410.267 written to
   0.001 where the hand figure is 3410.750
   (`proof-E-2-2-10-10.solid.unchecked`; `main` writes 3000 at a step
   of 1000). Of 346 rectangular Shells your build completes, 228 miss
   the hand figure by more than their step; for 156 of them `main`'s
   written figure is proved to hold (`changes.tsv`).
3. **(g) at the rule's edge.** Widening one section by 4e-10 to 1e-9
   mm gives the old rule's sixteen triangles in order, four points
   moved by 1e-10 mm, and sixteen tags added
   (`B-width-4e-10.solid.unchecked` and four more; `threshold.tsv`;
   `sections.rs` 178 to 188 and 360 to 363). No wall was seen to
   change.
4. Smaller: ten walls at 1e-6 from similar are refused on your build
   and built on `main` (`limit_walls.tsv`); the fourteen refusals of
   round 6 all say "The shell walls do not close"; the changelog's
   general sentence on the chord fails on a 1300 × 130 rectangle
   turned 76° over 700 mm (0.0244 mm; `large.tsv`), and the 1e-4°
   example's figures have moved (`record.tsv`).

## Where 1 and 2 come from (N-628)

`check_volume` in `crates/engine/src/shell.rs` passes a Shell whose
volume is under its stock's by rounding alone
(`material < volume(source)`), and the triangle Shell offsets a leaning
flat wall short at the lip. Both are `main`'s code. `main`'s Lofts
never meet them because they are not flat-faced. A drafted Extrude
does, and another reviewer measured it this morning on `main`: a
drafted 80 × 60 × 40 block with both ends open reads 9832.236 for
10852.808 by hand, with no word. Your Loft of straight-sided sections
is flat-faced, which is right for the Loft, and that takes it to this
Shell.

The repair for flat stocks exists and was read clean today:
`shellwalls1` builds the inside directly from flat faces
(`crates/engine/src/shell/direct/`) and refuses a result that left no
cavity or lost a wall (`crates/engine/src/shell/verify.rs`: "The
shell did not leave the requested walls and cavity. Try another
thickness."). **So `loftmatch1` does not merge ahead of it, and this
round stands on the batch that carries it.**

## The batch you stand on: `ready5`

`ready5` (`d3ad3090`) is today's `main` (which gained a batch of five
other branches at 08:39) with `chamferabout1` and `shellwalls1` and
three changelog commits of mine. It is not on `main` yet: its whole
run is made on another machine today. I built it here and ran the
engine's crate and the model's two Shell programs on it before
writing this (the result is in the note the architect sends with this
message). If the batch changes before it merges, I tell you; merge
the commit I name and no other.

**Step 1. `git merge ready5` on `loftmatch1`.** One conflict, in
`crates/engine/src/mesh_engine.rs`, in the arm that builds a Fillet
or Chamfer from triangles, and it is yours (N-069). The two sides:

- *Yours:* `let edges = crate::finish::carried_picks(graph, source, &mesh, body, edges, stop);`
  then `let (node, uncertain) = crate::finish::blend(graph, source, &mesh, &edges, *size, round, stop)?;`
- *`chamferabout1`'s:* `crate::finish::blend` no longer returns a
  pair. It returns `Blend { node, uncertain, steps, chains }`
  (`crates/engine/src/finish.rs`), and the arm now checks what was
  built: `crate::finish::check_blend_body(&result, &blend.chains, *size, round)?`,
  then for every step of the blend it measures the stock, each cutter
  and the result about the middle of the stock's box
  (`finish::bbox_mid`, `finish::volume_about`) and refuses a cutter
  that is no solid and a cut that lands outside what the stock and
  the cutters allow (`mesh_boolean::check_volume_with_noise`), never
  on a volume inside its own rounding (`1e-12` of the summed
  magnitudes). That is law A1 (c) of `chamferabout1` (N-602): a
  Fillet or Chamfer of triangles that does not close, or leaves a
  picked edge unchanged, fails with a sentence.

Git joined `finish.rs` itself without a conflict; the struct there
already has your `uncertain`. Both must stand: your carried picks go
into the blend, and every check of theirs runs on what it builds.
Then both sides' tests, green (N-461): yours (the engine's Loft tests
and the five model Loft programs), `crates/engine/tests/chamferabout1.rs`,
`crates/engine/tests/shell_flat`, the model's `shell_documents` and
`shell_walls`. A saved finish on a Loft's side edge that
`chamferabout1`'s checks now refuse is a finding: say which, with the
sentence.

## Step 2. Measure before you repair

On the merged head, with nothing else changed, replay the reviewer's
Shells and write down what the union does. A measurement has no stop
on what it finds (N-543): finish the table whatever it shows.

- the two files of finding 1 and the two of finding 2;
- all 360 rectangular Shells of `changes.tsv`, each against the
  reviewer's hand figure (`trial_hand`), by the display worker's final
  answer;
- the fourteen refusals of round 6 and the ten walls of
  `limit_walls.tsv`.

For each: built and inside its written step; refused, with the
sentence; built and outside its step; built as its stock. Write each
row before its build starts and complete it after; every build inside
a CPU limit (`( ulimit -t 900; … )`). Send me nothing in between:
the table and its four counts go at the top of your report, under
"What the batch alone changes".

## Step 3. What is still wrong is this round's to repair

**The rule (N-628).** A Shell on a Loft writes no figure outside its
written step, and is never its stock. Where the Shell cannot be built
right it is refused, in words that are true of that part. A right
body is better than a refusal; a refusal is better than any figure
outside its step.

How is yours to choose and to say: the direct builder taking these
solids if it does not already; the check refusing what it cannot
vouch for; `check_volume` meaning what it says (a Shell is less than
its stock by more than the rounding of the two sums). If you change a
check that every Shell passes through, the cost is everything that
passes through it: the 109 tracked Shells' final answers the same as
before, and the model's whole crate.

**Held by a table generated from the class** (N-103), built of real
documents, asserting on what was built against a hand figure: the
sections (the reviewer's rectangles, and beyond them: other
proportions, three and four sections, straight and leaning), the
walls, the openings, at the origin and away from it and turned
(N-602), at three scales. The hand figure by the reviewer's method
(each side plane moved in by the wall, neighbours intersected, the
section integrated above the floor; `walls.py`) or one of your own
that you check against it.

## Step 4. (g) by the triangles

Law J (g) as N-621 made it: a mesh is its points, its triangles in
order and its tags; a Loft that is the solid it was on `main` is the
mesh it was on `main`. Your rule decides by a limit on the sections
(`Turn::is_identity`, `parallel`), and just past the limit the new
construction gives the old rule's triangles with other points and
with tags. **Decide by the triangles:** where the new construction
gives the old rule's triangles in order, the mesh is the old rule's,
points and tags. If there is a case where that is wrong (the same
triangles and truly another solid) or its cost is real, show the case
or the figure and say what you did instead; do not keep a limit
without saying so.

Its test: the reviewer's five widths and a sweep by decades from
1e-13 to 1e-3 on width, angle and one corner's lean. Every row is
either `main`'s mesh bit for bit or other triangles; none is the same
triangles with other points or tags.

## Step 5. The record

The changelog's sentence on the chord and the 1e-4° example say what
your runs show (or the build is made to do what they say; say which).
The fourteen and the ten, after steps 2 to 4: each one refused with
its sentence or built right, listed.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one at a time, in the foreground; a probe of
yours keeps to four threads and runs inside a CPU limit.

1. The engine's whole crate.
2. **The model's whole crate** (N-604: the round changes how a body is
   built). About an hour and three quarters at four threads.
3. The app's three tests that stand on a Shell of a Loft, by exact
   name: `mass_properties::about::wall_sweep`,
   `mass_properties::about::review_bq_saved_files`, and
   `refresh::tests::bar_answers::refused_shell_names_the_body_in_properties_on_every_selection`,
   and their take-out; then the
   seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
   **Before every run of the app's test binary** read
   `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`
   and start only while it prints 0 or 1; write the count you read
   beside the run in your report. Another engineer holds one place
   for several hours.
4. `tools/gate/volumes.sh`.
5. If a body's raw figure moves, search the whole repository for the
   old one, app and demos included (N-595).
6. A take-out for each repair, each alone: red on content, restored,
   green.

No window is opened in this round; the reviewer reads in windows
after it. (`solid` has no `--help`: `solid --help` or `solid` alone
opens a real window on the owner's screen.)

## Hand back

Your last message is the report and its only copy. In it: times from
`date`; a finding of your own first, if you have one; "What the batch
alone changes" with the table's four counts; the conflict as you
resolved it; each repair with where it is and its take-out's panic
line; (g)'s rule as it now is, and the sweep; the changelog's
sentences as they now read; the fourteen and the ten; every run with
exit, passed, failed, ignored, seconds, and for the app's the count
you read; what you did not run; `git log --oneline a3df0020..HEAD`;
`git status --short` (empty).
