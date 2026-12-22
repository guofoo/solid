# `chamfersize1` round 9: a Chamfer `main` builds is lost when the exact attempt ends another way than a refusal at Size (message to its engineer, 2026-12-22, decisions N-630, N-663)

chamfersize1 round 9: review DD replayed round 8 whole and found one loss: a near-fit Chamfer on a circular draft, away from the origin, fails where `main` builds.

It is now 2026-12-22; your hand-back was on 2026-12-20. The reviewer's report is `docs/notes/2026-12-22/review-dd-chamfersize1-report.md` on `main`, with its tables, its trace and the saved parts in `review-dd-chamfersize1-evidence/` beside it (`git -C /Users/edwardtan/git/solid-new show main:docs/notes/2026-12-22/review-dd-chamfersize1-report.md`). Its probes are in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dd/` and may be reused. Your worktree is as you left it: `/Users/edwardtan/git/solid-new/.worktrees/new/agyC`, branch `chamfersize1`, head `f8adcb64`, clean.

Two things are asked: first the merge with `main`, then the repair.

## First, the merge with `main`

`main` is at `90fff23b` since 03:25 today: it took in `shelldrop1` rounds 1 and 2 and `shellwalls1` round 3. Your branch meets it in one place, the engine's struct in `crates/engine/src/mesh_engine.rs`:

```
<<<<<<< main
    /// With what the corners' place can move a directly built body's volume and area.
    shells: HashMap<(csg::Key, Vec<PickKey>), (Arc<TriMesh>, u64, [f64; 2])>,
=======
    shells: HashMap<(csg::Key, Vec<PickKey>), (Arc<TriMesh>, u64)>,
    (your three fields, `CHAMFER_SIZE_REFUSALS` and `chamfer_size_refusal`)
>>>>>>> f8adcb64
```

The other side: `shellwalls1` round 3 keeps, beside each directly built Shell in that cache, what the place of its corners can move its volume and area by. Keep `main`'s field and your additions.

- `git merge main`: a merge commit, no rebase.
- `mesh_engine.rs` and `CHANGELOG.md` are the only files both sides changed. Read what merged by itself in `mesh_engine.rs`, where your chain meets the Shell's cache or its figures, and say what you checked. In the changelog keep both sides' entries.
- Round 9 is built on the merged head. Where this message says "red on `f8adcb64`", read: red on the merged head before your repair.

## What held

- All 60 near-fit rows of the reviewer's replay built on both trees, every sampled edge cut, every figure covering the hand value.
- Its own table of the two laws, 240 rows on eight stocks: no figure of the trial missed its reference.
- The allowance of link 3: the largest share of a shown doubt was 89.57% on link 2 and 88.05% on link 3, both on the 30° Sweep.
- T2, T4, T8, F1 and F2 red, each alone.
- The other refusals, the moved bodies and all 1,348 tracked parts: no loss, byte for byte.
- I read `f8adcb64` myself (`docs/notes/2026-12-22/architect-read-chamfersize1-f8adcb64.md`): sound.

## The finding

`main-Circle-1-true-0.9999.solid.unchecked`, in the evidence: an XY sketch at (237, −145, 119), a circle of radius 12 extruded 8 with a draft of 36.86989764584402°, the top rim of radius 6 chamfered at 5.9994.

- `main`: exact, 1984.505675 mm³ by the old law.
- The trial: "The triangle model could not verify the 5.9994 mm chamfer."
- The same recipe at the origin, on the trial: exact, 1640.752203, the equal-distance figure.
- Of 36 follow-up rows (scales 0.6, 1 and 3.2, at the origin and away, six fractions) `main` builds all exact; the trial fails 12, all away, at fractions 0.9995 and above.

The reviewer's trace: the exact attempt ends with "The exact triangles do not form a closed, oriented surface." That is `crates/engine/src/exact/acceptance.rs:21`, a check on the triangles after they are made single precision, and it comes back as `Approximation::Triangles`. That is none of `CHAMFER_SIZE_REFUSALS`, so `refine_with_budget` (`mesh_engine.rs:621`) hands on the plain preview, which fails too.

My reading, to check and not to take: at Size the body keeps a top disc of radius 0.0006 times the scale; 237 mm out a single-precision corner stands on a grid of about 0.00002 mm, and the disc's triangles collapse. `main`'s rolling-ball body has no such sliver. So the check is right to refuse the picture, and the branch has no route for a Chamfer whose exact attempt ends this way.

## Ruled

1. **The class is the ways the exact attempt of a Chamfer can end, not this row.** N-630 stands: a Chamfer that `main` builds is built on the branch on every edge `main` cuts. The attempt can end otherwise than by the three refusals at Size: with every other `Approximation` it can come back with, with no reason, out of time. List them from the source: the enum's variants and where each can be raised on a Chamfer's route. For each, say what `main` builds, what the branch builds, and which link of the chain takes it or why none must.
2. **The surface check stays** as it is: not weakened, not passed by.
3. **This exit enters the chain.** When the exact attempt of a Chamfer at Size ends because its triangles are no closed surface, the Chamfer is built by the chain, with a figure that covers the truth under the branch's law and a reason that says in plain words why it is approximate. It does not fail where `main` builds.
4. **The truth for these rows** is the equal-distance figure wherever the part stands. Work your own; the reviewer's is 1640.752203 at scale 1.

## The table that holds it

Generated, built of real documents, asserting on what was built:

- the reviewer's 36 rows;
- every stock of your near-fit table placed away, at (237, −145, 119) and 1,000 mm and 100,000 mm out on every axis, at your fractions;
- each row: built wherever `main` builds, every edge of `main`'s cut cut, the figure covering the hand figure;
- red on `f8adcb64`: the count of rows red and one panic line.

And the list of item 1 as a test wherever an exit can be forced; the test-only budgets beside `late_after_attempt` show how one is.

## Not in this round

- **The reviewer's second finding.** Four short Sweeps leave two edges sharp without saying so, on both builds. That is equal to `main` and no loss. The reason's words are queued as `chamferfew1`.
- **An exact body with a face smaller than the single-precision grid at its place** falls to triangles on `main` for every feature. Queued as `farsliver1`.
- **The changelog's words.** The reviewer wants both passages on the rolling-ball fallback qualified by its varying-angle gate. I word them at the merge.
- **Round 4 of `shellwalls1`** (in review) changes the Shell cache's field again, to a `FinishSpread`, and touches two more places near your chain. That merge comes later, as a go-on of its own.

## Runs

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a time. The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start a run of the app's tests only on a count of 0 or 1; a refusal is waited out. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A program you write to measure keeps to four threads.

- Owed: the engine's whole crate; the model's `chamfer_runs` and every model test crate you touch; the app's `mass_properties::` and `export::` modules and the filters of `docs/notes/2026-12-20/app-source-guards.txt`; `tools/gate/volumes.sh`; the 237 tracked bodies with a Chamfer, identical before and after.
- If anything under `vendor/` changes: commits of their own, and the facade's whole crate.
- Each take-out alone: red, restored, green. T1 to T8, F1 and F2 once more on the new head.
- Not owed: the model's whole crate, the kernel's crate and the demos. They run on another machine.

## The hand-back

Your last message, as before. First anything you found yourself. Then: the list of item 1 with what each exit builds; how item 3 is built and its words; the table's rows with the count red on `f8adcb64`; each take-out with its panic line; every run with its start from `date`, exit, counts and seconds; what you did not run; how you resolved the merge and what you checked beside it; `git log --oneline f8adcb64..HEAD`; `git status --short`; and that nothing of yours is still running.
