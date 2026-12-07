# `smalls1`: the small ones of the eleventh by-hand session (v0.34.2, repairs; draft, starts when a place is free)

To a fresh engineer. You are an engineer on "Solid", a SolidWorks-class 3D CAD application
in Rust on the Makepad framework. A designer with ten years of SolidWorks used the tagged
build and listed small things that are wrong or untrue on the window. None loses work.
Each is a repair of a command that exists: no new command. They are six, each with a rule
written by the architect (decision N-136, point 4); you build the rules and say where the
code cannot keep one.

Read first, whole: /Users/edwardtan/git/solid-new/AGENTS.md ; decisions N-103, N-130 and
N-136 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md ; and the designer's report,
/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/by-hand-11/by-hand-11.md : finding 3
and finding 8 under "Findings of kinds (b) and (c)", the "Small" notes in step 1 (the
Hole's panel) and in step 2 (its points 3, 4 and 5), and the first line of step 6. The
parts are beside it in `parts/`, the pictures in `pics/`.

## The six, each with its rule

For each: **first show the cause by running** (a test of the app's state as its own tests
drive it, or the hidden window), in two sentences with file and line; then the repair;
then a test that fails with the repair taken out.

1. **Chamfer or Fillet pressed with a whole part or a feature selected takes every edge
   at once.** "Chamfer pressed while a new Box is still selected chamfers every edge at
   1 mm at once (23826 on the 40x20x30 box). Should: wait for edge picks."
   *Rule:* Chamfer and Fillet act at once only on edges and faces that are selected.
   With a part, a feature's row or nothing selected, the tool opens, builds nothing and
   says what it wants and what Return would do ("Chamfer: click the edges or faces.
   Return takes all 12 edges of Box 1"): Return with nothing clicked takes every edge,
   so what could be done in one press is still done in two, and nothing is taken
   silently. Escape leaves the document unchanged and adds no undo step. Say which
   demos and tests press Chamfer or Fillet with a part selected today, and list each
   whose steps change, old and new.
2. **"Press Use Pick, then click the new ..." is advised where no reference is lost.** A
   Hole typed to 100 mm: "The cut removes the entire base body. Press Use Pick, then
   click the new flat face". A Chamfer typed to 15: "... Press Use Pick, then click the
   new edges. Shift-click to add a reference, then press Return or Use Pick". A fresh
   Plane that has not failed reads "Press Use Pick, then click the new flat face".
   *Rule:* the advice to pick again is offered only for a failure whose kind is a lost
   reference (an edge or a face that is gone, has split or cannot be found). A failure
   of size says the size and what to type ("... Type a smaller diameter"). A row that
   has not failed offers no repair. The kind of a failure is a value where the advice is
   made, not words searched in a sentence: say where the advice is made and what it
   reads today. Held by a table: every kind of failure the engine names (generate the
   list from the type) by the feature kinds that take a pick: advice or none.
3. **The Hole's panel says three untrue or unreadable things.** (a) The Angle field
   reads "180" while its sentence and its label say 0 degrees. (b) While the tool is
   open: "Picked: the displayed body. The feature could not be identified", after a
   click on the top of Box 1. (c) "From end" shows "9.837769", the six decimals of a
   click.
   *Rules:* (a) a field shows the number its sentence says, by one function. (b) The
   line names what was clicked as a row of the tree would ("Picked: a face of Box 1")
   or says nothing; "could not be identified" is never said of a pick that the tool
   then uses. (c) Is covered by rule 4. Report, do not build: what a click stores for a
   position, and what storing it rounded to 0.001 mm would change (how many tests' and
   demos' expectations; any line of `tools/gate/volumes.txt`).
4. **A length field hides digits the designer typed.** "The Depth field shows '20' for
   20.00002, 20.0004 and 19.9996", "hiding why a volume is off".
   *Rule:* a field of a length or an angle shows the stored number in the shortest text
   that reads back as the same stored number, to at most six decimals, with no trailing
   zeros: 20 reads "20", 20.00002 reads "20.00002", 19.9996 reads "19.9996". One
   function for every such field of every panel; say where today's three decimals are
   made and how many places call something else. A status or a receipt keeps its own
   rounding ("Height 20 mm"): only fields change. Held by a table: the values above and
   0.1 + 0.2, 1e-7, 123456.789012, by every panel field that shows a length or an angle
   (generate the list of fields).
5. **The part's panel shows one row's count as the part's.** "Part 1's panel says '12 of
   12 holes cut' (the last pattern's count) on a part with 14 holes."
   *Rule:* the part's panel says of holes the part's own total, summed from the counts
   its rows show ("14 of 14 holes cut", or "13 of 14 holes cut: Mirror 1 leaves 1
   out"), or, if the counts are not at hand there as values, nothing. Never one row's
   count under the part's name. Say which you built and why.
6. **A Mirror on a Plane is put in the tree above the Plane it uses.** "Mirror 2 of Hole
   1 on Plane 1 is put in the tree directly under Hole 1, above Plane 1 that it uses
   (SolidWorks adds a feature at the end)."
   *Rule:* a new feature is never placed above a row it reads; it goes at the end of
   its part's history, or at the bar when the history is rolled back. **Before any
   change: find why a Mirror (and a pattern) is placed under its seed today** (the
   decision or the test that put it there; `git log -S` and `docs/DECISIONS.md`), and
   whether the place changes what is built (a repeat of a Hole before or after a later
   feature). If it was placed there on purpose or the place changes a body, stop and
   report with the case: do not move it. If it is free to move, new documents only: no
   stored file changes its order (`opens_as_main`, `every_tracked_part_round_trips`).

**Not in this piece** (other engineers have them; do not repair them, report what you
meet): what the status says of failures and of counts after an edit, the rows' counts
dropping for a moment after an edit, "Showing X", the two forms of a failure's sentence
(`status1`, decisions N-137 and N-139, in `app/src/history.rs`, `replies.rs`,
`refresh.rs`' status code, `combine.rs`, `answer_gate.rs`: **stay out of those
functions; where a panel's field is in `refresh.rs`, keep the change to the lines of that
field and name them in the hand-back**); relations of a typed chain and a click that picks
nothing in a sketch (`sketch9`, `app/src/sketch_tools`); Reverse Direction on the
Extrude's row (v0.35); a Hole's kind and size before its place; one Undo for a sketch
edit.

## Evidence

The whole test crate of every crate you touched (the app's; the model's too if rule 6
takes you there, plain and with `SOLID_SKETCH_COMPARE=1` only if you touched the sketch's
file code); `tools/gate/volumes.sh` if the model or the engine changed; the demos that
press Chamfer, Fillet, Hole or Mirror through `tools/gate/demos.sh` (name them). **A demo
or a test whose expected words or steps change is listed in the hand-back, old and new.**
On the hidden window, the designer's own steps for 1, 2, 3 and 5, each status and panel
line word for word. One heavy run at a time. Logs under your scratch folder, each with its
commit at the top; never cut a run's output with `head`.

## Where

- Worktree: @WORKTREE@ , on the new branch `smalls1` cut from `main` (it is made and
  checked out for you: `git branch --show-current` says `smalls1`).
- Scratch: /private/tmp/claude-501/s/283008210176/scratchpad/smalls1 (make it).
- The frozen build of the tag v0.34.1, to see each fault as the designer saw it:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-v0.34.1 .

## Rules that are not negotiable

`../mp/makepad`, `../mp/relax` and `../solid` are read-only; `vendor/` is not touched; no
network requests, no installs, no external crates. **Never type `patch`** (in this shell
it is an alias that fetches a package from the network: use `git apply` / `git apply
-R`), nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`. Offline builds with
`CARGO_BUILD_JOBS=6`; the machine is shared with four other workers: one heavy run at a
time, **in the foreground of your own turn: never leave a run in the background and end
your turn.** If the architect says "stand still", finish the command you are in and
start no build, test, demo or app until "go on".

UI code reaches geometry only through `engine`; the UI thread never blocks. A test waits
for a fact, never on the clock, and takes its temporary folder from `TempPlace`.

By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
folder of yours> SOLID_LOCK_DIR=<a folder of yours> <the binary> --remote <a COPY of a
file, in your scratch folder> > app.log 2>&1 &`, and stopped with `solid-remote N quit`
(confirm with pgrep that it has gone). **The binary has no `--help`: `solid --help`, a
bare `solid` or any unknown flag opens a real window on the owner's screen. Never start
it in any other form.** Never kill, pkill or TaskStop a running app; never touch a
`solid` process you did not start. Never press Open, Import STEP, Save As, Export STL or
Export STEP in a window, and never Save a document with no path. If this session's
permission check refuses a command, do not work round it: list the step as not run and
say what was refused.

You commit on your branch only, one commit for each of the six so that one can be left
out; nothing is changed in the shared checkout /Users/edwardtan/git/solid-new or under
`docs/notes/`. Times from `date`. Honest reporting: a failure is a failure, a skipped
check is skipped, and every figure in the hand-back comes from a command's own output.
The changelog: a section under `## v0.34.2: repairs (in work, not tagged)`.

About four hours. A rule that cannot be kept as written is not bent: that one of the six
is handed back as "not built" with where and why, and the others go on.

## What to hand back

At most 350 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits, one for each of the six; for each, its cause in a sentence with file and line,
what was built or why not, and its test's count with the repair out; the answer to rule
6's question; the demos and tests whose expectation changed, each in a line; the words
on the window; the suites and the demos with counts from the logs; what is left.
