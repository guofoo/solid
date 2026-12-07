# Review AJ: `smalls1` at `66a1b622` (the small repairs of two by-hand sessions)

To a fresh reviewer. You are a reviewer on "Solid", a SolidWorks-class 3D CAD application
in Rust on the Makepad framework, in the repository /Users/edwardtan/git/solid-new . You
wrote none of this code and you start without its author's context: that is why the
review is yours. Your worktree is /Users/edwardtan/git/solid-new/.worktrees/reviewA ,
detached at `66a1b622`; work only there and in your scratch folder
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAJ (make it). You change and
commit nothing; what you find goes back to the engineer.

A repair is reviewed on its branch before it merges (decision N-101). A review is
**clean** when it confirms no loss of work, no wrong part or number and no false
sentence on the window or in the changelog. A reviewer replays the known faults, puts
each repair back out to see its test fail, goes one step to the side of each, and lists
every probe it did not run (decision N-103).

## Read first

1. /Users/edwardtan/git/solid-new/AGENTS.md (whole: the rules of this project).
2. /Users/edwardtan/git/solid-new/docs/notes/2026-12-06/smalls1-brief.md (whole: the
   eleven items, each with the designer's words and the architect's rule).
3. /Users/edwardtan/git/solid-new/docs/notes/2026-12-07/smalls1-handback.md (what the
   engineer says was done, and the architect's reading with what the review must
   settle).
4. The designer's two reports, for the findings as the designer met them:
   docs/notes/2026-12-06/by-hand-11/by-hand-11.md and
   docs/notes/2026-12-06/by-hand-12/by-hand-12.md (parts and pictures beside each).
5. The change: `git diff 63259ed6..HEAD` in your worktree (37 files, 970 lines in, 94
   out; `63259ed6` is the head of another branch, `status1`, that this one was cut
   from: what is before it is not yours to review). Commit by commit: `git log
   --oneline 63259ed6..HEAD`.
6. The engineer's logs: /private/tmp/claude-501/s/283008210176/scratchpad/smalls1/
   (`repairs-out.log`, `app-all.log`, `rerun*.log`, `wd-*.log`, `w11*.log`, others).

The frozen builds to compare against (never rebuilt, never changed):
/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-9e8ca03a (the build the
twelfth session used) and /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-v0.34.1
(the tagged build the eleventh session used); each folder holds `solid` and
`solid-remote`.

## What is asked, in this order

1. **Start the whole test crate of the app on this head at once, in the background,
   and keep its whole log** (the engineer never got one whole pass: the one full run
   was stopped at 1019 ok, 10 failed, under the machine's load, and three tests of
   `health_table` never finished). `CARGO_BUILD_JOBS=6 cargo test --release --offline -p
   solid` from your worktree, one run, not in parallel with another build of yours.
   Report: passed, failed, ignored; every failure by name with its message; for the
   three `health_table` tests, whether they finish, in how many seconds of CPU, and the
   same three alone at `63259ed6` (a private worktree is not needed: `git stash` is
   forbidden here; use `git worktree`-free means: build once on this head, and for the
   base read the engineer's or `status1`'s logs if a second build is too dear; say
   which you did).
2. **The ten tests that failed in the engineer's whole run and were "fixed"**
   (`app-all.log`, then `rerun*.log`, `fix22*.log` and the commits after): for each,
   was the test's expectation changed, or the code? Where the expectation changed, is
   the new one what the brief's rule says, and **did the test keep what it was written
   to hold** (above all `a_dead_feature_worker_fails_its_command_and_the_next_command_builds`,
   which "now picks an edge", the four tests that "now press Return after Fillet", and
   the two repair tests that "now check that no repair is offered")?
3. **Each repair out, yourself** (a private copy of the file, `git apply -R` of the
   commit's source part, or by hand; never the word `patch`): items 7, 8, 2 with 9, 1,
   4, 3a, 3b, 5, 10a, 10c. The failing cells beside the engineer's counts (8 of 12; 6 of
   18; 215 of 264; 12 of 16; 565 of 988; the last five each fail). A repair whose test
   stays green with the repair out is a finding.
4. **Each item on the hidden window, before and after**, by the designer's own steps
   (the reports name the parts): the words on the status bar and in the panel, and the
   saved file or the volume where one is made. Before = the frozen build of that
   session; after = this head.
5. **One step to the side of each**:
   - *Item 1* (Chamfer and Fillet act at once only on picked edges and faces): with a
     face selected; an edge and a part selected together; a feature's row; two parts;
     nothing selected and no part in the document. Return with nothing clicked takes
     every edge: of which part when two are there? Escape: the document's bytes and the
     undo stack unchanged. The demos that press Chamfer or Fillet: which steps changed.
   - *Items 2 and 9* (a new pick is offered only for a lost reference): the table's 264
     cells are generated from the engine's kinds (`BuildError::one_of_each_kind`) by the
     feature kinds that take a pick: read how, and name any kind or feature it leaves
     out. **A real lost reference still gets its advice and its Use Pick button and the
     repair still works**: the bracket of `by-hand-12/parts/o-bracket-60-gone.solid`
     and one face that has split. A failure of size says what to type and the typed
     smaller size repairs it.
   - *Item 4* (a field shows the stored number, to six decimals): 20, 20.00002, 19.9996,
     0.1 + 0.2, 1e-7, 123456.789012, a negative, an angle. **A designer who clicks into
     a field that now shows more digits and leaves it without typing (Tab, Return, a
     click elsewhere): is an edit made, an undo step added, a body rebuilt, a number
     changed in the saved file?** For every kind of field you can reach. What the field
     shows must read back as the same stored number: type it into a second document
     and compare the saved bytes of that number.
   - *Items 7 and 8* (what moved is said; "Fix it" only where a Fix could have held
     it): the designer's three cases, then a sketch with one freedom left that the moved
     thing has no part in; a diameter as well as a radius; an angle.
   - *Items 3 and 5*: the Hole on a cylinder: the Angle field and its sentence at 0,
     90, 180 and after an edit of the angle; "Picked:" after a click on a face, on an
     edge, on nothing. A part with 14 holes: what the part's panel says now.
   - *Item 10*: the Corners field; a finished sketch with a centreline and with two.
