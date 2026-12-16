# Review BQ: `loftflip1`, two parallel sections give the same body however each sketch's grid was made (brief for an Opus reviewer who wrote none of it), 2026-12-15

You are a reviewer on Solid, a CAD application in Rust on Makepad. A Codex engineer
repaired the exact Loft in the engine on branch `loftflip1`: a Loft between two parallel
sketches was shown as an approximate body whenever the two sketches' grids were stored
differently (a sketch on Top and a Plane 40 above Top is one such pair), though an exact
body exists. By the owner's rule (decision N-101) a repair is read and run by an engineer
who did not write it before it merges, and **a review is clean when it confirms no loss
of work and no wrong part or number**. Here that is: no body with a wrong volume or a
wrong shape, no Loft twisted, mirrored or inside out, no saved file that opens to a
failed row or a different part, no side or cap under a wrong name. You judge the branch,
not the whole program (N-322): a fault that is the same on `main` is listed, not held
against it.

## Read first

1. `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`: the rules of the
   house. All of them bind you. Three matter most here:
   - **the app is started only hidden** (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
     path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), and ended with the remote
     client's `quit`, never a signal; the binary has no `--help` (`solid --help` or
     `solid` alone opens a real window on the owner's screen); never Open, Import, Save
     As or Export on a window, never Save a document with no path;
   - **no short bare word as a command** (the shell has about 550 aliases: `patch`, `cc`,
     `gpristine` and others do damage); use full paths (`/bin/cp`, `/usr/bin/patch`) and
     `git apply`; ask `whence -w <word>` when unsure; in zsh quote globs, and write
     `"${b}:path"`, never `$b:path`;
   - **read every text of the window whole** with the remote client's `json=1` form (its
     compact tree cuts a value at 40 characters), and say in the report how you read
     them.
