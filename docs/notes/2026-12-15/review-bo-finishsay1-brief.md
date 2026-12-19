# Review BO: `finishsay1`, what Sketch on Face says of a pick it cannot use, a closing that points at a hidden part's row, and how a number is shown (brief for an Opus reviewer who wrote none of it), 2026-12-15

You are a reviewer on Solid, a CAD application in Rust on Makepad. A Codex engineer built
two laws of the window's words and one of its numbers on branch `finishsay1`. By the
owner's rule (decision N-101) a repair is read and run by an engineer who did not write it
before it merges, and **a review is clean when it confirms no loss of work and no wrong
part or number**; for a branch about words, "wrong" is a sentence on the window that is
false, a number that is not the one stored or measured, or something left out with
nothing that says where it is. You judge the branch, not the whole program (N-322): a
fault that is the same on `main` is listed, not held against it.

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
     `git apply`; ask `whence -w <word>` when unsure;
   - **the last rule in that file, decision N-364: the remote client's compact tree
     prints at most 40 characters of a value.** Read every status, hint, readout, field
     and panel text whole with the node's `json=1` form, and say in the report how you
     read them.
2. `/Users/edwardtan/git/solid-new/AGENTS.md` (who does what; "Done means"; "Checking the
   running app").
3. In `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`: **N-372** (the measurement and
   laws F and H; law R is ruled there and is *not* in this branch), **N-387** (law N, the
   number, which narrows a sentence of N-372; the bar's late answer), **N-394** (what came back: law N as built, one distinction accepted, and the late
   answer measured and not repaired here),
   and N-379, N-380, N-374, N-355, N-365 where they cite them.
4. `/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/finishsay1-stage1-handback-codex.md`
   with `finishsay1-stage1-evidence/` (the measurement: its cases are the known faults),
   `finishsay1-stage2-handback-codex.md` with `finishsay1-stage2-evidence/` (laws F and H
   built), `finishsay1-stage2b-message.md` (what was asked after it) and
   `finishsay1-stage2b-handback-codex.md` (what came back).

## Where

    /Users/edwardtan/git/solid-new/.worktrees/new/port1     branch `finishsay1`, head `8cc4df73`
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewBO/

`8cc4df73` is the engineer's head `7415e8b0` with `main` merged in by the architect (no
conflict). `main` brought typed Corners in a sketch (`slotcorners1`) and the toolbars
that wrap (`toolwrap1`, decision N-392). **Nobody has built that merge: build it with
its tests before anything else** (`cargo test --release --offline -p solid --no-run`);
if it does not build, stop and report that. The branch's own change is `git diff main...HEAD` there. You commit nothing and
leave `git status --short` empty. Every cargo command and both gate scripts run with
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, and anything longer than a minute as a
background task you can stop. **Take nothing out in that tree while a run builds or runs
there:** do the take-outs after it ends (`git apply` a cut, run the filter,
`git apply -R`, see the tree clean), or in a private copy with its own target folder.

## What to do, in this order

**1. The number first (law N).** The first build of this branch put roundoff on the
window as a number ("−3.673940397e-16", "Point 2 at (-12, −4.26e-15)") and the ruling
was narrowed for it. That is the thing a review must not miss, so look for it before
anything else, where the engineer's fixtures do not go: parts that are turned (a sketch
on a face of a rotated or revolved body, a plane at an angle), patterned (a copy's face,
a Circular Pattern at angles that are not right angles), mirrored, imported (the tracked
STEP samples opened as documents), and on the tracked sample parts and the demos'
documents.
- *(b) A computed reading* (Measure of every kind, the mass properties and the centre, a
  run's length, an area, a point's place after a projection, a Hole's place fields, a
  Section's offset, the sketch's point words, the bar's "moved to"): three decimals;
  where three would say 0, up to six; **a magnitude under 0.000001 is 0**. Read every
  text of the window in each state and search what you read for a minus before a zero, an
  exponent, or more than six decimals. Is any true distance of 0.000001 or more shown as
  0? Is anything under it shown as a number? At the line itself: 0.0000005, 0.000001,
  0.0004, 0.0005, both signs. Is "-0" ever written?
- *(a) A number a person gave* is shown whole (`fields::field_number`: the shortest text
  that reads back as the stored number): for every numeric field of the features' forms
  and of a sketch, type the smallest the field takes, and 12.3456789, and read the field,
  the receipt on the bar, the row and Properties. Linear Pattern's three receipts of its
  spacing started this: all three, by both routes. List every sentence you find that
  repeats a stored value and still rounds it, and say for each whether `main` says the
  same (then it is `main`'s, listed) or the branch made or changed it (then it is a
  finding).
- *In the code:* the helper that took a scale is gone (`computed_component`,
  `computed_pair`: grep), no call site carries a scale, nothing in `app/` writes a
  number in scientific notation, the engine's `drill_measure` is untouched
  (`git diff main...HEAD -- crates/engine`), and the test of 2026-12-02
  (`overlapping_coplanar_faces_touch_regardless_of_where_each_was_clicked` in
  `app/src/measurement/tests.rs`) has its name and its expectation as on `main`.
  The engineer says the table of fields reads 1,257 field texts and that its
  end-to-end cells (field, receipt, row, Properties) are only Linear Pattern's three
  routes at two values: the other fields' receipts and rows are yours to sample by
  hand, a dozen at least, of different tools.
  Of the formatter's call sites, is any stored value sent through `show_number`, or any
  computed one through `field_number` (which would bring the roundoff back)?

**2. Law F: Sketch on Face answers with the one obstacle that pick established.**
Replay the measurement's 61 cases on hidden windows by both routes (the tool in hand
then the pick; the pick then the press): the cylinder's wall, an edge, a row, a hidden
part, a row past Roll Back, a body that is not built, a plane whose reference is gone,
the click taken during a rebuild. Take the one function out (`app/src/finish/support.rs`)
and see the table fail on content. Then to the side: two obstacles at once (a curved
face of a hidden part; a row past Roll Back under a hidden part; a body that is not
built and is hidden): which is said, and is it one the pick has not met? The press after
a selection: is the reason said before the prompt, and is the tool then usable? Every
sentence that says something was waited for: was that thing in fact going on?