6. **What was not built**: item 6 (the engineer says a Mirror's place under its seed is
   on purpose, decision N-050, and that at the end "Mirror 2 would repeat Circular
   Pattern 1's 12 holes"): read N-050 and `patterns.rs` near `feature_seed` and say
   whether that is so. Item 11 (three Undos for one dimension edit): try once to
   reproduce it by the designer's steps on the morning's bracket on the frozen build
   and on this head; say what you saw.
7. **The seam and the other branch's files.** The engine gained two kinds of failure
   and two questions (`crates/engine/src/lib.rs`): is every place in the app that reads
   a failure's kind still exhaustive, and does any place still search a sentence for
   words to decide the advice (`grep` for `contains(` near "Use Pick", "split", "gone")?
   In `app/src/refresh.rs` and `app/src/replies.rs` (another engineer's files) the
   change must be lines of panel fields only: list the lines.
8. **The cost**: `settle_cost` (the count test in the model) on this head: the count
   before the branch, with item 7's first commit, and now.
9. **The changelog's section for this branch**: each sentence true on this head; the
   known problems it lists (items 6, 11, 10b, 3c) said as they are.
10. **Runs**: the app's whole crate (item 1); the model's and the engine's whole crates
    (`cargo test --release --offline -p solid-model -p solid-engine`); the model's two
    file tests by name (`--test opens_as_main --test sketch_file_roundtrip`);
    `tools/gate/volumes.sh`; **the fourteen demos the engineer did not run** (it ran
    v0.4, 7, 8, 11, 14, 16, 17, 19, 20, 21, 22, 24, 26, 27, 28, 30, 31, 32, 33, 34):
    `tools/gate/demos.sh demos/<each of the others>`, which ends with "demos: N passed,
    M did not". One heavy thing at a time: the machine is shared with four other
    workers and is heavily loaded, so every run is slow; do not read a slow test as a
    hung one before the number of seconds in `tools/gate/hang-seconds` has passed.

## Rules that are not negotiable

- **The app is started by hand only like this**: `MAKEPAD_HIDE_WINDOWS=1
  SOLID_DATA_DIR=<a folder of yours> SOLID_LOCK_DIR=<a folder of yours> <a binary>
  --remote <a COPY of a file, or a new path, in your scratch folder> > app.log 2>&1 &`
  (it prints `[makepad-remote] pid=N ...`), driven with `<the solid-remote beside it> N
  <command>` (`help` lists them), and stopped with `solid-remote N quit`; confirm with
  `pgrep` that it has gone. **The binary has no `--help`: `solid --help`, a bare `solid`
  or any unknown flag opens a real window on the owner's screen. Never start it in any
  other form.** Never `kill`, `pkill` or stop by any other means a running app; never
  touch a `solid` process you did not start (the owner may have one of their own).
  Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document that has no path: each opens a system dialog on the owner's
  screen.
- **Never type `patch`**: in this shell it is an alias that fetches a package from the
  network. Use `git apply` / `git apply -R` or `/usr/bin/patch`. The same for `log`,
  `ni`, `ns`, `nrb`, `nrd`, `myip`, `myip2`: none is typed.
- No network requests, no installs, no new crates. `../mp/makepad`, `../mp/relax` and
  `../solid` are read-only. Nothing is pushed.
- Nothing is changed in the shared checkout /Users/edwardtan/git/solid-new or under
  `docs/notes/`; never bare `git stash`; your worktree's `git status --short` is empty
  when you finish (private copies, logs, parts and pictures go in your scratch folder).
- Builds are offline with `CARGO_BUILD_JOBS=6`. A test takes its temporary folder from
  `TempPlace`; you take yours from your scratch folder, never `/tmp`.
- If the session's permission check refuses a command, do not work round it: list the
  probe as not run and say what was refused.
- If the architect says "stand still", finish the command you are in and start no
  build, test or app until "go on".
- Times come from `date`. Every figure in your report comes from a command's own
  output. List every probe you did not run.
- Do not start other agents.

## What to hand back

About two hours. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAJ/review-aj-smalls1.md . Your
final message, at most 350 words, leads with **Clean** or **Not clean**, then: the whole
run of the app's crate (counts, each failure by name); the ten "fixed" tests in two
lines; the repairs out with counts; items 4 to 9 each in a line or two; findings worst
first, each with steps an engineer can repeat and the saved file; the runs with counts;
what you did not run.
