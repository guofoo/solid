# `close1`, fourth round: a fresh engineer (decision N-172)

To a Claude engineer (Opus 5.5, high effort) who has written none of this and has not
seen its author's reasoning. You take over the branch `close1` at `38709520` in the
worktree /Users/edwardtan/git/solid-new/.worktrees/v015 . Its engineer is released; the
worktree is yours alone. You work only there and commit on `close1`. The architect
merges; you do not merge `main`.

## What this is

Solid is a 3D CAD application in Rust on Makepad (read
/Users/edwardtan/git/solid-new/AGENTS.md first: its rules bind you). In a sketch the
Line tool and the Path tool draw a chain of sides, and the chain is closed by a click on
its first corner or, in the Line tool, by Return or by a typed length that lands there.
`close1` decides what the **closing side** gets when it lies within 2 degrees of the
sketch's horizontal or vertical (the squaring band): a direction (Horizontal or
Vertical) or none, which corner moves to make that true, which typed length gives way so
that the sketch is not held twice over, and what the cue (the status line while the
pointer is over the first corner) and the receipt (the status after the close) say.
Three reviews have found faults at the edges of the rule, each time a new edge; two of
this round's are in the architect's rule and not in the code. You repair this round's
findings under a rule that is stated once more below.

## Read, in this order (about half an hour)

1. Decisions **N-157, N-160, N-164, N-168, N-169, N-170 and N-172** in
   /Users/edwardtan/git/solid-new/docs/DECISIONS.md (the copy on `main`: the branch's is
   older). **N-172 is the ruling you build**; where an earlier row disagrees with it,
   N-172 holds.
2. Review Z's three reports, in /Users/edwardtan/git/solid-new/docs/notes/2026-12-07/ :
   `review-z8-close1.md` (the findings you repair), then `review-z7-close1.md` and
   `review-z6-close1.md` (what was found before and must stay repaired).