**3. Law H: doing what a closing says shows the rest.** The engineer followed 198
states in a table. Follow by hand, on windows, at least twenty closings of different
kinds from the state the window is in: where a row's part is hidden the closing names
the part to show first, by name, each part once; after you do exactly what it says
(the check box, then the row), is every notice it left out on the window? Several hidden
parts; a hidden part with a long name at a narrow window (`main` now wraps its toolbars
and states a least width of 483 points: decision N-392; is the closing still whole or
cut with a pointer?); a part hidden and under Roll Back; a tool in hand. Is there still
a closing that leads in a circle?

**4. The bar's late answer: measured, not repaired (N-394).** The engineer found two
causes and repaired neither, as it was told to if they were not one; the repair is
queued as a branch of its own. Two things are asked of you here, and no more. Is the
changelog's sentence under "Still open" true to the window ("Checking the input to
Chamfer 1" stays on the bar after Properties has the failure, until the row is picked
again)? And on a window, not in a probe: with the stack of three failed parts, does the
bar complete itself with the three "Showing Box" endings and no click? What you see of
other sentences that wait and stay ("Checking …", "Building …", "Solving …") is listed
for that branch, not held against this one, unless `main` does not do it.

**4b. The fields that show solved geometry** (an outline's size and centre, a corner, a
sketch point, a flat Hole's offsets) keep six decimals by the engineer's choice
(N-394). One question: with a value of more digits in the file (type 4.12345678 where
the field takes it, or make it by a drag), does Return on that field, untouched, or Tab
through it, change the saved file? Compare with `main`'s build if it does.

**5. The three small sentences:** a Loft with no section accepted asks for the first;
two faces that were never parallel are "not parallel"; the Linear Pattern's spacing (with
law N). And the merge with `main`: in the guards' tables (`app/src/tests/sources.rs`) no
side's row was dropped.

**6. Read the tables.** Are the expected words and numbers written by hand, or made by
the code under test (twice today a table whose expectation the program computed agreed
with a wrong program: N-386, N-389)? Does each cell enter where the window makes the
state? Which lists define the cells, and what of the class is not in them?

**7. Runs** (command, passed, failed, ignored, seconds for each):
- `cargo build --release --offline -p solid -p solid-remote-client`
- the tables: `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::`
  and `cargo test --release --offline -p solid -- fields:: measurement:: mass_properties:: edit_gate:: deferred_input:: patterns:: dimensions:: inspect_view::`
- the guards that read the sources:
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- the demos: the engineer says `git diff main -- demos` was empty at its head; see that
  it is at yours, and run by `tools/gate/demos.sh <those>` the three or four whose
  steps cross what the branch changed (a Sketch on Face, a pattern's receipt, a
  Measure, a Section).
**Not yours:** the app's whole crate, the volumes and the whole demos gate are run by
the architect on another machine at this head; that run is going now, and what it shows will be sent
to you. The engine's crate (the branch changes `crates/engine`? check, and say) is the
engineer's run: 465 passed.

## The report

Your last message is the report (write it to `report.md` in your folder as well if you
can). **Its first line is "Clean by N-101" or "Not clean"**, and if not clean, by which
class: a wrong number, a false sentence, something left out with no pointer, the merge
with `main`, or another (decision N-284). Then: what you found of law N, with the texts
read and the parts they were read on; each replay with the words you read; each take-out
with its failing cells; the tables as you read them; each step to the side with what you
did and saw, findings numbered with the exact steps, the words on the window and the
file; each run; **every probe you did not run**; and the end state: the tree clean,
every hidden window you started ended with `quit` and seen gone (the pids), nothing of
yours running. The owner has a window of the app open and other agents have hidden
ones: touch only what you started.
