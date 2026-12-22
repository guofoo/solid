# chamfersize1, round 7: a Chamfer that `main` builds is built on the branch (a fresh engineer), 2026-12-20 (decision N-630)

You take over the branch `chamfersize1` (`69fe6dce`) in the worktree
`/Users/edwardtan/git/solid-new/.worktrees/new/agyC`. Six rounds on it
were another engineer's. You start without their context, on purpose:
this brief, the reviewer's two reports and the code are what you have.

Read first, in this order:

1. `AGENTS.md` at the repository root (the rules; "Done means").
2. The branch's own changelog entry (`CHANGELOG.md` in your worktree,
   the entry that names `chamfersize1`), for what the branch says it
   does.
3. Review CU's two reports, in the shared checkout
   (`/Users/edwardtan/git/solid-new/`, not your branch):
   `docs/notes/2026-12-20/review-cu-chamfersize1-report.md` with
   `review-cu-chamfersize1-evidence/`, and
   `docs/notes/2026-12-20/review-cu-chamfersize1-report2.md` with
   `review-cu-chamfersize1-evidence2/` (the probe's logs
   `chain2-reviewS.log` and `chain2-reviewSm.log`, three saved parts,
   what the windows showed, the reviewer's slice integrator
   `slices.py`).
4. Decisions N-628 and N-630 in `docs/DECISIONS.md` of the shared
   checkout.

## What the branch is for

On `main` an exact Chamfer on an edge between a leaning wall and its
neighbour takes too much: up to 19% over Size. The branch makes the
exact cut right where the edge's angle is the same along its length
(both rails at Size; held by hand figures to 1e-4 mm³), and where the
angle varies the exact kernel refuses with "an exact chamfer needs an
edge whose angle stays the same along its length"
(`vendor/csg_brep_model/src/ops.rs`). The engine then builds the
Chamfer from triangles and the part reads "about", with the reason.
All of that was read and holds.

## What is wrong

The triangle route cannot do what `main`'s exact route did on a
chain. The reviewer's part: a flat-sided Loft, 16 × 8 to 30 × 15 over
40 mm, a Fillet of 2 on its bottom +Z edge, then a Chamfer of 1 on
the run of three edges that the Fillet makes on the +X wall: the
corner edge, the Fillet's arc, the bottom edge.

