# `refgone2`, round 9: brief for a fresh engineer (Opus), 2026-12-13

You take over the branch `refgone2` in the worktree
`/Users/edwardtan/git/solid-new/.worktrees/refgone2` (head `13c546de`, tree clean). You are
the third engineer on it and start without the others' context, on purpose: the eighth read
by its reviewer is not clean for the third time on one class of fault, and the project's
rule sends such work to someone new, briefed from the reviewer's report (decision N-103).
Report folder (yours to write in): `/private/tmp/claude-501/s/283008210176/scratchpad/refgone2-r9/`.

Solid is a 3D CAD application in Rust on Makepad. Read `AGENTS.md` in your worktree first.

## What the branch is

A Fillet or a Chamfer stores the edges it rounds as names. When the part under it changes,
a stored name can lose its edge (the edge is gone, has changed its ends, or has split into
pieces), and the row fails and says so. The branch repairs how that is told and mended:
selecting the row, the Edges editor (click an edge to add it or take it away; the button
Take Away Lost), the sentences of the status bar and the hint in the panel. Its history is
eight rounds and eight reads; you do not need it all. Read, in this order:

1. The reviewer's eighth report, whole:
   `/Users/edwardtan/git/solid-new/docs/notes/2026-12-13/review-al-refgone2-eighth-read.md`.
   Its scripts, probes and the parts its findings stand on are beside it in
   `review-al-8-evidence/` (parts are named `.solid.unchecked`: copy one into your report
   folder under a `.solid` name to open it). Its window transcripts are in
   `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-refgone2/read8/` (read
   only; `checks/`, `windows/`, and the drivers `switch.py`, `twins.py`, `armui.py`).
