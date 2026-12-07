# Review AF, sixth read: `sketch9` at `9c843b31` (the round of `sketch9c`, and the merge of `main`)

To reviewer AF (`a5d80eb556306b0e9`), who read this branch five times and wrote none of
it. Your worktree `.worktrees/v017` is detached at `9c843b31`. The delta is
`d491db9b..9c843b31`: four commits by a fresh engineer (`cdbb0568`, `d3ae0746`,
`e0daef0a`, `ff2e39d6`; `git diff d491db9b ff2e39d6` is 14 files) and the merge of
`main`, which now holds `exact2a` (the sketch is solved to the floor and settled;
decisions N-117, N-119, N-132).

Read: decisions **N-149** and **N-150** at the end of
/Users/edwardtan/git/solid-new/docs/DECISIONS.md (the claim); in
/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/ : `sketch9c-brief.md` (with the
engineer's first word and the ruling at its end) and `sketch9c-handback.md`.

## Asked, in this order

1. **Your fifth read's E1a, E1b, E2 and E3 by your own steps**, on the hidden window, on
   this head: each status and cue word for word, and the saved file.
2. **The state said whole (N-149, 1 and 2).** A click with the field blank whose pointer
   has not left the reach of the last click makes nothing and says so; the cue there says
   what a click does and draws no segment. Hunt for a way to be in that state without the
   words, or out of it with them: the view panned, zoomed or turned between the click and
   the next (the reach is 8 px: what is "has not left" then); the window resized; the
   pointer leaving the window and coming back; Undo of the last corner (where is the last
   click then); Escape; another tool and back; a typed size (nothing changes: N-147 and
   N-148 stand, the double click's second click still ends the chain); the first click of
   a chain; a click that closed an outline.
3. **The words.** "N corners. A click here places nothing: move the pointer to the next
   corner": true on the last corner and where the pointer has not left the last click,
   and for every count (1 corner; many). The three demos' changed expectations
   (`demos/v0.3.sh`, `v0.7.sh`, `v0.8.sh`): what the old line was, why it is gone, that
   the new one is true there.
4. **(a), (b) and Alt (N-150).** The cue on a middle corner and on the first corner with
   two corners says the refusal's words and draws no segment; a free click under Alt that
   has not left the last click makes nothing. Beside them: the first corner with three
   or more (it closes: the cue says so); a middle corner under Alt; a corner of another
   chain or of a finished outline.
5. **One function decides the snap** (`crates/viewport/src/view/sketch.rs`:
   `sketch_hit_among`, `pointer_hit`, `sketch_pointer_hit`). Is there any place left that
   decides what a pointer snaps to without it? Can the cue name a tie that the click then
   does not make, or the click make one the cue did not name: with a size typed (the view
   is given no snap points, and the window asks with another list: which list, and is it
   the list a blank click gets); with a point being dragged (the rule skips the dragged
   point by its index in the list it was given: with another list that index is another
   point: can that be reached); straight after a click, before any move; in a
   perspective view. The crate's own tests on this head (the engineer ran them before
   the merge only).
6. **The table of 135 cells** (`app/src/sketch_tools/stay_tests.rs`): made from the
   lists that define the state (field, pointer place, act), through the real click path;
   does its oracle read only the lists, or the code under test? Each piece out in a
   private copy, counted by you beside the engineer's (near 9, cue 12, leave 135, words
   6; "anew": E2 and the Alt tie; "corners": (a) and (b)). **"leave" out fails every
   cell**: say what that means (every cell passes through it, or the table's own steps
   rest on it), and whether a narrower fault in it would be seen.
7. **The merge of `main`: the solver changed under every earlier round.** Replay, on
   this head, the worst of each of your earlier reads (the typed angle's cue; a click
   with a size typed; the double click; Escape with a text in the field; the redundant
   direction of N-145 with the engineer's counter-case), each in a line; the designer's
   profile (49008.845 mm3).
8. **The channel's closing cost, like for like.** The engineer measured 24.4 s of CPU
   closing the channel sketch on this head and did not build `main`. Measure it by one
   probe of yours on `main` as it is now (`1a6a9598`: a private copy, `git archive`, its
   own target) and on this head: CPU, not the clock; and say where it is spent: on the
   window's thread (does the window answer a `grab` or a status read while it runs?) or
   on a worker. The frozen v0.34.1 build beside them if it is cheap.
9. **Runs** (one at a time, in the foreground of your own turn, each written whole to a
   log with the commit at its top; three other workers share the machine): the new table
   and the tables of the earlier rounds; the viewport's crate; the model's `opens_as_main`
   and `sketch_file_roundtrip`. The engineer ran the app's whole crate (1006 passed) and
   34 demos on this head: rely on them unless a finding needs otherwise, and say so.

## Rules, as before

The app only as `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours>
<binary> --remote <a copy or a new path in your scratch folder>`, stopped with
`solid-remote N quit`; the binary has no `--help` and any other form opens a real window;
never kill or pkill an app, never touch one you did not start; never Open, Import STEP,
Save As or an Export in a window; never Save a pathless document. Never type `patch`
(`git apply` / `git apply -R`), nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`. No network,
no installs. Nothing changed in the shared checkout or under `docs/notes/`; your
worktree's `git status --short` empty at the end. Offline builds with
`CARGO_BUILD_JOBS=6`. A command the permission check refuses is not worked round: list it
as not run. "Stand still" and "go on" as before. Times from `date`; every figure from a
command's own output; every probe you did not run listed.

## Hand back

About seventy-five minutes. The report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAF/review-af-sketch9-6.md (parts
beside it in `parts6/`). Your final message, at most 300 words, leads with **Clean** or
**Not clean**; then E1 to E3 in a line each; the state's hunt; (a), (b), Alt; whether one
function decides; the table's counts and its oracle; the replays after the merge; the
channel's three figures and the thread; findings worst first with steps and files; the
runs; what you did not run.