| Chamfer picked on | `main` | the branch on today's `main` |
|---|---|---|
| the arc alone | exact, 10873.374203 mm³, the whole run cut | **fails**: "The edge is no longer at the stored point. Pick it again." |
| all three | exact, 10873.374203 | the same failure |
| the bottom edge alone | exact, 10873.374203 | "about", 10892.397: the bottom edge alone is cut |
| the corner edge alone (the six cells of the branch's test) | exact, whole run | "about": the corner's bevel carried on across two thirds of the arc, the rest of the arc and the bottom edge sharp |

In the window the failed part shows the Fillet's body (10895.396 mm³)
and tells the person to pick again. The edge is there and a new click
gives the same point: the sentence is false. And the changelog's new
sentences say "the Fillet's arc and the edge beyond it are left
sharp", which is not what is built.

Round 6 was asked only to say this truthfully, on a ruling of mine
(N-628) that took the loss of the run-on as the price of right sizes.
That ruling was made before anyone had picked the arc. It is
withdrawn (N-630).

## The rule (N-630)

**A Chamfer that `main` builds is built on the branch, on every edge
that `main` cuts.** At Size and exact where the kernel can; otherwise
"about" with its reason. It never fails where `main` builds, it is
never cut on fewer edges, and a pick that is on the body is never
told that its edge is gone.

## Step 1. Measure the class (no source changed)

A measurement has no stop on what it finds: finish the table whatever
it shows. Write each row down before its build starts and complete it
after; every build inside a CPU limit (`( ulimit -t 900; … )`).

The class is every Chamfer the branch sends from the exact route to
the triangles. Generate it from lists, not by hand:

- **stocks** with a wall that leans: the reviewer's Loft, a Loft of
  three sections, an Extrude with draft, a Revolve with a sloped
  side, a Cut with draft; and a straight box as the control;
- **runs**: an edge alone; an edge that runs on round a Fillet's arc
  onto another edge; a run round a corner that the sketch itself
  rounds (a slot or a rounded rectangle); with the Fillet before the
  Chamfer and with none;
- **picks**: each edge of the run alone, each pair, all of them (the
  arc among them), by the point the app stores when the edge is
  clicked (the edge's own middle, as the reviewer's probe does);
- **sizes**: one that fits easily, one near what fits, one that does
  not;
- at the origin, away from it and turned, at three scales (N-602).

For each row, on `main` and on your head: built or failed (the
sentence); exact or "about" (the reason); which edges of the run are
cut; the volume; and the hand figure for the run cut whole at Size
where you can work one (the reviewer's `slices.py`, or a method of
your own that you check against it). Four counts at the top of your
report under "The class": built whole as on `main`; built whole and
now right where `main` was over Size; cut on fewer edges than `main`;
failed where `main` builds.

Also say, for `main`'s 10873.374203: is that the run cut at Size, or
over Size on the leaning part, and by how much?

## Step 2. Repair

How is yours to choose and to say. What I can see from here:

1. **The triangle route takes the run.** It resolves a pick on a
   curved sharp edge of an exact stock and follows the tangent run as
   the exact route does. `main` gained `chamferabout1` this morning
   (`crates/engine/src/finish.rs`, `mesh_engine.rs`: the triangle
   blend now checks what it built, `finish::check_blend_body`), so
   merge `main` into the branch first (no conflict, probed).
2. **The exact route takes more of it**, where a run's angle varies
   only on part of it.
3. **If neither reaches the whole class in this round,** what is left
   over is built as `main` builds it and shown as "about", with a
   sentence that says where the bevel is wider than Size. That keeps
   every part and tells the truth about its size. It is the last
   resort, not the plan: say for which rows you used it and why.

If step 1 shows that the repair is larger than a round, hand back
with the measurement and what each way costs. Do not half-build one.

**Held by a table generated from the class** (N-103): real documents,
asserting on what was built (which edges are cut, the volume against
the hand figure, the words). The reviewer's four rows are in it.
Round 6's helper `assert_bottom_plus_x_edge_uncut` holds the fault
and is tied to the origin: it goes when the run is cut, and the test
that replaces it reads coordinates away from the origin too.

**The words.** The branch's two changelog passages and the comments
in `app/src/mass_properties/about.rs` say what the build does when
you are done. I word the entry for a reader at the merge; what you
write must be true.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one at a time, in the foreground. A probe of
your own keeps to four threads and runs inside a CPU limit.

1. The facade's whole crate
   (`cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast`;
   one of its programs, `kernel_tangent_end`, takes more than half an
   hour of CPU) and the kernel's tests
   (`cargo test --release --offline --manifest-path vendor/csg_brep/Cargo.toml --no-fail-fast`),
   if anything under `vendor/` changes. A change there comes as
   commits of its own: I read it line by line before it merges.
2. The engine's whole crate.
3. The model's whole crate (N-604: the round changes how a body is
   built). About an hour and three quarters.
4. The app's `mass_properties::` tests and the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
   **Before every run of the app's test binary** read
   `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`,
   start only while it prints 0 or 1, and write the count you read
   beside the run. An engineer and a reviewer are in the app's tests
   today.
5. `tools/gate/volumes.sh`; and if a body's raw figure moves, search
   the whole repository for the old one, app and demos included
   (N-595).
6. Every tracked part with a Chamfer, on `main` and on your head:
   route, volume, words. None that was exact and right becomes
   "about" or fails.
7. A take-out for each repair, each alone: red on content, restored,
   green.

**Windows**, if you want to see what a person sees: hidden only
(`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), ended with the remote
client's `quit`, never `kill` or `pkill`. `solid` has no `--help`:
`solid --help`, `solid` alone or an unknown flag opens a real window
on the owner's screen. Never press Open, Import STEP, Save As, Export
STL or Export STEP, and never Save a document that has no path.

**The shell** has about 550 aliases (`patch` fetches from the
network, `cc` is `cargo clean`, `grep` is another program): use
`git apply`, `/usr/bin/grep`, `/bin/cp`, `/bin/rm`, and no short bare
word as a command. Temporary files go in your scratch folder, never
`/tmp`. Nothing is pushed, installed or fetched. Never edit or build
in the shared checkout itself; commit on `chamfersize1` in your
worktree only. Do not start other agents. The platform checkout
(`../mp`) and the old project (`../solid`) are read-only.

## Hand back

Your last message is the report and its only copy. In it: times from
`date`; a finding of your own first, if you have one; "The class"
with its four counts before and after, and where the table is; what
`main`'s figure is against Size; the way you chose and why, with what
the others would have cost; each repair with where it is and its
take-out's panic line; the reviewer's four rows as they now build;
the changelog's sentences as they now read; every run with exit,
passed, failed, ignored, seconds, and for the app's the count you
read; what you did not run; `git log --oneline 69fe6dce..HEAD`;
`git status --short` (empty).
