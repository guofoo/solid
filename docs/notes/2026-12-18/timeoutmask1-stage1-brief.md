# timeoutmask1, stage 1: a measurement, no source changed (brief to an agy engineer), 2026-12-18 (decision N-470)

You are an engineer on Solid, a 3D CAD application in Rust (a workspace of
four crates and a vendored geometry kernel). This stage is a
**measurement**: you change no source that is kept, you commit nothing but
(if you wish) the probe you measured with, and you hand back a report with
tables. The architect rules the repair from it.

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`,
  on the branch `timeoutmask1` (created from `main`; it has an older
  release build, so the first build is incremental).
- Your report folder:
  `/private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/`.
  Keep `progress.md` there as you go (one line per step, with the time from
  `date`), the tables beside it as `.tsv`, and the report as `report.md`;
  your last message is the report's text.
- **Read nothing outside your worktree and your report folder with your
  file tool: such a read is refused and ends your run.** Everything this
  brief cites is inside the worktree.
- Do not end a turn while a command of yours is still running.
- The rules at the end of this brief bind you. Read them before the first
  command. Read `AGENTS.md` and `docs/ARCHITECTURE.md` in the worktree.

## The question

Two findings of an engineer's, in `crates/engine/src/mesh_engine.rs` of
`main`, recorded in decision N-444 (`docs/DECISIONS.md`: search for
"timeoutmask1") and in section 3 of
`docs/notes/2026-12-18/capclock1-stop-handback-agy.md`:

1. **A late answer is called a timeout, whatever it was.** In
   `exact_until` (line 151) the deadline is asked after the exact attempt
   has returned (`let expired = deadline.expired();`, line 169), and
   `if expired { ... return Ok(Refinement::TimedOut); }` (lines 184 to 190)
   replaces what the attempt returned: a refusal that has a reason in plain
   words, an input error, or a finished exact body. The callers turn that
   into the timeout's words (lines 344, 362, 430, 531, 538; the sentence
   "Exact geometry timed out. Choose Rebuild in the row's menu ..." is in
   `crates/engine/src/lib.rs`, line 676).
2. **A cancellation can become a timeout.** Line 538:
   `Err(_) if matches!(refinement, Refinement::TimedOut) && !stop() => Err(timeout_error(deadline.timeout()))`
   does not look at the error's kind. The architect takes this for a test's
   artifact (a `stop` that answers true once and then false, as in
   `superseded_graph_construction_stops_inside_a_cached_boolean`,
   `crates/engine/tests/finish.rs`, line 757; the application's `stop` is
   taken to be a flag that stays set) until it is measured.

Nobody has measured what a person sees because of either, or how often.
That is this stage. The rule it is measured against is the project's
second: **it tells the truth** (a reason that is known is not replaced by
"timed out"; a body that was built is not thrown away without a word).

## What to measure

1. **The paths, by reading.** For each of the five callers: which entry of
   the engine it serves (`build`, `build_cancellable`, `refine`, the named
   builds, the display worker's first answer and its final answer), which
   allowance it runs under (`FIRST_ALLOWANCE`, 5 s, line 16;
   `LAST_ALLOWANCE`, 120 s, line 19), what the deadline's clock counts
   (CPU or wall: say which, with the line), and where its words reach the
   application (`crates/worker`, `app/src`: the status line, Properties,
   the row's "(failed)" mark). A small table.
2. **Finding 1, by test.** Make an exact attempt return late without a slow
   machine (the engine's own seams first: `MeshEngine`'s `first_allowance`,
   the `testtime` feature; or, in a private copy in your report folder, the
   two constants made small). For each row say: the truth (what the same
   recipe answers with no deadline in the way), the first answer, the final
   answer, and whether the final answer is true.
   - Refusals with a reason the person reads: an exact Chamfer on an edge
     whose angle changes, an exact Loft that the exact route refuses, a
     Shell it refuses, a Fillet too large, and four more of your choosing
     from the 22 refusal tests that section 3 of the hand-back lists.
   - Input errors that the triangle route reports too (a Box of no width,
     a sketch of two points): three rows.
   - A finished exact body that returns after the allowance: at the first
     allowance and at the final one. Is the body used, built again, or
     lost; what does the window say; how much CPU is spent twice.
   Columns: the recipe, the allowance, when the attempt returned, the
   truth, the first answer's words, the final answer's words, true or not.
3. **Finding 2.** List every `stop` that `crates/worker`, `app/src` and the
   engine's own callers pass to a build, with its line, and say for each
   whether it can answer true and later false. If none can, say so and
   name the tests whose `stop` does. If one can, show the cancellation
   that is reported as a timeout, through that caller.
4. **How near it is in real parts.** With the `testtime` feature, over the
   parts of `tools/gate/volumes.txt` and the engine's own test recipes:
   how many exact attempts end in a refusal or an error, and the CPU of
   each; the nearest any comes to 5 s and to 120 s. (The CPU of 120 tests
   is already in `docs/notes/2026-12-18/capclock1-cpu-by-test.tsv`: use
   it, do not repeat it.)
5. **What a repair would touch.** Do not write it. Say in a few lines what
   the smallest change is for each finding (for example: keep what the
   attempt returned when it is a refusal or an error that is not for time,
   and only call a finished body or a give-up late), which tests of the
   engine and of the app assert today's words and would change, and what
   two branches in work change in the same file (`aboutdigits1` and
   `copysay1` both touch `mesh_engine.rs`; you cannot read them from your
   worktree, so only name the lines of `main` a repair would change).

## Stop rule

If the tree does not match what this brief says (a line that is not
there, a finding that does not reproduce), stop and say so in the report:
that is a result. Repair nothing.

## Runs

No whole crate is owed for a measurement. Narrow tests only
(`cargo test --release --offline -p solid-engine --test <file> -- <name>`,
or `--lib <name>`), one heavy run at a time.

## Hand back

`report.md` in your report folder, and your last message the same text:
the five items in order, each table as a `.tsv` beside it; the probe you
measured with (a path in your report folder, or a commit on your branch);
what you did not measure; `git status --short` of your worktree (empty, or
only the probe's commit); the times from `date`.
