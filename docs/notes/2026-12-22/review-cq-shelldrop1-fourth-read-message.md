# Review CQ, the fourth read: `shelldrop1`'s go-on (head `1d022eca`) on the batch `ready17` (`e21806fb`) against `ready14a` (`eafff479`). The message, 2026-12-22 (decision N-668)

You are review CQ. A fourth read: the engineer answered the finding of your third read (ten real Shells far out that lost their exact result) and the seven items ruled on it.

## What came back

- The engineer's report: `docs/notes/2026-12-22/shelldrop1-goon-part-two-report-opus.md` on `main`, copied into your folder as `read5/notes/`. The message it worked from is `docs/notes/2026-12-20/shelldrop1-lawv-round3-goon-message.md`, beside it there. Its scratch folder is not given to you: you measure with your own programs.
- Seven commits after `107f9081`. Five are in `vendor/csg_brep_model/src/ops/shell_check.rs`: `cac5c44a` (the plane's rounding counted), `7cd8c452` (a revolved cone's reference), `2b5a1f4e` (the words), `ac3cee23` (the guard and a test for `base_turn`), `e4cb8c64` (tests). Two are a new test, `crates/engine/tests/shell_far.rs`: `1b509aba`, `1d022eca`.
- Part one (the two export tests) is on `main` already, reviewed by another hand. It is not yours.

## The two trees

- `reviewQ` is now at `e21806fb` (`ready17`): `main`, a batch of the app's that is already reviewed, and the branch's head.
- `reviewQm` is now at `eafff479` (`ready14a`): the same without the branch. Its `shell_check.rs` is the one of your second read (`8ae1e6ec`), as on `main` and `ready8b`.
- Between them: `shell_check.rs` and `shell_far.rs`, nothing else. Round 3's four commits, which you read on the third read, are in that difference with the five new ones.

## What I need, in this order

The two commits that can accept something new come first. A wrong face that passes is the finding that matters; a right one refused comes second.

**1. Your finding, replayed.** Your ten rows on your own programs: each exact again with the figures of the before. Your saved document reopened on both trees: the body written to STEP on both. Then the rows next to them that you did not run last time.

**2. The count** (`cac5c44a`: `plane_face_within`, `plane_eval_round`, `PLANE_NORMAL_ROUND`). The rounding term fell from 128 units on the place to about 8, on a count written in the function's comment.

- **The evaluation against its bound, in higher precision.** For planes far out, work out in your own program (double-double, or exact rationals) how far the kernel's evaluated point lies off the plane as stored, and compare with `plane_eval_round`; the same for the normal against eleven units. Places 1e5 to 1e9 mm on each axis and on a diagonal; axes aligned and turned by odd angles; the stored origin on the face and far from it, up to twice the place. Give the worst ratio of measured to bound. Above one is a finding.
- **Wrong floors far out.** Your tilted floors and your splines read as planar, with an excess over the wall of 1.001e-6 to 1.3e-6 inside both trims, at 0, 1e5, 1e7, 1e8, 5e8 and 1e9 mm on each axis. None may pass on the trial. Controls at 0.97e-6: up to which place each still passes.
- **The stated limit.** The comment says a plane stored on its face cannot be verified beyond 1.1e9 mm and one stored anywhere within the place beyond 1.6e8. Measure where a right plain Shell stops being verified and what the engine's answer says there.

**3. The cone's reference** (`7cd8c452`). The go-on did not name it; I have ruled that it belongs to it. The reference cone now stands on the revolution's own stored axis, with the recognised cone's origin projected onto that axis and its radius and slope kept.

- Is it still one proof: the parent and the shell face measured against the same cone?
- Your shifted axis, your reversal and the tilts of your case B once more: every wrong one refused, every control passed.
- One step aside: a parent whose recognised cone is not on its revolution's axis (the axis tilted 1e-9 to 1e-6, the origin shifted 1e-8 to 1e-3, the radius off). It must be refused, never passed against a cone that is not the parent's.
- A chamfered post and a revolved stock sketched at 1e5 and 1e6 mm on each axis and with both coordinates large: the route and the figures against hand figures. Find where the chamfered post stops being exact on both trees: it must not have come nearer.

**4. The words** (`2b5a1f4e`). Only words may change. On every row of your earlier reads, both trees: no row moves between passed and refused by this commit; which rows change their words. An opening that is truly not reached, with another face unproved on the same body: which sentence is given, and is it true?

**5. The guard and `base_turn`** (`ac3cee23`, `e4cb8c64`). Does any caller hand over a budget above `ANGLE` by rounding?

**6. The table** (`shell_far.rs`, 54 rows).

- Two hand figures worked by you before you look at the file's: the filleted stock and the turned stock.
- Its allowance is `1e-6 + 4u·|X|·area`. Is it narrow enough: would a wall of 4.0001, or a floor left 1e-4 thick, pass a row?
- Every row that says triangles or refused: is it a true refusal, and the same on the before? The engineer says the kernel's own offset of the chamfered post is turned 6.9e-10 rad at 1e6 mm: measure it.
- Rows it lacks: a negative place on each axis, a place on two axes at once.

**7. What the engineer reports and left.**

- `build_parent_ref`'s route for a spline against a flat parent does not charge the parent's evaluation (about 2e-8 mm at 1e8 mm). Can a wrong face pass by it, by how much, from what distance?
- The chamfered post sketched 1e7 mm out comes from triangles at 3942.54 mm³ against a hand figure of 3314.98, on both trees. Confirm it on both. Say what the engine's answer carries with that volume (its stated doubt), and from what distance the triangles' volume is off by more than that doubt. It is not this branch's. It is queued as `fartriangles1`, and your measurement is its brief.
- Three terms still charge the place: the cone check's `eval_round` (16 units), `rev_bound_against_cone`'s `d_round` (128 units, line 1246 of the head) and `check_cylinder_bezier_patch`'s `q_round` (256 units). The engineer says none decides a real row. Find a real Shell, made by app commands only, that one of them refuses and the before builds exact, or say what you tried.

**8. Take-outs.** The engineer's T5 to T9, each alone: red on the test it names, restored, green.

## How a finding is weighed

Say for each finding whether a person can reach it with app commands (a sketch, Extrude, Revolve, Fillet, Chamfer, Shell, at a place a person can type) or only by hand-made input to `verify`. The first holds the merge. The second is listed and repaired after (decision N-645).

## Runs

As before: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one cargo command at a time. Owed: the facade's `ops::shell_check` tests and the engine's `shell_far` on the trial, and what your probes need. Not owed: any whole crate, the app, windows, demos; they run on another machine. `MeshEngine::build_within` with 120 s of CPU for a build. A program of yours keeps to four threads. A saved document is named `.solid.unchecked`. No change is left in either tree: both `git status --short` are empty at the end.

## The report

`read5/report.md` in your folder, its tables beside it, and your last message the same text. Its first line is `Clean` or `Not clean`: clean means no loss of work and no wrong part or number that a person can reach. Then each of the eight with what you ran and what it showed; every take-out with its panic line; every run with its start from `date`, exit, counts and seconds; the probes you did not run; `git status --short` of both worktrees; and that nothing of yours is still running.
