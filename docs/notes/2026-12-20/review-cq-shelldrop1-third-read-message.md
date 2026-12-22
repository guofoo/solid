# Review CQ, the third read: `shelldrop1`'s law V round 3 (the message, 2026-12-20, decision N-656)

You are review CQ. This is your third read: the repair of the three findings of your second read, made by an engineer who is new to the branch.

Your second read was not clean on three hand-made inputs (a tilted plane, a cone's shifted axis, a generator that runs back). The owner had round 2 merged without them (decision N-645: a finding no app command can make does not hold a merge), and they were to be repaired after. Round 3 is that repair. It closes your three, two more the engineer found itself, and leaves one open that it names.

## Where

- **The trial:** `/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ`, detached at `2b67b30c` (`trial/shelldrop1-r3`). It is `ready8b` (`87a241f3`) merged with `shelldrop1` (`e50ebddd`). Against `ready8b` it changes one file, `vendor/csg_brep_model/src/ops/shell_check.rs` (676 lines added, 15 removed), in four commits: `c57bba3b`, `8f323b90`, `e7cdb4c5`, `63d0ac61`.
- **Before the repair:** `/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm`, detached at `ready8b` (`87a241f3`): `main` with round 2 as you read it, a repair in the app's fields and one test table.
- Both worktrees are yours for this read, as before: build in them, add probe files named `review_cq3_*`, take a repair out in the trial's tree, restore it before the next step, end with an empty `git status --short` in both. You commit nothing.
- Your folder as before; what this read adds goes in `read3/` there. Notes newer than your session are in `notes/` there.

## Read first

1. `notes/shelldrop1-lawv-round3-report-opus.md`: the engineer's report. Its claims are what you check.
2. `notes/architect-read-shelldrop1-lawv-round3.md` and `notes/architect-read-shelldrop1-lawv-round3-fourth-commit.md`: my own reads of the four commits. They found the bounds true as written at the last commit. They ran nothing.
3. Decisions N-645 and N-656 in `notes/DECISIONS.md`.

## Asked

1. **Your three findings, by your own reproducers.** Each on `reviewQm` (accepted, as you found) and on the trial (refused). Then each moved one step: the wedge tilted about the other edge and placed at 1e5 and at 1e7 mm from the origin (decision N-602); the axis shifted in Y and at the least radius the cutter makes; the generator that stops and goes on.
2. **The engineer's two findings, by cases of your own making and not its tests.** A: a spline that reads as planar took the plane's fast path on its midpoint plane (`Carrier.flat` now sends it to the bounded route). B: the axis tilt was counted once where a half turn parts the normals by twice the angle.
3. **The put-backs.** Each take-out the report names, alone, red on its named test, restored, green: the reach term; `self.flat && result.flat`; the three terms back to `+ang_axis`; the sense check. The report says no test can isolate `base_turn`, because `bearing_turn` refuses every reproducer first: confirm that, or make the case that isolates it.
4. **One step to the side.**
   - **The face's reach.** `plane_face_within` is only as good as `face_reach`, and `face_reach` trusts that the kernel's face box holds the face. Make a flat floor with a large arc in its boundary (a D shape, a full disc, a slot), tilted by the angle the budget allows, and see whether any point of it leaves the distance budget while the face is accepted. This is the probe I would run first.
   - **Finding C, left as on `main`.** The fast path's cone, sphere and torus arms of `Carrier::matches` compare the tilt and the shift at the carrier's origin alone. Make one case for each arm, on both trees: does an input outside the distance or the angle pass? It is queued as `lawvarms1`; say how far outside it gets.
   - **Leg (i) of the cone's bound is a sine and is added as an angle.** The new guard lets in a budget up to 1/2. Every caller I found passes `ANGLE` (lines 1395, 1464 and 1712 at the head). Confirm there is no other caller, and say what guard makes it hold by construction.
   - **Far from the origin, on real parts.** The report says a plane is refused by its rounding term from about 7.04e7 mm (`d_round` at 128 units), where `ready8b` is exact. What does a person get there: the Shell from triangles with right figures, a refusal, or a wrong figure? Run a few real Shells through the engine on both trees (`MeshEngine::build_within` with 120 s of CPU): a block 100 mm across and 5e6, 7e7 and 1e8 mm long, and an ordinary filleted block placed 1e6 and 1e7 mm away. Any row that is exact before and not after, or the reverse, is a finding with its figures.
5. **The tables.** The report says its four tables (72, 312, 109 and 704 rows) are identical before and after. Do not rebuild them. Run your own tables of the second read (`coarse`, `fine`, `extra`) on the trial and compare with what you recorded on `8f79b3fd`: name every row that moves between exact, triangles and error.
6. **`e50ebddd`**, four lines in the app's test `app/src/mass_properties/about/walls.rs` (it is in `ready8b` already). Read it: is the new arm right for the rows it takes, and does it ask more of them or less? Its runs are mine and the node's.

For every finding, say whether an app command can make the input, and how.

## Runs

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a time. Owed: the facade's `ops::shell_check` tests on the trial, and what your probes need. Not owed: any whole crate, the app, windows, demos. They run on another machine.

## The hand-back

`read3/report.md`, and your last message the same text. Its first line is `Clean` or `Not clean`. Then each of the six with what you ran and what it showed; every take-out with its panic line; every run with its start from `date`, exit, counts and seconds; the probes you did not run; `git status --short` of both worktrees; and that nothing of yours is still running.
