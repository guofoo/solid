# Review BS: `gatefew1` stage 2, round 2, second read (brief for a Codex reviewer who wrote none of it and read none of it before), 2026-12-16

You are a reviewer on Solid, a CAD application in Rust on Makepad. A sketch can follow
edges of the part it stands on. Opening it for editing before the part had been rebuilt
let an edit be written against edges that were not yet the real ones (a point saved near
-5 mm that belonged at 22.5; a solid of 1,620 mm³ that should be 3,600): a wrong part.
The last version held that with a gate that refuses input inside the open sketch while
the check runs. A Codex engineer is replacing the gate in stages on branch `gatefew1`.
Stage 2: **the editor opens only once the check has answered, the part stays on screen
until then, and whatever a person does meanwhile is done to the part.**

A first reviewer read stage 2 and found it **not clean** (review BR, three findings).
The architect ruled three laws on them (decision N-403), and a whole run of the app's
tests found two red tests besides (N-402). The engineer has handed back round 2. You
are the second reader: a session of your own, with nothing of the engineer's or the
first reviewer's context but what is written down. By the owner's rule (N-101) **a
review is clean when it confirms no loss of work and no wrong part or number**: here,
no edit written against unchecked edges, no input that lands in a mode the person was
not looking at, nothing typed or clicked that disappears, no request that leaves the
window stuck. You judge the branch, not the whole program (N-322): a fault that is the
same on `main` is listed apart, not held against it. Read it as someone who expects a
fourth neighbour of the three findings.

## Read first

