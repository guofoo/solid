# Review AB: the final tree of v0.34.1, before its tag (read-only)

You are reviewing "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework, at the commit that is about to be tagged v0.34.1. You wrote none of it and you
start without its authors' context. This is a read-only review: you find faults by reading
and by running; you fix nothing and commit nothing.

Read first:
- /Users/edwardtan/git/solid-new/AGENTS.md (the project's rules).
- Decisions N-108 and N-116 to N-124 at the end of /Users/edwardtan/git/solid-new/docs/DECISIONS.md .
- The top of CHANGELOG.md in your worktree: the entry `v0.34.1` with its known problems.

## Why this matters

v0.34 was tagged ninety minutes before a review found three ways to lose work in it.
v0.34.1 is repairs only. Its tag was held once already, by a review of the whole like this
one (`docs/notes/2026-12-04/review-n-final-tree.md`: a loss of work by Delete after a click
on a tool body's face, three wrong parts and two wrong numbers in repeated Holes). Since
then nine pieces of work have merged, each read and run on its own branch by a reviewer
who wrote none of it:

| Piece | What it is | Its last review (docs/notes/2026-12-05/) |
| --- | --- | --- |
| `picks` | the status names the row the tree lights; Delete asks before it removes more than the status names | `review-q-replay.md` |
| `viewsplit` | the view's file split in two, no behaviour meant to change | `review-v-viewsplit.md` |
| `kernel1`, `kernel2` | the kernel: a body turned by a scale keeps its exact faces; a cut close to a face is built; a fillet ends where the face beside it narrows to nothing | `kernel1-handback-2.md`, `kernel2-handback-2.md` (read by the architect) |
| `cpaxis` | Circular Pattern asks for its axis and never guesses one | `review-x2-cpaxis.md` |
| `fillet2` | Fillet and Chamfer at a boss, ledge or pocket; a refusal without the kernel's status | `review-u-replay.md` |
| `holes6` | a repeated Hole is measured against everything already cut; one receipt rule for the status | `review-r-replay5.md` |
| `trim2` | Trim cuts wherever two curves meet and changes only the curve clicked; Tangent at a point, file version 45 | `review-y-replay.md` |
| `delete4` | what Delete offers and says; a failed row stays marked | `review-aa-delete4.md` |

Each was reviewed alone. Three of them were merged together in the last three hours
(`holes6`, `trim2`, `delete4`) and **nobody has read or run them as one tree except the
suite**. The last time that was so, a loss of work was found exactly where two reviewed
repairs met. **Your verdict decides whether the tag is given**: it is held only for a loss
of work or a wrong part or number (or a saved file that the last release's build reads
differently); anything else you confirm is listed as known. Work by the method that has
found the faults so far: replay a known fault, go one exit, one route or one stage to the
side of what a table covers, prove a finding by running it, and list every probe you did
not run.

## What you have

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v016 (it stands detached at
  another commit): first `git checkout --detach fbd91829` there, then build
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAB (make
  it; probes in `probes/`, parts in `parts/`).
- Frozen builds to compare with, each with its `solid-remote` beside it:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin/solid (the last tagged
  release's reader, v0.34) and
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-5cf94c13/solid (`main` of this
  afternoon: without `holes6`, `trim2` and `delete4`).
- The reviews named above, with their probes and parts in the folders beside them
  (`review-r-replay5-work/`, `review-y-replay-work/`, `review-u-replay-work/`,
  `review-x2-probes/`, `docs/notes/2026-12-04/review-n-probes/`: `four.py` there reads from
  the hidden window the four things that must agree: the status, the tree's lit rows,
  Properties, and what Delete removes).
- The designer's last session and its parts: `docs/notes/2026-12-04/by-hand-9-on-v0.34.1.md`,
  `docs/notes/2026-12-04/by-hand-9/parts/`.
- The demo scripts under `demos/` and `demos/lib/` show how the hidden window is driven.

## What to do, in this order (about ninety minutes by the clock; use them)

**1. Where the last three meet each other.** Read `git log --first-parent -6 fbd91829` and
the merges' combined diffs (`git show --diff-merges=dense-combined <merge>`). Then, on the
hidden window, by saved files:
- **The status after a command, now that one rule writes it** (`holes6`'s
  `publish_build_notices`: the settled status begins with the receipt of the row the
  command made, and a build's notice follows it). Trim's receipt is the longest in the
  product and `trim2` never ran under that rule; Delete's receipts were rewritten by
  `delete4` on top of it. In an open sketch of a part that has a failing or short-cut row
  below it (a Hole pattern "(3 of 4 cut)", a failed Fillet): Trim, then Finish; Trim, then
  Undo, then Redo; Delete of a curve; Delete while Trim is armed. Is the receipt ever lost,
  cut, or followed by a sentence that is false at that moment?
- **Trim and a part that stands on the sketch.** A sketch whose circles carry Holes, a
  pattern, an Extrude with a Fillet at its foot: trim a curve, Finish. What the rows say,
  what is rebuilt, the count a pattern states, the volume against a hand figure. Then
  delete the trimmed curve's cutter, and Delete "only" of the sketch's feature.
- **A file with everything new in it**: a sketch with a Tangent at a point (version 45),
  a Fillet on a split junction (version 44's name), a Circular Pattern with a chosen
  axis, a Hole row with a copy left out. Save, reopen, save again: the same bytes? Open it
  with the frozen `main-bin-5cf94c13` and with `main-bin` (v0.34): each must refuse it in
  words or open it right, never open it wrong. And every file under `tools/gate/parts` and
  `samples/`: opened and saved by this build, the same bytes as before?
- **Delete where a Hole row counts** (`delete4` × `holes6`): a pattern whose row reads
  "(N of M cut)": Delete of the seed, of the pattern, of the pocket a copy fell in, each
  with every button the question offers; what the rows then say and the volume.

**2. The losses of work that have held a tag, on this tree, on the hidden window, by the
saved file.** One line each, held or what happened:
- a face of a Boolean's tool body clicked in the view, then Delete (review N, finding 1);
- Plane, Shift-click the first of two faces, Escape (and Cancel Plane), Delete;
- Revolve and Revolve Cut, an unused sketch clicked, the axis list left by Escape, by
  another command, by Undo, then Delete;
- Use Pick on a sketch, a face clicked, then Plane; Use Pick waiting, a click on empty
  space, then Delete;
- Edges open on one Fillet, another row pressed in the tree (and another part's heading,
  with Shift+Delete), then Delete;
- a recent file opened while a tool waits, then Delete in the new document;
- "Delete ... only" on the designer's plate: the part keeps a body and the repair the
  reason names works;
- a size typed while the part rebuilds, Return, Save, reopen (what the file holds);
- Circular Pattern pressed, the axis question left by Escape, by another command, by a
  row pressed, by Undo, then Delete and Save: is anything half-made saved?

**3. The wrong parts and numbers that have held a tag.** Review N's five (a copy of a Hole
at a sketch point drilled into higher stock; a counterbore broken through the side of a
plate; a pad drilled or not by the part's distance from the origin; a nearly coincident
bore that raises the written volume; a count in a unit nobody entered) and review R's last
(a Mirror of a Linear Pattern that left out a drill that cuts): each by its part, the
volume against the hand figure in that report.

**3b. A wrong part found two hours ago on `main`, to be scoped, not yet repaired**
(`review-aa-delete4.md`, its side finding; the part is
`review-aa-work/parts/` or `docs/notes/2026-12-02/` by-hand-5's `enclosure-utn.solid`):
Hole 1, Mirror 1 of Hole 1, Mirror 2 of Mirror 1. With Hole 1 **suppressed**, Mirror 2
still cuts two holes ("Mirror 2 (2 of 2 cut)", 78150.489 mm3 for 78209.394). Confirm it
on this build, then say (a) whether the frozen v0.34 build (`main-bin/solid`) does the
same, and (b) how far the class reaches: a suppressed seed under one Mirror, under a
Linear and a Circular Pattern, under a pattern of a pattern, a Mirror of a pattern; a
suppressed Mirror or pattern under another; a seed that fails instead of being
suppressed; a rolled-back seed. One line per case: what is cut, what the row says, the
volume. This one is known and will be listed; it does not by itself decide your first
line, but its reach does matter: say plainly if any case of it is new since v0.34.

**4. Three new parts, as a designer would build them**, with volumes worked by hand first
(state the closed form; check it twice):
- a lever of two bosses joined by a web drawn as two circles and two tangent lines and
  **trimmed to one outline**, a Fillet at the foot of each boss, a hole in each;
- a flange with a bolt circle by Circular Pattern about a chosen axis, one copy of which
  lands in a notch, then the notch deleted;
- a plate with a Linear Pattern of counterbored holes mirrored across a pocket.
Every written volume against your figure; every count a row states against the holes you
can count; STEP out and in from the command line (`solid --export-step out.step
part.solid`, then `solid --remote out.step` hidden). One fault of the STEP reader is known
and in work, and is not a finding: a body with a plane ring whose coordinates carry noise
of 1e-9 mm can be refused by the export's own read-back check
(`docs/notes/2026-12-05/stepback-report.md`).

**5. Ten minutes on anything that looks wrong to you.**

## Rules that are not negotiable

- Read-only for the product: change no file under `app/`, `crates/`, `vendor/`, `demos/`,
  `tools/` or `docs/`, and commit nothing. Throw-away tests are allowed: keep a copy of
  each under your scratch folder's `probes/` and remove it from the worktree before you
  finish; the worktree ends clean (`git status --short` prints nothing).
- Edit files only in your worktree and your scratch folder. `../mp/makepad`,
  `../mp/relax` and `../solid` are read-only. No network requests, no installs. **Never
  type `patch`** (in this shell it is an alias that fetches a package from the network):
  `git apply` / `git apply -R`. Never `log`, `ni`, `ns`, `nrb`, `nrd`, `myip` either.
- Offline builds with `CARGO_BUILD_JOBS=6`. The machine is shared: run the tests of what
  you are reading, not the whole suite (the release check ran all of it on this commit),
  and never two heavy runs side by side. **Wait for your own runs in the foreground of
  your own turn: do not leave a run in the background and end your turn.**
- The app only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data
  SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <a COPY of a file, in your
  scratch folder> > app.log 2>&1 &`, always with a file path; it prints
  `[makepad-remote] pid=N`. Drive it with `./target/release/solid-remote N <command>`
  (`help` lists them). Stop every app you start with `solid-remote N quit` and confirm
  with pgrep that it has gone. Never kill or pkill. Another `solid` process on this
  machine is not yours: never touch it. **Never start the binary in any other form: it
  has no `--help`, and `solid --help`, `solid` alone or any flag it does not know opens a
  real window on the owner's screen that you cannot close.** The only command-line forms
  are the one above, `solid --export-step <out> <file>` and `solid --export-stl <out>
  <file>`.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path.
- A check that a body is exact uses the display worker's final answer. Times from `date`.
- Honest reporting: a probe you did not run is reported as not run, with why.

## What to hand back

Write the report as you go to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/review-ab-final-tree.md .
**Its first line says whether the tag can be given: "Clean" if you confirmed no loss of
work and no wrong part or number, or what holds it.** Then: findings worst first, each
with file and line where there is one, steps an engineer can repeat, CONFIRMED or
SUSPECTED, its severity (loss of work, wrong geometry or number, wrong behaviour,
cosmetic), and whether the frozen `main-bin-5cf94c13` has it too; part 1 per bullet; parts
2 and 3 in a line per case; part 4 per part with its volumes; every probe you did not run.

Your final message is a digest of at most 350 words: the first line as above, the findings
in a line each with their severity, the two clock times read with `date` at the start and
the end, and the full path of your report.