2. Decisions N-267, N-270 and N-275 in `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`
   (the shared checkout's copy is the current one). N-275 is the ruling this brief carries.
3. The code: `app/src/edge_edit.rs` (605 lines: `ClickAnswer`, `click_answer`,
   `edge_edit_click`, `TakeAway`, `take_away_lost_edge`), its tests under
   `app/src/edge_edit/tests/` (`promises.rs` is the generated table),
   `crates/model/src/document/finish_edges.rs` (the sentences: `status_lost`, `what_next`,
   `LostPick`), `crates/model/src/document.rs` near `saved_pick` (line 715), and
   `crates/engine/src/edge_match.rs` lines 225 to 262 (how a name that has split finds a
   piece: read it, do not change it).
4. The last engineer's two hand-backs, for what the table holds today:
   `docs/notes/2026-12-13/refgone2-handback-opus-11.md` and `-12.md`.

## What the eighth read found

No loss of saved work and no difference from the tagged program in 110 paired actions
(files, lit edges, counts, volumes). Four wrong hints are corrected. But:

1. **A click that says "Took away" leaves the edge rounded** (older than the branch: the
   same on the tag). A Fillet holds the name of a whole edge that has split, lost, beside
   the names of its pieces, lit. A click on a lit piece takes that piece's name out; the
   lost whole then finds the piece by elimination, and it stays lit. The receipt says "Took
   away … Fillet 1: 2 edges", Return rounds both: 73237.83 mm³ where the designer asked for
   73241.69. A second click on the same edge does take it out. Reached on the tag's own
   window with no edited file (`parts/tag-switch.solid`).
2. **A click that says "Put back" leaves the edge dark** (older too; the old receipt said
   "Added"). On `tag42`: add the left edge, take the upper and the lower piece away, click
   the upper. The stored whole comes back alone, split and lost; the clicked edge is not
   lit; Return fails. The decision resolves the names taken away together and in isolation
   from the set, so the whole "finds" the upper only by elimination against a name that is
   not coming back.
3. **A stored description loses its signs** (this branch's round 8): "− (owner removed) 12
   mm" is shown as "12 mm (owner removed)", "45 (owner removed) °" loses the degree sign.
   `saved_pick` filters each run between marks for a letter or a number.
4. The changelog's three counts of failing cells belong to an earlier table (like for like
   they are 1,464, 440 and 501).
5. The promises table checks a clause by a fragment: a false "the ONLY piece taken away"
   in 36 clauses passes every test.

## The ruling (N-275): a click is a statement about the edge clicked

Round 8 made one function decide a click (`click_answer`) and rendered the status's promise
from it. That holds. What it left out: **the decision is made on names, and nobody looks at
the edge afterwards.** Findings 1 and 2 are that one fault from both sides, and a table of
more states would find a third. So the law is enforced where the decision is made, and the
table asserts it on the drawing:

- **(a) A lit edge that is clicked is not lit afterwards** (unless the click is refused as
  the set's last edge, and says so). The decision takes out every stored pick that lights
  it, resolves the set that would be left with the resolver the drawing uses
  (`Mesh::stored_edges` on the whole kept set, as `relight_edge_edit` does), and while the
  edge would still be lit takes out the pick that lights it then: a lost pick that can only
  be that edge once its piece's name is gone goes with it. The answer carries what was
  taken, and the receipt says it: the edge, and each lost pick that went with it, and the
  count that is left.
- **(b) An unlit edge that is clicked and not refused is lit afterwards.** "Put back as it
  was stored" is chosen only when the set that would result, resolved whole, lights the
  clicked edge; otherwise the edge is added by its own name (or takes a lost pick's place,
  as today). An edit that takes an edge out and puts it back must still leave the saved
  file as it was wherever it does today: that is what "put back" is for.
- **(c) Whatever else changes is said.** If the resolved set differs from the one before in
  any edge other than the one clicked (a lost pick found again elsewhere, a found one
  lost), the receipt names each, read from the two resolved sets and not from the answer.
  And no promise in the status ("it stays as saved until Take Away Lost takes it out", "a
  click on … takes its place") is made of a pick that a promised click would change
  otherwise: the promise is rendered from the same decision, which now knows the effect.
- **The decision still decides alone.** The handler applies it and decides nothing; the
  status asks it. The hint follows the clicked edge only when the click left it lit (a
  "took away" that left the edge lit kept the hint on a wrong edge: the reviewer's 55 read
  as 35).
- Take Away Lost is not changed, nor `edge_match.rs`, nor anything under `vendor/`, nor
  the file format. If the law cannot be held without changing how a name finds its edge,
  stop and hand back with the case.

**The table.** `promises.rs` gains, for every state and every click it makes, assertions
read from the drawing and not from the answer: the clicked edge's light after the click;
every other edge whose light changed is named in the receipt; the panel's total is the sum
of the lit lengths by hand. And the kinds of state the reviewer lists as absent, made by
the same generator: the whole beside **both** of its pieces and beside all three, in every
order; an edge added that has nothing to do with the loss, then removals, then clicks on
pieces that are not lit while no pick is lost; a fourth piece; six losses with the split
one at each place. A state no click or model command can make is listed by name with the
reason, not constructed. The reviewer's `covercheck.diff` (24 faults on your starting
head) is the first rule-out: it must fail before your repair and pass after.

**Finding 3.** What is shown of a stored description is the stored text with the marks
taken out and nothing else changed (spaces closed up); "the edge saved with no
description" only when no letter and no number is left in the whole of it. Cells with a
sign, a unit and a symbol on each side of the mark ("− 12 mm", "45 °", "Ø10 ±"), on both
tools; the per-run filter put back fails them.

**Finding 5.** Each clause of the status is asserted whole, against a sentence the test
builds from the state with its own code (one piece or several, "the piece" or "a piece",
"it" or "them"), not by a fragment. The reviewer's `plural.diff` put in must fail.

**Finding 4.** The changelog's counts are the ones your final table gives, each with the
rule-out it belongs to.

## Done means

Each repair has a test that fails, on content, with the repair taken out; you show each by
a run. On the hidden window, on copies of the reviewer's parts: finding 1's sequence on
`tag-switch` both sides (one click on the lit 18 mm piece after one Take Away Lost: the
edge is dark, the receipt true, Return gives 73241.69 for the 35 mm piece alone and
73245.34 for the 18 alone) and on `coverboth` and `coverall`; finding 2's two sequences on
`tag42` (`zulu`, `zltu`) and the Chamfer's on `fresh-cham`: the clicked edge lit, the
volume by hand; finding 3's six parts. Beside each, the same sequence on the tagged
program (`/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.3/solid`, with
`solid-remote` beside it): what differs is what you repaired and nothing else. Every
sequence of the reviewer's that agreed with the tag before (its `differ.py`, 110 paired
actions) still agrees wherever the law does not ask for a difference, and you list where
it does.

Runs on the final head, four threads: the app's `edge_edit::`, `selection::`, `parts::`
and `tests::sources`; the model's `--lib`, `--test refgone`, `--test delete_table`,
`--test finish_edges`; `every_tracked_part_round_trips`; `tools/gate/volumes.sh` (39
bodies as recorded). Not the whole crates, not the demos: they run once on the tree that
holds this version's branches.

## Hand back

Your final message is the report (you cannot leave it as a file for the architect): at
most 400 words. The law: where it is enforced, in three lines. Findings 1 to 5, each with
its test, what fails with the repair out (counts), and the window's words and volumes.
The table: states, promises, the states listed as not makeable. Where the head now differs
from the tag. The runs with counts and real/user/sys seconds. Everything you did not run.
The head's hash, and that the tree is clean and nothing of yours is running.

## Rules that are not negotiable (nothing mechanical holds you to them: you are trusted to)

- **Edit files only in your worktree and in your report folder; tools (cargo, git, the app,
  the demo scripts) may write where they normally write.** Nothing is changed in the shared
  checkout (`/Users/edwardtan/git/solid-new` itself), in another worktree, or under
  `docs/notes/`.
- You commit on the branch `refgone2`, with the git identity that is configured. Never
  `main`. Never push; never rewrite history; never a bare `git stash`. Commits stay local.
  `git add <paths>`, never `git add -A`.
- **The application's binary has no `--help`: `solid --help`, a bare `solid`, or any flag it
  does not know opens a real window on the owner's screen.** Start the app only hidden, with
  private folders and a file path:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<report folder>/data SOLID_LOCK_DIR=<report folder>/locks ./target/release/solid --remote <a new path or a COPY of a file, in your report folder> > app.log 2>&1 &`
  It prints `[makepad-remote] pid=N`. Drive it with `./target/release/solid-remote N <command>`
  (`help` lists the commands) and **stop it only with `./target/release/solid-remote N quit`**,
  then confirm with pgrep that it has gone. Never `kill` or `pkill` anything. Never touch a
  `solid` process you did not start (the owner has a window of their own open). Never press
  Open, Import STEP, Save As, Export STL or Export STEP in a window; never Save a document
  with no path.
- No network requests, no installs, no external crates. Never type `patch` (in the owner's
  shell it is an alias that fetches from the network): use `git apply`, `git apply -R` or
  `/usr/bin/patch`. Nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`, `myip2`. In zsh, quote
  globs (`--include='*.rs'`).
- `../mp/makepad`, `../mp/relax` and `../solid` are read-only. No change under `vendor/`.
- Do not use any tool that looks at or drives the owner's screen, mouse or keyboard.
- Offline builds. **Your share of the machine is four threads: export `CARGO_BUILD_JOBS=4`
  and `RUST_TEST_THREADS=4` before every cargo command, the volume script included**
  (decision N-195). The machine is shared with four other workers: one heavy run at a time;
  narrow tests while you work; the listed runs once, on the final head. A long run is
  started so that you can stop it and is waited for; nothing of yours is left running when
  you end.
- A rule-out (putting a fault back to see a test fail) is never made in the tree a run is
  building from: use a private copy in your report folder with a target folder of its own
  (`git archive HEAD | tar -x -C <copy>`), or make it only when nothing is running and
  restore the tree before the next run (`git status --short` empty).
- A test waits for what it can observe and never sleeps; a test's temporary folder comes
  from `TempPlace` (AGENTS.md, "Checking the running app").
- UI code reaches geometry only through `engine`: no kernel type in `app`.
- Honest reporting: a failure is reported as a failure, a check you did not run as not run.
  Times come from `date`; every figure from a command's own output.
- This worktree builds against a copy of the earlier platform (the link `.worktrees/mp`):
  do not change the link, and do not merge `main` or the branch `port1` unless told to.