2. `/Users/edwardtan/git/solid-new/AGENTS.md` (who does what; "Done means"; "Checking the
   running app").
3. In `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`: **N-363** (the measurement, the
   law, the repair's reach, the two further laws), **N-398** (what came back, and the one
   case ruled outside it), N-380 and N-384 (the order of a Loft's sections and the names
   of its caps and sides), N-386 (an expectation computed from the result finds
   nothing).
4. In `/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/`:
   `loftflip1-stage1-handback-codex.md` with `loftflip1-stage1-evidence/` (the
   measurement), `loftflip1-stage2-message.md` (what was asked), and
   `loftflip1-stage2-handback-codex.md` with `loftflip1-stage2-evidence/` (what came
   back; `report2.md` there is the engineer's full report).

## Where

    /Users/edwardtan/git/solid-new/.worktrees/new/reviewP     branch `loftflip1`, head `da8dea40`
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewBQ/

The branch was cut from `main` at `486ba0bf`; its own change is `git diff main...HEAD`:
seven files, in `crates/engine` (the repair), one new test in `crates/model/tests`, and
the changelog. Nothing under `vendor/`, nothing in `app/` (check both). `main` has since
gained the toolbars that wrap, in `app/` only. You commit nothing and leave
`git status --short` empty. Every cargo command and both gate scripts run with
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, and anything longer than a minute as a
background task you can stop and wait for. Take nothing out in that tree while a run
builds or runs there: use a private archive of the head with its own target folder
(`git archive`), which is also how to build `main`'s app (`486ba0bf`) to make files
with.

## What to do, in this order

**1. First, the one way this repair could lose work: files saved before it.** A Loft
that `main` showed approximate is exact here. Whatever a person built on the approximate
body was saved with points and names taken from that body. Build `main`'s app in a
private archive, and on hidden windows of it make and save, with the tools: a Loft of a
circle of 16 on Top to a circle of 30 on a Plane 40 above Top (approximate there), and
on it, in separate files and together: a Fillet and a Chamfer on the small rim, on the
large rim; a Hole on a cap; a sketch on a cap with something drawn; a Linear Pattern of
the Loft; a Cut by it; a Mirror; a Shell. The same for two rectangles, and for a pair
whose second sketch is on a back face (normals reversed), turned, and shifted sideways.
Read each file's rows, volumes and notices on `main`'s build, whole. Then open each on
this build: **every row builds on the edge or face it named, no row is "(failed)" that
was not, no volume is outside what the old file showed ("about 17100" against
17115.182), a sketch that was fixed stays fixed and says so, and a save without an edit
writes the same bytes.** A finish that lands on another rim, or fails, is the finding
this review exists for. The engineer's eleven files passed; yours should be other ones.

**2. Replay the law on hidden windows of this build:** a sketch on Top and a Plane 40
above Top, a circle of 16 to one of 30: exact, 17132.152 mm³ (by hand:
π·40/3·(8² + 8·15 + 15²)); a Fillet on its rim with its volume read; a Plane on its cap;
a sketch on its cap that follows when the Loft moves. The same with the second plane
made on a back face, turned 37°, shifted sideways 27 mm. One that stays approximate (two
D shapes of two sizes), with its sentence.

**3. Take the repair out** (the old arm of `Solid::Loft` back, in a private archive)
and see the table fail on content; and one or two of the five reasons' sentences.

**4. Read the table** (`crates/model/tests/loft_grids.rs`, 14,160 cells, and
`crates/engine/tests/loft_frames.rs`). Is each expected volume a figure from a formula
the test writes for itself (a frustum, a prism), or the body's own answer read back? Is
"exact" asserted from the display worker's final answer? Are the caps' and sides'
expected names written from the pair made by a plain offset, or from the pair under
test? What do the 5,130 "approximate because of the outline" cells assert: the reason's
words, or only that there is a reason?

**5. One step to the side.** Yours to choose; these are where I would look. For every
body: the volume against a figure by hand, and the shape (a section of the mesh at half
height, or the faces' names and areas), not only "exact".
- *Outlines equal only by a mirror or a turn.* `crates/engine/src/sketch.rs` (about line
  395) now calls two outlines equal across a change of start vertex and of direction.
  An L shape and its mirror image; a D shape and the same D turned a quarter; a slot and
  the slot turned 30°; a rectangle 20 by 10 and one 10 by 20 in the same place: none of
  these pairs is "identical outlines directly in line". What is built for each: exact
  and right, approximate with a true reason, or exact and **wrong**?
- *Two rectangles:* the second turned a quarter (sides parallel, width and height
  exchanged: exact? its volume by the prismatoid figure); turned 45° (approximate, and
  says the sides are not parallel); centres apart sideways; one inside the other and
  not; a square to a rectangle.
- *Two circles:* centres apart sideways (the volume is the right frustum's); sizes
  exchanged (30 below, 16 above); equal circles (a cylinder).
- *The signed distance:* the second section below the first, above it, and the two
  sketches picked in the other order: the same body; which section is first; the caps'
  and sides' names against the plain pair (N-380: a side is called by the line of the
  first section it rises from).
- *A stored Loft keeps its order* (`crates/engine/src/sections.rs`): a file from `main`
  whose Loft was saved in what is now "the other" order: its caps' and sides' names
  unchanged, and a Fillet on a named side still on that side.
- *Who else is changed:* what else calls the functions this branch touched (the outline
  comparison, `normal_span`, the sections' direction): Sweep, Extrude of two outlines,
  Revolve, a sketch's closing? Any body of the tracked samples and the demos' documents
  that changed from approximate to exact, or changed at all (`tools/gate/volumes.sh` is
  the engineer's run: 39 as recorded; look past the 39).
- *The five reasons:* each on a window, and true of the pair it is said of.
- **Known, ruled outside this branch (N-398), listed not held:** after a reopen, two
  sketches picked before a support has been resolved can be ordered the other way. See
  whether the changelog says it; do not spend windows on it.

**6. Runs** (command, passed, failed, ignored, seconds for each):
- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid-model --test loft_grids` (about 15 minutes)
- `cargo test --release --offline -p solid-engine --no-fail-fast`
- `cargo test --release --offline -p solid -- patterns:: finish:: features::`
- the guards that read the sources:
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/volumes.sh`
**Not yours:** the model's whole crate (the engineer's run of 6,772 s stands: 914
passed, 0 failed, 4 ignored), and the app's whole crate and the whole demos gate (the
architect runs them on another machine, on this head merged with `main`).

## The report

Your last message is the report (write it to `report.md` in your folder as well if you
can). **Its first line is "Clean by N-101" or "Not clean"**, and if not clean, by which
class: a wrong volume or shape, a saved file that opens differently, a wrong name, a
false sentence, or another (decision N-284). Then: the saved files of step 1, each with
what `main`'s build read and what this build read; each replay with the figures; the
take-out with its failing cells; the table as you read it; each step to the side with
what you did and saw, findings numbered with the exact steps, the words and figures on
the window and the file, and whether `main` does the same; each run; **every probe you
did not run**; and the end state: the tree clean, every hidden window you started ended
with `quit` and seen gone (the pids), nothing of yours running. The owner has a window
of the app open and other agents have hidden ones: touch only what you started.
