# `exact2a`, second round: standing still at `8ba5e650`, its whole runs owed (received 05:52)

On `exact2a-round2-brief.md` (rulings G1 to G7). The engineer was told at 05:50 to start
no whole-crate run while the tag's last runs have the machine, and handed back here.

## The hand-back, as received

Standing still at 8ba5e650 (branch exact2a, worktree .worktrees/v015, clean). Runs owed: the engine's whole test crate, the model's whole test crate (plain, then with SOLID_SKETCH_COMPARE=1), the app's whole test crate, tools/gate/volumes.sh (39), and the demos that sketch. Waiting for "go on".

What is in place (commits f87200f7, fc0cb125, b8613936, 8ba5e650 on top of 798c311f):
- G1: the settle no longer runs inside solve_using. It runs where a pose is stored: once in the model's edit_sketch, after every check (a taken edit or a drag's end, with the held points of the solve that was taken); on opening; and in the part-reference rebuild and repick. Inspections, drag ticks (preview_point_move), trials and refusals do not settle. Solved.settled is now Option, None for any solve that stores nothing.
- G2: the settle solves in rounds of 10 iterations and stops when a round does not halve the largest residual. Every settle in the corpus that reaches the floor does so within 9 iterations, so none of them changes.
- G3: with the second settle taken out (private copy), holds_table's "Arc+Arc held End/End, SizeChanged: reopened differently" fails. With it in, trim_meetings passes 32/0.
- G4: the engine counts its own work (solid_engine::solver_work). crates/model/tests/settle_cost.rs checks it against fixtures/settle_cost-main.tsv, written by a counted build of bc746045. All 52 steps that store nothing match main exactly, with 0 settles. With G1 out, 124 of the table's checks fail, 47 of them on steps that store nothing. With the stall test out, 14 fail: four-trim at 200 iterations, back from 20–50.
- G5: 3 rows are listed as kept faults. The three new 12+ sentences are true by the judge (the old ones named Angles 2, 6 and 8, which play no part).
- G6: only the 12 moving cells count as old files (largest move 9.04e-10). The product files go from 50 to 326.

Single-test runs at 05:51–05:52, all passing: settle_cost, trim_meetings, one_pose, sketch_file_roundtrip, opens_as_main, opening_quietly, sketch_tools, fully_fixed_edits, part_references, fixed_places, and the engine's sketch and part_reference unit tests.

One more thing: the engine's whole-crate run at 05:49, before 8ba5e650, failed one test (a_held_arc_is_refreshed_whole_or_not_at_all). That failure is why the part-reference rebuild now settles. The test passes at 8ba5e650.

## The architect's reading

- The settle has moved from the solve to the place where a pose is stored (the model's
  `edit_sketch`), which is where N-132 puts it; `Solved.settled` being `None` for a
  solve that stores nothing makes the rule visible in the type.
- **For the reviewer's delta read:** the settle now runs in the model, after "every
  check": does an edit that is refused *after* its solve was taken (a check that fails
  later) settle and then throw the pose away, or store a pose that was not checked
  again after the settle (the settle moves points by up to the tolerance: a check that
  passed before it must still pass after)? The part-reference rebuild settles: it runs
  when a part changes under a sketch, on which thread, and how often? "The product
  files go from 50 to 326" (G6) is to be said in plain words. The 12+ rows: "the old
  ones named Angles 2, 6 and 8, which play no part" means `main`'s sentence for those
  three was the false one and the branch's is true: the reviewer confirms with the
  judge.
- It waits for "go on" (after the release check), then its whole runs, then reviewer Z.