3. The code, in your worktree: `app/src/sketch_tools/relations.rs` (`close_square`,
   `moved_alone`, `squared_last`, `reads_as_nothing`, `degrees_words`,
   `square_the_close`, `trade`, `CloseNote`, `CloseMade`), `app/src/sketch_tools/next.rs`
   and `app/src/sketch_ui.rs` (the cue; `click_closes_at`), and
   `app/src/sketch_tools/close_tests.rs` (three tables: 188 clicked cells, 18 on the
   window's path, 10 of the band; and a 236-cell table of the typed trade).
   `git log --oneline 56364670..38709520` is the branch.
4. The reviewer's probes, to take in as tests:
   /private/tmp/claude-501/s/283008210176/scratchpad/reviewZ/z6/hz8/app/src/sketch_tools/rz9_tests.rs
   (`rz9_held_hairs`, `rz9_rounding_edge`; its switches `RZ9_OUT` are the reviewer's).

## What to build (N-172)

1. **Square already by the distance alone.** In `close_square`, case (c) (the last
   corner cannot be moved alone): `Already` only where the last corner's distance from
   the closing axis through the first corner reads as nothing (`reads_as_nothing` of
   the distance); the alternative by the angle goes. Otherwise `Not`: no direction, no
   corner moves. Cases (a) and (b) stand as built. No decision of the band reads an
   angle any more.
2. **The words of a close left unsquared.** Return's receipt: the angle where it reads
   as more than nothing ("The closing side is 0.006 degrees off vertical and was not
   squared", as today), otherwise the distance ("The closing side is 0.008 mm off
   vertical and was not squared"). The cue of such a close: its direction's angle as
   today, except where that angle as shown reads as an axis's (0, 90, -90, 180, -180):
   there the distance ("Segment 1000 mm, 0.008 mm off vertical, 4 corners. A click here
   closes the outline"). One function makes the words for the cue and the receipt.
3. **F2.** The Path tool's cue says "A click here closes the path" only where its click
   closes one (three corners). With two corners the cue is word for word what
   `3f7afaa3` showed (`git show 3f7afaa3:app/src/sketch_ui.rs`, and `next.rs`).
4. **Cells.** The last corner held a hair off, 0.0003 mm and 0.008 mm, on a side of
   40 mm and on a side of 1000 mm: held by a fixed point, by a fixed line, in a D (one
   arc and its closing line), with an arc as the last side, on an axis with the start
   free, and from the origin; by a click and by Return. Each asserts on the saved
   document: the corners, the relations, the cue word for word, the receipt.
5. **One check over every cell** of the clicked table and the typed-trade table, made
   from the saved document: every corner against where it was drawn. A move that reads
   as more than nothing is allowed only to the last corner where the receipt says it,
   or to a corner that follows a typed length the receipt names. And: wherever the cue
   named an axis, the saved closing side reads on that axis, and the document holds its
   direction or the receipt says it is already held. And: no cue and no receipt
   contains a difference that reads as nothing ("0 degrees", "0 mm").
6. **The limit N-172 (3) accepts** (a last corner tied to a fixed line that slants to
   the closing axis, the first corner unable to move, a hair that reads as nothing: the
   corner slides along its line by the hair over the sine of the slant): one cell that
   records what happens at 30 degrees and at 5 degrees, by the saved document. Not
   repaired; said in the changelog.
7. **The changelog** (`CHANGELOG.md`, the `close1` section), as a commit of its own:
   (1) as the rule; 1000, 500, 1000.001 beside 20, 10, 20.001 as closes left unsquared
   and said; the limit of 6; no "taken up by the length the receipt names" where no
   length is named; "the Path, by its click on the first corner of three or more".
   Every quoted sentence and number in the section is one you ran.

If any of 1 to 6 cannot be built as stated, or the rule leaves a case of yours without
an answer, **stop and ask me in one line before building**: the last round was lost to a
question that came too late.

## Done means

- Each of 1, 2 and 3 **taken out** fails cells: you show the counts (the rule put back
  as at `5de03919`; the cue's distance words out; `click_closes_at` back to two
  corners).
- No test lost by name against `38709520` (list the names added); no expectation
  changed without N-172 requiring it (list each old and new value).
- On the hidden window, by your own steps: F2 (the cue and the click, two corners and
  three); the D by Return; the rectangle typed 20, 10, 20.001 and 1000, 500, 1000.001.
  F1 needs a held corner off the grid: craft the document as the reviewer's probe does,
  or say it was not run on the window.
- On the final head: the app's whole crate (`cargo test --release --offline -p solid`),
  every demo (`tools/gate/demos.sh`: 34), the model's two file tests
  (`-p solid-model --test sketch_file_roundtrip --test opens_as_main`).

## Order

Code and cells first. **Tell me the head's hash in one line the moment the code is
settled and committed** (the reviewer reads beside your runs), then the changelog
commit's hash, then the rule-outs, the window runs and the whole runs.

## Rules that are not negotiable

- Your worktree only. Nothing is changed in the shared checkout
  (/Users/edwardtan/git/solid-new itself) or under `docs/notes/`. Never bare
  `git stash`; never rewrite history; commits stay local.
- The app is started by hand only as `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours>
  SOLID_LOCK_DIR=<yours> ./target/release/solid --remote <a new path or a COPY of a
  file, in your scratch folder> > app.log 2>&1 &` and stopped with
  `./target/release/solid-remote N quit` (pgrep that it has gone). **The binary has no
  `--help`: `solid --help`, a bare `solid` or any unknown flag opens a real window on
  the owner's screen. Never start it in any other form.** Never kill, pkill or stop by
  a task's stop a running app; never touch a `solid` process you did not start. Never
  press Open, Import STEP, Save As, Export STL or Export STEP in a window; never Save a
  document with no path.
- **Never type `patch`** (in this shell it fetches from the network): `git apply`,
  `git apply -R` or `/usr/bin/patch`. Nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`,
  `myip2`. No network requests, no installs, no external crates.
- `../mp/makepad`, `../mp/relax` and `../solid` are read-only. No change under
  `vendor/`.
- Offline builds, `CARGO_BUILD_JOBS=6`. The machine is shared with four other workers
  and is slow (load about 115 on 18 cores): one heavy run at a time; the app's whole
  crate takes over an hour today, so run the close tests alone while you work
  (`cargo test --release --offline -p solid close`) and the whole crate once, on the
  final head.
- A test waits for what it can observe and never sleeps; a test's temporary folder
  comes from `TempPlace` (AGENTS.md, "Checking the running app").
- If the permission check refuses a command, do not work round it: list the probe as
  not run and say what was refused.
- If I say "stand still", finish the command you are in and start no build, test or
  app until "go on".
- Private copies, logs and pictures go in
  /private/tmp/claude-501/s/283008210176/scratchpad/close1-r4/ . Times from `date`.
  Every figure you report comes from a command's own output.

## Hand back

At most 250 words, **Can this be merged** first (yes, or what stands against it); the
commits; F1 and F1b by the reviewer's own steps now (cue, receipt, saved corners, word
for word); F2; the rounding edge of F3; each rule out with its failing cells; the
expectations changed; the runs with counts; what you did not run; what is open.