1. The rules of the house, below this brief after the line `---`. All of them bind you.
2. `/Users/edwardtan/git/solid-new/AGENTS.md` ("Done means"; "Checking the running
   app").
3. In `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`: **N-382** (the measurement,
   the five laws, the stages), N-399 (stage 2 as it came back), **N-402** (the two red
   tests), **N-403** (the three findings and laws T, W and E), N-323 (the fault
   itself), N-373 and N-378 (the gate as it merged).
4. In `/Users/edwardtan/git/solid-new/docs/notes/`:
   - `2026-12-15/review-br-gatefew1-stage2-report.md`: the first read, with the steps
     of each finding. They are yours to replay.
   - `2026-12-15/gatefew1-stage2-round2-message.md`: what round 2 was asked.
   - `2026-12-16/gatefew1-stage2-round2-handback-codex.md`: what the engineer says it
     did. To be tested, not believed.
   - `2026-12-15/gatefew1-stage1-handback-codex.md` with `gatefew1-stage1-evidence/`
     (the documents: a small guide part and the by-hand stair part, where the wait is
     long enough to act in) and `gatefew1-stage2-handback-codex.md` with
     `gatefew1-stage2-evidence/`.

## Where

    /Users/edwardtan/git/solid-new/.worktrees/new/trialD     branch `gatefew1`, head `546a5611`
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-gatefew1/

Round 2 is `05aa8818..546a5611`, seven commits: four of tests put in red (`5e5528a4`,
`ac4800bb`, `24c1904d`, `2e321f60`), then `2b53adf7` (a test's helper: the cylinder's
support answer is delivered before Size clicks the rim), `7fe954fa` (**production**:
a pending projection is asked for again when a failed feature is left out of the
stock), `546a5611` (laws T, W and E, a source check, the changelog). 25 files, in
`app/` and `crates/viewport/`; nothing in the model, the engine or under `vendor/`:
check. The engineer's records:
`/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2/round2/` (`runs.tsv`,
`final.sh`, `out.py` with every take-out, `windows.log`, `final-sites.txt`).

You commit nothing and leave `git status --short` empty. Every cargo command and gate
script runs with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release; anything
longer than a minute is a task you can stop. Take nothing out in that tree: use a
private archive of the head with its own target folder (`git archive`), and
`git apply` for one change at a time.

## The laws of round 2 (N-403)

- **Law T.** A double click is two presses on the same thing with nothing changed
  between them. The first press after a change of mode, or on another thing than the
  last press took, is a first press. Every reader of a second tap asks one function;
  a source check knows every reader.
- **Law W.** The words of a wait ("Checking support edges for … Esc cancels") last as
  long as the wait, and no longer. A tool's start ends a request with the same
  sentence for every tool.
- **Law E.** One Escape ends one thing, the innermost: a menu, then a field's typed
  text or a question, then the request. No end of a request is silent, and a request
  that has ended opens nothing later.

## What to do, in this order

**1. Replay the first read's three findings** by its own steps, on hidden windows at
760, 1000 and 1320 points on the stair part: the click on a part that paired with a
click in the newly opened sketch as a double click; the waiting words that outlived or
did not match the wait, and the tools whose start said different things; the Escape
that ended two things at once or ended a request in silence. For each: what the bar
says, whole; what is selected; whether an editor opened; the saved file.

**2. The fault itself, and its new road.** Change the part upstream and ask for Edit
Sketch at once by each of the six ways (the toolbar, a double click on the row and on
the name, the sketch's menu, the feature's menu, a Hole's Edit points); make the first
edit; save; read the file: 22.5 mm, a diameter of 75, 3,600 mm³ on the guide part, 150
on the stair part. Then the road the engineer's own table found and repaired in
`replies.rs`: **a feature that fails upstream, then recovers** (the engineer used a
Fillet on every edge), with Edit Sketch asked before, during and after the recovery:
22.5 or -5? Take `7fe954fa` out and see -5 come back on a hidden window, not only in
the table. Go one step along that road: other features that can fail and recover (a
Chamfer, a Shell, a Hole off the part, a Cut that misses), a feature suppressed and
unsuppressed, Roll Back and forward, two failed features of which one recovers.
The engineer reports one thing it left: with a Fillet failing on one named edge, the
opening is right (22.5) but Release Reference answers "The edit changed more than this
sketch, and was not made", the file unchanged. Reproduce it; say what `main` does;
is anything lost or wrong, or is it a refusal that says so? Is it in the changelog?

**3. The two red tests of N-402** (`fields::tests::size::tools::poses::straight_offset_both_ways`
and `a_straight_offset_follows_either_tangent_rim`: 52 cases with no editor at the
first click). The engineer says the fault was the test's helper, which had no display
worker to answer, and changed the helper. Is that so? On a hidden window: a sketch on
a cylinder's rim, opened for editing, the first click in it: is the editor there, by
each way of opening? Are the 294 and 70 cases' expectations untouched
(`git diff 05aa8818 HEAD -- app/src/fields`)?

**4. Take the repairs out,** each alone: the engineer lists fourteen in its hand-back
(the tree's mode reset and identity; the genuine double swallowed; an extra reader of
a tap; the view's identity in the viewport and in the document; the waiting words in a
tool's receipt; selection before tool; the wait's prefix three ways; the joint Escape;
the projection asked again; the cylinder's delivery). See each fail on content, not on
a panic or a compile error. Then put one fault in that none of them is: your choice.

**5. Read the tables** (`app/src/editor_entry/tests/transition.rs`,
`app/src/editor_entry/tests.rs`, the viewport's `sketch/tests.rs` and
`parts/tests.rs`). T: 41 cells; W: 27; E: 10; entry orders: 276 of 300, 24 excluded
(Free or Rolled by Preview or Recovery). For each: are the lists the code's own
(`Tool::ALL`, `TOOLBAR_COMMANDS`, `End::ALL`) or the test's; is each exclusion a
combination that cannot happen, shown how; which expectations are sentences and
figures written by hand, and which are read back; which cells compare the whole bar
and which a part of it; ten of fourteen picker cases "start the picker directly
because a selected operand can submit a build": what does that hide? The tests supply
the tree's tap count and place the label's plate without a window: what of a real
window's order of events can they not show? The source check
`tests::sources::every_reader_of_a_tap_count_is_known`: what it reads, and two ways
past it. Law T asks for one function; there are two (`Press::second_on` in the app,
`Target::same` in the viewport, which cannot call the app): do they say the same
thing, and is there a third reader?

**6. One step to the side.** Yours to choose; these are where I would look.
- *Law T:* a third press (a triple click); a drag between two presses; a double click
  whose first press changes what is under the second (a row that appears, a list that
  scrolls, the toolbars that wrap to another row count at 760 when the mode changes);
  Shift or Cmd held on one of the two; a double click inside a text field (it must
  still select a word); on a dimension's label just after Finish and Edit again; on a
  toolbar button; on the view's background; two presses on the same row with a
  rename, an Undo or a rebuild's answer between them.
- *Law W:* every tool and every command that can start while a request waits (the
  engineer's table has four tools and fourteen pickers; ten of them not through the
  toolbar): the bar's whole text while waiting and after; at 483 points with a long
  sketch name; a second request while the first waits; Undo and Redo while it waits.
- *Law E:* three layers at once (a menu over a typed field over a request): three
  Escapes, one each; Escape in the Delete question; Escape exactly as the answer
  arrives; an answer after Escape (it must open nothing); Escape in Size or Value of
  a part's feature while a request waits.
- *While the request waits, the part is the part:* select another row, another sketch
  (a new request?), a face; change a field and press Return; Undo, Redo; Roll Back;
  hide a part; Fit, orbit, Save, Cmd-S; Edit Sketch pressed again. For each: the bar,
  whether the request ended and said so, whether the thing done was done.
- *Digits and keys across the opening:* typed before, across and after: where each
  goes, none lost, none in a field of the other mode.
- *Inside the open editor* nothing should have changed: the gate still refuses under
  Undo and Redo with its words.
- *What stage 3 will take up* is not held against this round, but say if you see it:
  the fourth read's findings 1 and 2 (in N-403), the test-only door `edit_sketch`.

**7. Runs** (command, exit, passed, failed, ignored, seconds for each):
- `cargo test --release --offline -p solid --no-run`, then
  `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid --bin solid -- editor_entry::`
- `cargo test --release --offline -p solid --bin solid -- edit_gate::` (about 15 minutes)
- `cargo test --release --offline -p solid -- fields::`
- `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid-viewport`
- by `tools/gate/demos.sh <those>`, the demos whose steps open a sketch for editing or
  double-click anything (find them; `git diff main...HEAD -- demos` should be empty).

**Not yours:** the app's whole crate (two hours here), the volumes and the whole demos
gate. They run on this head merged with `main` on another machine; the engineer ran
the modules that enter a sketch at this head (1,094 passed, 0 failed, 1 ignored).

## The report

Write `report.md` in your folder as you go, and make your last message the report in
full. **Its first line is "Clean by N-101" or "Not clean"**, and if not clean, the
class: an edit against unchecked edges, input in the wrong mode, input lost, a stuck
request, a false sentence, or another (decision N-284). Then: each replay with what
the window said and the figures read from the saved file; the new road with what each
feature did; the two red tests; each take-out with its failing line; the tables as you
read them; each step to the side with what you did and saw; findings numbered, with
the exact steps, the words on the window, the file, and whether `main` does the same;
each run; **every probe you did not run**; and the end state: the tree clean, every
hidden window you started ended with `quit` and seen gone, nothing of yours running.
Read every text of the window whole, with the remote client's `json=1` form (its
compact tree cuts a value at 40 characters), and say how you read them. Times come
from `date`. The owner has a window of the app open and other agents have hidden
ones: touch only what you started.
