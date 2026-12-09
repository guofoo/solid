# Notes of 2026-12-07

The work goes on from `docs/notes/2026-12-06/README.md` (its last state section is 23:25;
its list of the known problems that no branch writes into the changelog, and the order
to the tag `v0.34.2`, stand). Briefs written on the 6th stay in that folder; what comes
in after midnight is kept here.

## State at 00:16: review Z of `solver1` is in: the code holds, one figure does not

- **Review Z** (`review-z4-solver1.md`; `solver1` at `baafda31`; the reviewer was cut
  once by a server error, HTTP 529, at 23:25 and resumed; no run was cut): the take is
  the same edit (13 things on four closes: Undo, Redo, the names, the next ids, the
  selection, the receipt, the revision; the window's words; the saved bytes); the tables
  139 of 139; the count tests fail with the take out; a copy whose relations differ by
  one fails 30 tests. Its runs, which the engineer had not made: the app's whole crate
  1018 passed, every demo 34, `opens_as_main` 3, `sketch_file_roundtrip` 7.
- **Not clean for the changelog's figure**: the piece gives the test's CPU (20.4 to 13.6
  s) and "about 6 s" an edit; on the window by review AF's probe the close is 41.6 s of
  process CPU on `main` and 28.7 s on the head (25 s and 16.2 s on the clock). Two
  smaller: `Document::take_sketch_edit` is public and unguarded (no caller can misuse it
  today; a stale copy given to it in a private test lost an edit and made another
  sketch refuse its next one); every trial's copy is held until the take.
- **Back to the solver's engineer at 00:17**, same branch: the window's figures in the
  changelog; a guard on the take (a copy not cut from this document as it stands is
  refused and the close solves again), with tests; two copies kept if it is a few lines.
  Then the reviewer's delta, the merge, and `close1`.
- **Running, five places:** `solver1`'s repair (engineer `aab6fa6ab45807002`);
  `sketch10` (last commit 23:47); `status1` (N-159's repairs, last commit 23:30);
  `refgone` (N-158; its runs); `smalls1`.
- **Waiting for a place:** reviewer Z's delta of `solver1`, then `close1`; reviewer AG's
  delta of `refgone`, then `redraw1`; reviewer AI's delta of `status1`; a review of
  `sketch10`. Decisions run to N-159.

## State at 00:52: `sketch10` handed back and is in review AF's eighth read

- **`sketch10`** (`sketch10-handback.md`, with my reading): "Yes" at `db7ff239`; rulings
  2 to 5 of N-157 built as ruled, each with a test that fails with it out (the squared
  click: 96 cells on the saved file, 46 fail); the app's whole crate 1025, every demo
  34, the file tests 3 and 7. New with it: a near-square click that lands on a point, a
  line, the origin or an edge is not squared. Left: a close within 2 degrees is still
  squared after the fact (finding 3 again, at the close).
- **Review AF**, eighth read, started 00:52 at that head (`review-af-brief-8.md`;
  reviewer `a5d80eb556306b0e9`, `.worktrees/v017`): the designer's steps before and
  after; which path the tables drive (the squared decision is made in two places); the
  cue's memory read stale at a click; a Return typed into another field while a chain
  is open; the designer's finding 4 exactly, which the engineer did not replay; the
  size of what is left at the close.
- **`close1`'s brief gained ruling 1b** (`docs/notes/2026-12-06/close1-brief.md`): a
  clicked close that is squared moves the last corner alone, before the relations are
  added, to where the closing axis through the first corner meets the side before it.
- **Running, five places:** review AF of `sketch10`; `solver1`'s repair of review Z's
  three items; `status1` (N-159); `refgone` (N-158); `smalls1`.
- **Waiting for a place:** reviewer Z's delta of `solver1`, then `close1`; reviewer AG's
  delta of `refgone`, then `redraw1`; reviewer AI's delta of `status1`.

## State at 01:10: review AF's eighth read of `sketch10` is not clean; N-160

- **Review AF, eighth read** (`review-af-sketch10-8.md`, parts in `review-af-8-parts/`,
  at `db7ff239`): the designer's four findings are repaired on the window (the fourth
  replayed exactly on the designer's channel), the tables drive the window's handler, no
  stale cue memory, Return does a rename field's own work. **Not clean for F1** (on
  `main` too): a near-square click that lands on an axis: the cue says horizontal and
  "goes on the Horizontal axis", the preview draws (5,1) to (35,1), the chain shows
  (5,1) to (35,0), the file holds (5,0) to (35,0); the changelog now says "that corner
  does not move". F4: each of the five conditions after the squaring can be dropped with
  146 of 146 green. Smaller: F2 a 0 mm line where the last corner is on the origin; F3
  two ends made Coincident leave the outline open; F5 a size typed 2 mm below went at
  -87.18 degrees; F6 a double click that joins begins a new chain.
- **Decision N-160**: one answer for a click (the cue's words, its preview, the stored
  corner, the file) and the start never moves, held by a table generated over what the
  pointer lands on by segment by start by axis, each of the handler's conditions failing
  a cell when dropped. Where squaring and a hold disagree, the nearer decides for
  something long and a point holds (a preference: the engineer checks it against the
  code first). No click makes a line of no length. Back with the same engineer on the
  same branch at 01:07; then reviewer AF reads the delta (a ninth read; this is the
  first round on this class for `sketch10`).
- **Measured for `close1`**: a close within 2 degrees moves a corner by up to L tan 2
  degrees (1.0 mm on the last corner with the start at the origin; 0.5 mm at each end
  when both are free). Ruling 1b of `close1`'s brief stands.
- **Not run by the reviewer**: an edge of the part as the landing, a zoomed or turned
  view, Return in the Value, Hole and rename fields beyond Name, the four other tools on
  the window. The table of N-160 covers the edge; the fields go to the ninth read.
- **Running, five places:** `sketch10` (N-160); `solver1`'s repair (changelog figure
  committed 00:21, `d7dd3ad2`; the guard and its runs); `status1` (N-159, last commit
  00:50, the app's crate running); `refgone` (N-158, its runs); `smalls1` (changelog
  committed 00:39, `deba9d7f`; its runs).
- **Waiting for a place:** reviewer Z's delta of `solver1`, then `close1`; reviewer AG's
  delta of `refgone`, then `redraw1` or its cut; reviewer AI's delta of `status1`; a
  fresh reviewer for `smalls1`; reviewer AF's ninth read. Decisions run to N-160.

## State at 02:38: two repairs back and each in its reviewer's delta

- **`solver1`** (`solver1-handback-2.md`): review Z's three items repaired at `d7dd3ad2`
  (the window's figures in the changelog; `take_sketch_edit` refuses a copy not cut from
  the document as it stands and returns false; two trial copies held). The model's crate
  825, the app's 1018, the sketch tables 139; demos not rerun. **Reviewer Z's delta**
  started 02:13 (`.worktrees/reviewB`): is the quick way still taken on the window, the
  guard out and back, the two copies, all 34 demos.
- **`sketch10`** (`sketch10-handback-2.md`): N-160 built at `1ce2d7a4` with "the
  nearer": one function (`land_click`) answers for the cue and the click; a 180-cell
  table; F2 and F5 repaired; F3 (needs a model operation that merges two points) and F6
  listed as known. The app's crate, 34 demos, the file tests 3 and 7. **Review AF's
  ninth read** started 02:37 (`review-af-brief-9.md`, `.worktrees/v017`).
- **Running, five places:** reviewer Z (`solver1`); reviewer AF (`sketch10`); `status1`
  (N-159; last commit 00:50, the app's crate running); `refgone` (N-158; no commit since
  22:37, its model tests running); `smalls1` (last commit 01:48, runs). The load is
  about 36 on 18 cores: every run is slow.
- **Waiting for a place:** `close1` (after `solver1` merges; brief with ruling 1b);
  reviewer AG's delta of `refgone`, then `redraw1` or its cut; reviewer AI's delta of
  `status1`; a fresh reviewer for `smalls1`.

## State at 02:38 by the clock: `solver1` is merged; `close1` started

- **A correction of times above**: the two sections before this one give times a few
  minutes ahead of the clock (I wrote them before running `date`). By the clock:
  `solver1`'s hand-back was in hand at 02:09 and reviewer Z's delta started about 02:10;
  `sketch10`'s hand-back was in hand at 02:30 and review AF's ninth read started about
  02:32; the state headed 02:38 was written at about 02:33.
- **Review Z's delta of `solver1` is clean** (`review-z5-solver1.md`, at `d7dd3ad2`): the
  quick way is taken on the hidden window (30.3 / 30.8 / 30.5 s of process CPU, 15.2 /
  14.7 / 15.3 s on the clock, against `main`'s 41 s and 25 s); with the guard out three
  of the model's four tests fail and the fourth takes a current copy; the reviewer's
  stale copy of the last read is refused with bytes, revision and undo stack unchanged,
  as are a copy of a copy, a copy cut before an Undo and its Redo, and another
  document's; across 2526 logged closes no take that `baafda31` made is lost; the four
  closes are the same on every observation; sketch tables 139, file tests 3 and 7, the
  guard's 4, demos 34. One small finding, a comment: `take_sketch_edit` does not say it
  takes one edit of sketch `id` only (a copy that edited another sketch returns true and
  moves the id counters with no undo step). Not run: the engineer's own 20.4 / 13.6 s
  test, the heavy close's Undo on the window, a per-thread split.
- **Merged at 02:37: `82fe5eba`.** The merged tree differs from the reviewed head only
  under `docs/`; on it `opens_as_main` 3, `sketch_file_roundtrip` 7, `take_sketch_edit`
  4 (`premerge-solver1.out` in the scratchpad). `main` now holds `step2`,
  `refreshflake2`, `exact2a`, `sketch9`, `sketch9d`, `step3`, `solver1`.
- **`close1` started at 02:38** with the solver's engineer (`aab6fa6ab45807002`,
  `.worktrees/v015`, a new branch `close1` from `main` at `82fe5eba`): the brief of the
  6th with ruling 1b; review Z's comment finding as a commit of its own; out of
  `sketch10`'s files until that branch is on `main` (ruling 1b's cue words wait for it).
- **Trial merges against the new `main`**: `sketch10`, `status1`, `refgone` clean;
  `smalls1` conflicts in the changelog only (mine to resolve at its merge).
- **Running, five places:** review AF's ninth read of `sketch10`; `close1`; `status1`
  (N-159); `refgone` (N-158); `smalls1`.
- **Waiting for a place:** reviewer AG's delta of `refgone`, then `redraw1` or its cut;
  reviewer AI's delta of `status1`; a fresh reviewer for `smalls1`; a review of `close1`.

## State at 02:45 by the clock: `smalls1` handed back "No" and is with a fresh reviewer

- **`smalls1`** (`smalls1-handback.md`, with my reading): head `66a1b622`. Nine items
  built, each with a table or a test that fails with its repair out (7, 8, 2 with 9, 1,
  4, 3a, 3b, 5, 10a, 10c); item 6 not built (the Mirror's place is on purpose, N-050),
  item 11 not reproduced, 10b left in `relations.rs`, 3c reported. **No whole pass of
  the app's crate on the final head**: the one whole run was stopped at 1019 ok and 10
  failed under the load; the ten were repaired and pass alone; three of `status1`'s
  `health_table` tests never finished. The engine gains two kinds of failure and the
  questions `is_lost_reference` and `is_size` (read by me: the seam's to say).
- **Review AJ** (a fresh Claude reviewer, `a7c41ab825f104213`, `.worktrees/reviewA` at
  `66a1b622`, brief `review-aj-brief.md`) started at 02:45: the whole run of the app's
  crate first, the ten "fixed" tests, each repair out, each item on the hidden window
  before and after, one step to the side of each, the fourteen demos the engineer did
  not run.
- **After it**: when `status1` is reviewed and merged, `smalls1` merges `main`, its
  engineer runs the app's crate on that head and the reviewer reads the delta.
- **Running, five places:** review AF's ninth read of `sketch10`; `close1`; review AJ
  of `smalls1`; `status1` (N-159); `refgone` (N-158).
- **Waiting for a place:** reviewer AG's delta of `refgone`, then `redraw1` or its cut;
  reviewer AI's delta of `status1`; a review of `close1`.

## State at 02:51 by the clock: review AF's ninth read is not clean, for the Centreline; N-161

- **Review AF, ninth read** (`review-af-sketch10-9.md`, parts in `review-af-9-parts/`,
  at `1ce2d7a4`): the Line's and the Path's repair held every probe (F1 one answer in
  the cue, the preview, the chain and the file; at the opening zoom the level side has 5
  pixel rows and the axis 3; the same against a sketch line and a part's edge; no stale
  answer; each condition out fails 7, 9, 6, 36, 41, 22 cells and 1 test; no test lost,
  1029 against 1025 with four added; one answer at 4x in, 4x out and in a turned view;
  Return in a dimension's Value field does its own work). **Not clean for G1**, on
  `main` too: a Centreline clicked near-square onto an axis moves its start 1 mm and
  makes 30 mm where the cue said 30.017. G2 (remote only): a mouse event carrying Alt
  with no key event stores by the event, not the cue. G3: a typed size is stored to six
  decimals (older; the solver's list). Not run: an edge at a slant, the Hole's fields
  with a chain open (not reachable), the Arc's ends near-square, Undo as a stale-answer
  probe, the whole crate and the demos (the engineer's relied on).
- **Decision N-161**: N-160's one answer is for every tool that can give a straight
  segment a direction when it is added; the list of tools is made from the code and is
  a list of the table; back on the same branch with the same engineer at 02:51 (the second
  round on this class; a third goes to a fresh engineer). Rejected: merging now and
  repairing the Centreline after.
- **Running, five places:** `sketch10` (N-161); `close1`; review AJ of `smalls1`;
  `status1` (N-159); `refgone` (N-158).
- **Waiting for a place:** reviewer AF's tenth read; reviewer AG's delta of `refgone`,
  then `redraw1` or its cut; reviewer AI's delta of `status1`; a review of `close1`.
  Decisions run to N-161.

## 02:53 by the clock: `sketch10`'s engineer stopped on N-161 as asked; one arm of `relations.rs` is given to it

- The engineer stopped before building (head still `1ce2d7a4`): the Centreline's and
  the Slot's direction is added in `relations.rs`, in `relations()`, the arm
  `Effect::Centreline(a, b) | Effect::Slot(a, b, _)` (lines 353 to 364 on `main`),
  which gives a direction to any ends within two degrees unless the second click was
  free. Without a change there, only "squaring always wins" could be built for those
  two tools.
- **Ruled**: that arm, and the test near line 752 where it speaks of those two tools,
  are `sketch10`'s to change; nothing else in the file, no reformatting; `main` merged
  in first. The arm decides as the Line's does (lines 428 to 434: "the direction its
  cue showed", `made`, N-144) where the two tools record that, otherwise by exact ends;
  either way a typed Centreline or Slot keeps the relation it has on `main` (an end
  typed at 90 degrees is not exactly plumb), as rows of the table. The list of tools
  now reads: the Line, the Path's straight stage, the Centreline, the Slot.
- **`close1`'s engineer told** (queued to its next round): keep out of that arm and that
  test, do not reformat the file, and say first if ruling 1 or 1b needs `square`,
  `square_within` or `direction` changed.

## State at 04:17 by the clock: `refgone` handed back "Yes" and is in review AG's second read

- **`refgone`** (`refgone-handback-3.md`, with my reading): head `c551a069`, N-151 and
  N-158 built. The bracket at 60 builds every row at 106177.726 by a hand figure; F1
  (both routes), F2 and case 1 still refused; counts 804 found / 6 refused while an
  edge stands / 21 rightly gone (N-151: 798 / 6 / 23); 28 link cells re-recorded in
  their fourth decimal (laid to `step3`'s kernel). Runs: `refgone` 18, the model 843
  (also with `SOLID_SKETCH_COMPARE=1`), the engine 457, the app 1015, volumes 39, demos
  34. The engineer's own side finding: the file stores Sketch 4 2 mm lower than the
  build solves it.
- **Review AG's second read** started at 04:17 (`review-ag-brief-2.md`, reviewer
  `addda5ce6282f97bb`, `.worktrees/audit` at `c551a069`): N-158's three conditions each
  broken alone; the price on the window (100 mm where 68 was picked; a sketch point
  that moves 16 mm with no word); the stored pose of Sketch 4; the re-recorded cells.
- The head holds `main` as of 22:01 on the 6th, without `solver1`. A trial merge is
  clean; the two meet only in the model's `document.rs`, in different places. At the
  merge I run the model's `refgone`, `delete_table`, `take_sketch_edit` and the two
  file tests on the merged tree.
- **Running, five places:** review AG (`refgone`); review AJ (`smalls1`); `sketch10`
  (N-161, with one arm of `relations.rs`); `close1`; `status1` (N-159).
- **Waiting for a place:** reviewer AF's tenth read of `sketch10`; reviewer AI's delta
  of `status1`; a review of `close1`; `redraw1` (N-155) or its cut, decided when
  `refgone` is in.

## State at 04:25 by the clock: `sketch10`'s N-161 repair is in review AF's tenth read

- **`sketch10`** (`sketch10-handback-3.md`, with my reading): head `e2b68396`, `main`
  merged in. The Centreline and the Slot take the direction their cue showed, recorded
  with the click (the first of the two ways); G1 saves (1,60)-(0,90) with no Vertical;
  the table is 1440 cells (8 tools x 180), the tools by an exhaustive match; G2 fixed in
  one line. The app's crate 1027 + 7, 34 demos, the file tests 3 and 7.
- **Review AF's tenth read** started at 04:25 (`review-af-brief-10.md`, `.worktrees/v017`
  at `e2b68396`): the arm's fallback where there is no record; the Slot whole; the
  table's lists; the Arc's ends.
- **Running, five places:** review AF (`sketch10`); review AG (`refgone`); review AJ
  (`smalls1`); `close1` (commits to 03:01; its runs); `status1` (N-159; its last runs).
- **Waiting for a place:** reviewer AI's delta of `status1`; a review of `close1`;
  `redraw1` or its cut.

## State at 04:56 by the clock: `sketch10` is merged

- **Review AF's tenth read is clean** (`review-af-sketch10-10.md`, at `e2b68396`): G1
  saves (1,60)-(0,90) with no Vertical and its twin (31,60)-(31,90) with one; the cue,
  the preview and the file agree in all 13 Centreline and Slot rows, where `main` moves
  the start in 8; the arm's fallback not reached by any of seven paths; the Slot whole
  (lines parallel, four tangents, centres stay, also at 1.9 degrees; the typed width as
  cued); pieces out fail 240, 26, 26 cells as claimed and 214 for the cue's words (the
  engineer counted 110); the arm put back fails 26; G2 both ways; no test lost (1038);
  F1, F2, F5 hold; the changelog true. Runs: the sketch tools 155, the table of 1440
  cells, the file tests 3 and 7; the engineer's whole crate and 34 demos relied on.
- **Two small things it lists, neither a fault on the window; after the tag, with the
  next sketch piece:** *L1* (latent): `restore_draft` keeps of `made` only what has a
  segment, and a Slot has none, so a Slot whose commit is refused wholly loses its
  record and its next add takes the fallback (both centres moved to y 0.5 in a unit
  probe); the only refusals that lead there are exhausted ids and a failed insert, not
  reached on the window. *T1*: the assertion that the tools given a direction are those
  the click squares passes with the Slot taken out of `squares_clicks` (120 cells fail,
  the assertion alone does not): it fails alone only when every cell passes. Not run:
  a window path to L1, a deferred click, the part's edge for these two tools, zoomed
  views on this head.
- **Merged at 04:56: `dce2db5a`.** The merged tree is the reviewed head but for
  `docs/`; on it `opens_as_main` 3 and `sketch_file_roundtrip` 7
  (`premerge-sketch10.out`). `main` now holds `step2`, `refreshflake2`, `exact2a`,
  `sketch9`, `sketch9d`, `step3`, `solver1`, `sketch10`.
- **`close1`'s engineer told** (queued): merge `main`, then ruling 1b's cue words; the
  closing click's cue says the move of the last corner, and `sketch10`'s table gains
  the closing click as a row; the known problem "a close within 2 degrees is still
  squared when the chain is added" comes out when 1b is built.
- **Running, four places:** review AG (`refgone`); review AJ (`smalls1`); `close1`;
  `status1` (N-159). The fifth place is left empty on purpose for now: the load is
  about 45 on 18 cores and what could take it (`redraw1`) waits for `refgone`'s merge.
- **Still out for the tag:** `status1` then `smalls1`; `refgone`; `close1`.

## State at 05:08 by the clock: review AG's second read of `refgone` not clean (N-162); `status1` back and in review AI's second read (N-163)

- **Review AG, second read** (`review-ag-refgone-2.md`, parts in `review-ag-2-parts/`,
  at `c551a069`): F1, F2, F3 repaired on the window and in tests (N-151 out: 3 and 5
  tests fail); N-158's three conditions each broken alone refused against a hand
  figure; a piece between two cuts that both stay remains that piece; the bracket at 60
  (106177.726), 70 (116177.726) and back at 50 (96115.921), Undo, Redo and a reopened
  file the same; 95 of 96 cells the same with N-158 out; Sketch 4's stored pose lags its
  reference and misleads no one; counts 804 / 6 / 21. **Not clean:** *G1*: a block
  shortened past a hole: the Fillet stored on the left piece rounds the 44 mm that is
  left, where the unpicked piece stood, with no word (`main`: "is gone"); *G2*: on the
  bracket a hole drawn from the end of the projected corner lands 16 mm away, no word;
  *G3*: the changelog's "Not on a piece that was not picked" is false. Not run: P2 to P4
  on the window (tests only); G1's drag was made in the file and built on both windows.
- **Decision N-162**: the build's answer stands (by the names G1 is the hole deleted);
  the silence does not, and N-158 was wrong to leave it: a reference stored as a piece
  and found as the whole edge says so on its row, in the Edges panel, and through the
  rows' notices in the status. Sized first by the engineer: built on this branch if the
  engine's answer can carry it by a path that exists; otherwise the changelog and the
  known list made true now and the notice a piece after the tag. Sent to `refgone`'s
  engineer at 05:08 (merge `main` first).
- **`status1`** (`status1-handback-3.md`): N-159 built at `c5cd124c`; the cause of the
  late notices found (the status waited for every pending build, +67.7 s; the counts
  were on the tree at +3.0 and +4.8 s); the app's crate 1028, demos 34 on `ce31ef25`.
  **Review AI's second read** started at 05:07 (`review-ai-brief-2.md`,
  `.worktrees/v016`). **Decision N-163**: New's question to discard is a question; one
  commit on top by the engineer, read last by the reviewer.
- **Running, five places:** review AI (`status1`); `status1`'s engineer (N-163, one
  commit); `refgone` (N-162, sizing); review AJ (`smalls1`); `close1`.
- **Waiting for a place:** reviewer AG's third read; a review of `close1`; `redraw1` or
  its cut. Decisions run to N-163.

## 05:11 by the clock: `refgone`'s sizing of N-162: the notice fits paths that exist; it is being built

- The engineer's word (`main` merged at `d45c4bb9`): `find` answers `Found(i)` at one
  point and can tell there that a stored end's face is at neither end of the edge found
  (N-158's whole edge and N-151's excused silent end alike); the flag goes on `Found`,
  to the Edges panel by `NamedEdge` / `StoredEdge`, and to the row by `Bindings` as
  `referenced_revolves` goes, copied to the mesh; the row's suffix, the panel and the
  status take it by `copies_cut` (which gives "2 of 2 cut" today) through `notices` /
  `change_notice`, so `combine.rs`, `history.rs` and `replies.rs` are untouched; a
  sketch that follows such an edge reports it under its own id in the body that uses
  it; the Edges panel gets a word beside the length.
- **Accepted, with three conditions sent** (queued): the words are true of every case
  that sets the flag (it is wider than "grew": an end face drawn again sets it too, so
  no "whole" unless the code knows); a row with a count and this notice says both, and
  `copies_cut` is named for what it returns; a sketch that no feature uses says
  nothing: listed, or a line in the sketch's own panel if that is a few lines.

## State at 06:30 by the clock: `close1` handed back "Yes" and is in review Z's sixth read; N-164

- **`status1`'s N-163 commit** `ba4de566` (one line of `health.rs`: the discard
  question keeps the bar; a table of 22 cells; the app's crate 1029) is with reviewer
  AI, to be read last.
- **`refgone`** committed N-162 at 05:42 (`362c1663`) and is on its runs.
- **`close1`** (`close1-handback.md`, with my reading): head `9d3e3ae6`, `main` with
  `sketch10` merged in. Ruling 1: the last typed length not parallel to the closing
  side gives way and the receipt says it; the shaft after Length 1 = 12 is square at pi
  x 20780 = 65282.30 mm3 (my 65281.42 was a slip), the L after 60 to 70 is 11360.
  Ruling 1b: a squared clicked close moves the last corner alone and its cue says so.
  Tables of 236, 32 and 4 cells. The cost: three whole edits on a typed close whose
  lengths hold the closing side. Review Z's finding on `take_sketch_edit` repaired by
  a stronger guard. Runs: the app 1039, the model 828, the file tests, 34 demos.
- **Decision N-164**: the cost accepted; two of the engineer's open points ruled (a
  Return close that moves the last corner says so in its receipt; a receipt never names
  a cause that is not the cause), as one commit on top while the review reads the rest.
- **Review Z's sixth read** started at 06:29 (`review-z6-brief.md`, `.worktrees/reviewB`
  at `9d3e3ae6`): the two hand figures worked out again; every typed length edited in
  turn; the rule's pick fooled on purpose; how far 1b can move a corner; two sources
  for "the last corner is tied"; the cost of a heavy typed close on the window.
- **Running, five places:** review AI (`status1`); review AJ (`smalls1`); review Z
  (`close1`); `close1`'s engineer (N-164, one commit); `refgone` (N-162, its runs).
- **Waiting for a place:** reviewer AG's third read of `refgone`. Decisions run to N-164.

## State at 06:54 by the clock: two reviews back, both not clean; N-165 and N-166; both repairs out

- **`close1`**: the N-164 commit is `48df4d13` (06:32), read by me (the untraded
  close's receipt has three forms: "follows from the lengths" only where the chain has
  nothing but lengths and directions; "is already held, its last corner tied to <name>"
  where the last corner has a tie to a curve or an axis; else only that it is held; a
  close by Return says the move). Passed to reviewer Z to read last. Its engineer is on
  the runs of that head.
- **Review AI, second read of `status1`: not clean** (`review-ai-status1-2.md`, step
  logs in `review-ai-2-runs/`). Its first finding is repaired on its own steps, hidden
  parts are true, the failure waits behind a sketch and both questions. Four findings
  of one class: A, open and rename at once: the rename is given both Mirrors' counts
  (new with the branch); B, an edit made before the last edit's counts arrive gets
  them; C, a selection or a Cancel gets the counts again, only if a take follows; D,
  counts added to a sketch's cue and to a question.
- **Decision N-165**: the cause is my rule. N-137 took the memory out of the health
  and N-139 (b) put one back for the notices; N-159 moved it. Withdrawn: the status
  keeps no memory of what a notice was. A notice that says something is missing is
  health (said as state, every take, waits like health); a full count is the tree's,
  and the bar's only in the receipt of the command whose own row it is. The table is
  N-137's oracle at every take; A to D are cells. Third round for the same engineer on
  the same branch; a fourth goes to a fresh one. Sent by 06:54; it merges `main`
  first as a commit of its own (a trial merge is clean).
- **Review AJ of `smalls1`: not clean** (`review-aj-smalls1.md`, diffs and logs in
  `review-aj-evidence/`). The whole app crate, which its engineer could not get: 1040
  passed, 0 failed, 4 ignored, 91 minutes. Every repair fails with itself out. F0:
  three of the fourteen demos not run are red: two read a field that now shows six
  decimals; v0.15 fails because my rule for items 2 and 9 took away Use Pick on a
  healthy sketch, which is how a sketch is moved onto a face. F1: a lost reference
  still made as `General` loses the advice and the button. F2: twelve field sites can
  go back to three decimals with the table green. F3: Chamfer says "every edge of Hole
  1" and takes Part 1's. F4: three changelog sentences. F5: a typed length says
  nothing of what it moved.
- **Decision N-166**: the button stays wherever `main` shows it and only a repair's
  advice goes from a row that has not failed; `General` means not known and keeps what
  `main` offered; a field's text can be made only by the field's function; the
  Chamfer's sentence names the part; F5 sized first. Sent by 06:54; it merges `main`
  first (one conflict, the changelog: both sides kept) and does **not** merge
  `status1` while that is in its round. **Corrected at once:** I first wrote here that
  whichever of the two is clean second merges `main` again. That was wrong:
  `smalls1` sits on `status1`'s first head (`63259ed6`), so it cannot merge before
  `status1`, and N-166's last sentence stands: after `status1` is in, `smalls1` merges
  `main`, and the app's whole crate is run once, on that head.
- The parts the two reviewers left are not kept: each is a tracked part after steps the
  report gives. Their step logs and diffs are.
- **Running, five places:** review Z (`close1`); `close1`'s engineer (runs of
  `48df4d13`); `refgone` (N-162, runs); `status1` (N-165); `smalls1` (N-166).
- **Waiting for a place:** reviewer AG's third read of `refgone`; reviewer AI's third
  read of `status1`; reviewer AJ's read of `smalls1`'s repairs. Decisions run to N-166.

## State at 06:56 by the clock: the box of v0.34.2 (N-167); both merges of `main` made

- **Decision N-167**: v0.34.2 is tagged at 14:00 today with what is merged by then, or
  sooner if all four branches are in; a branch still out goes to v0.34.3. No box had
  been written since v0.34.1's tag (08:28 on the 6th). Order of what is worth waiting
  for: `close1`, `refgone`, `status1`, `smalls1`. The roadmap's line says it.
- `status1` merged `main` as `5be8dffa` (clean) and builds N-165 on top.
- `smalls1` merged `main` as `dd2ef1c0` (the changelog: both sides whole) and builds
  F0 to F5 on top. It sits on `status1`'s first head, so it merges after `status1`;
  its whole run of the app's crate is made once, on the head that holds `status1`'s
  last.

## State at 07:44 by the clock: review Z's sixth read of `close1` not clean; N-168; the repair out

- **`close1`'s N-164 commit** `48df4d13` handed back "Yes" (the app 1039, 34 demos,
  the file tests; appended to `close1-handback.md`).
- **Review Z, sixth read: not clean** (`review-z6-close1.md`; four of its saved files
  staged as `review-z6-parts/`, committed only if the model's file tests pass).
  Confirmed with its own hand figures: the shaft 65282.295 = pi x 20780, the L 11360;
  every kept typed length edited in turn; the guard; each repair out as counted.
  F1: a clicked close within two degrees whose side before the last corner was typed
  or is parallel to the closing axis moves every corner (the first by 0.75 mm) or
  leaves the side 1.43 degrees off under a cue that says "vertical": the direction is
  left in the plan and the solver moves what is free. On `main` too; the class the
  branch says it ends. F2: ruling 1b's move has no bound (a 40 mm side closed as 60).
  F3: the L drops its typed 8 where the designer wrote that the 52 should give way.
  The heavy typed close is back at `main`'s 17.7 s and the changelog gives no figure.
- **Decision N-168** (two of the three are rules of mine that were incomplete): a
  close is squared only by moving its last corner alone along a clicked side by no
  more than the closing side's length x tan 2 degrees; otherwise it is not squared,
  the cue says degrees, nothing moves, and Return's receipt says so. Square already is
  ruling 1's case. The length that gives way is the longest of those that run back
  (the L: 52, 8160 after 60 to 70; the shaft: 12). The clicked-close table gains the
  side before the last corner as a list. Sent to `close1`'s engineer by 07:44 (between two readings of the clock, 07:43 and 07:44).
- `status1` committed N-165 at 07:27 (`29f2f423`) and is on its runs; `smalls1` has
  its repairs committed (`0c4c694f` at 07:32) and is on its runs; `refgone` is still
  on the runs of its 05:42 commit. The machine's load is about 50 on 18 cores with
  four workers: every whole run of the app's crate takes over an hour.
- **Running, four places:** `close1` (N-168); `refgone` (N-162, runs); `status1`
  (N-165, runs); `smalls1` (N-166, runs). **Waiting for a hand-back:** reviewers Z,
  AG, AI and AJ. The box of v0.34.2 is 14:00 (N-167). Decisions run to N-168.

- At 07:44: the four parts of review Z's sixth read are committed as `review-z6-parts/` (staged, then the model's file tests on `main`: `opens_as_main` 3 passed, `sketch_file_roundtrip` 7 passed).

## State at 08:17 by the clock: `close1`'s N-168 code settled; review Z's seventh read started

- `close1`: the N-168 code is `a24327c1` (08:16), read by me: one function,
  `close_square`, for the cue, the click and Return (square already to the engine's
  smallest length; else moved alone along a clicked line within the closing side's
  length x tan 2 degrees; else not squared, with Return's sentence "The closing side
  is N degrees off vertical and was not squared"); the pick is the longest typed
  length that runs back, named by its line. Its changelog commit and its whole runs
  are to come.
- **Review Z's seventh read** started at 08:17 (`review-z7-brief.md`,
  `.worktrees/reviewB` at `a24327c1`): its own F1 and F2 chains; the bound at its
  edge; "square already" at its edge (a typed chain a hair off: does the tilt come
  back there); the pick on chains built to fool it; each condition out.
- **Running, five places:** review Z (`close1`); `close1`'s engineer (runs, the
  changelog); `refgone` (N-162, runs since 05:42); `status1` (N-165, runs since
  07:27); `smalls1` (N-166, runs since 07:32).

## State at 08:53 by the clock: `close1` handed back at `3f7afaa3`; `refgone`'s code settled, review AG's third read started

- **`close1`** handed back "Yes" at `3f7afaa3` (the changelog on top of `a24327c1`;
  appended to `close1-handback.md`): F1's and F2's chains are saved as clicked with
  the cue in degrees; the L says "The length of Line 3, 52 mm, follows from the close
  and was not added" and gives 8160 after 60 to 70; the clicked-close table is 88
  cells, the window table 12; the app 1039, 34 demos, the file tests. Open: the
  parallel condition has no cell of its own (it guards a division; reviewer Z is asked
  for a chain only it catches). Reviewer Z has the hash to read last.
- **`refgone`**: asked for a status at 08:51, its engineer answered that the code is
  settled at `bd24d89e` (the N-162 commit `362c1663` of 05:42 and a changelog line);
  `refgone` 20 of 20, the Delete table, the model's crate 849; the engine, the app, the
  volumes and the demos are still to run, 60 to 75 minutes. **I should have asked for
  the settled hash at 05:42**: the review could have run beside the runs for three
  hours. Every repair brief now asks for the hash as soon as the code is settled.
- **Review AG's third read** started at 08:52 (`review-ag-brief-3.md`,
  `.worktrees/audit` at `bd24d89e`): G1, G2, the bracket and the hole deleted on the
  window; whether every sentence is true of its case; false alarms over the tracked
  parts; whether what is listed as not said (a Hole by two edge distances, a pattern's
  edge) moves anything.
- For the merge order: `refgone`'s new notice ("ends elsewhere") is of the first kind
  of N-165 (it says something is not as it was picked: health). Whichever of
  `refgone` and `status1` merges second classes it so.
- **Running, five places:** review Z (`close1`); review AG (`refgone`); `refgone`'s
  engineer (runs); `status1` (N-165, runs since 07:27); `smalls1` (N-166, runs since
  07:32). `close1`'s engineer is free.

## State at 08:58 by the clock: review Z's seventh read of `close1` not clean (N-169); reviews AI and AG running; a breach of the cap, corrected

- **`status1`**: its code is settled at `ec99dcb0` (the N-165 commit `29f2f423`, the
  changed expectations and the v0.31 demo line `07177afb`, a test switch `ec99dcb0`);
  its first whole run gave 1053 passed and 4 failed, all four expectation changes, now
  repaired; the rule-outs, the crate, the demos and A to D on the window are still to
  run. **Review AI's third read** started at 08:56 (`review-ai-brief-3.md`,
  `.worktrees/v016` at `ec99dcb0`).
- **`smalls1`**: its code is settled at `0c4c694f` (seven commits, one per finding);
  34 demos passed; the model's and the engine's crates are running; the app's whole
  crate waits for `status1`, as ruled. Review AJ's second read is written
  (`review-aj-brief-2.md`) and waits for a place.
- **Review Z, seventh read of `close1`: not clean** (`review-z7-close1.md`; three
  parts in `review-z7-parts/`, the file tests 3 and 7 with them staged). N-168 is
  confirmed as built. F1: a D (one arc and its closing line) closed by Return is
  squared by the solver, every corner moved, where its click leaves it as drawn (an
  early return before the one function). F2: the Path tool's closing click is outside
  the rule (first and last corners at -70.5, as on `main`). F3: my threshold: a typed
  chain a hair off square (20, 10, 20.00001) is told "0 degrees off vertical and was
  not squared" under a cue that reads -90, and tilts at the next edit.
- **Decision N-169**: no close reaches the solver without `close_square`; the rule
  holds for every tool that can close, the tool a list of the table made from the
  code; square already is square as the cue shows it (the band and the words from one
  rounding, so no sentence says "0 degrees off"). Sent to `close1`'s engineer at 08:57:
  its third round on the close; a fourth goes to a fresh engineer.
- **A breach of the cap of five, mine.** At 08:57 I resumed `close1`'s engineer with
  five already at work (reviews AG and AI, the engineers of `refgone` and `status1`
  on their runs, and `smalls1`'s run of two crates). Corrected at once: `close1`'s
  engineer is told to read and plan and to start no build, test or app until "go on",
  which I give when a run ends. Nothing running was stopped (N-096).
- **At work:** review AG (`refgone`); review AI (`status1`); `refgone`'s engineer
  (runs); `status1`'s engineer (runs); `smalls1`'s run; `close1`'s engineer holding.
  **Waiting for a place:** review AJ (`smalls1`). Decisions run to N-169.

## State at 09:56 by the clock: review AG's third read of `refgone` not clean (N-171); review Z's eighth read of `close1` started; N-170

- **`close1`**: its engineer held from 08:58 to 09:42 (the cap), asked before building
  whether a move that reads "0 mm" under an angle that reads 0.001 degrees is square
  already, and **decision N-170** states the order exactly: (a) on the axis; (b) where
  the last corner can be moved alone it is moved, always, said only where the move
  reads as more than nothing; (c) where it cannot, square already if the angle or the
  distance reads as nothing, else not squared and said. One claim of N-169 withdrawn
  (on a long side the hair the solver takes up can show in the third decimal). Code
  settled at `5de03919` (09:44; the close tests 188, 18 and 10 cells), read by me.
  **Review Z's eighth read** started at 09:53 (`review-z8-brief.md`), in the place
  review AG left.
- **`smalls1`** handed back at 09:42 (`smalls1-handback-2.md`, with a correction of
  its rule-out counts the engineer sent unasked): 34 demos, the model's and the
  engine's crates 1277; the app's whole crate not run on this head, as ruled; F5
  listed, not built, accepted. Review AJ waits for a place.
- **Review AG, third read of `refgone`: not clean** (`review-ag-refgone-3.md`; one
  part in `review-ag-3-parts/`, the file tests 3 and 7 with it staged). The notice is
  true in every real case and in six of 851 tracked parts, none a false alarm. H1: a
  profile line deleted and drawn again in its place makes Sketch 4 say "ends
  elsewhere" of an edge that is where it was, and it cannot be cleared. H2: picking
  the edge again in one Edges session does not clear the notice; a Fillet of one edge
  cannot take its edge away. H3: "Fillet 1: Fillet 1: ..." in the status; Use Pick
  advised on the sketch; "a curve no longer in its sketch" for a sketch that is gone.
- **Decision N-171**: the notice is said only of an end that named a face of another
  feature than the edge's own two (a hole's wall, a cut's, a gusset's), following
  N-151's distinction; an end on the edge's own feature follows its profile without a
  word. The notice can be cleared in one Edges session by a door the panel shows,
  tested through the panel. Sent at 09:55; the runs still owed on `bd24d89e` are
  dropped since the head changes.
- **At work, five:** review Z (`close1`); review AI (`status1`); the engineers of
  `close1` (runs), `status1` (runs), `refgone` (N-171). **Waiting for a place:**
  review AJ (`smalls1`). Decisions run to N-171. The load is about 85 on 18 cores.

## State at 10:11 by the clock: `close1` final at `38709520`; `refgone`'s N-171 code at `635406aa`, its changelog at `7f81a2c0`; five at work, two reviews waiting

- **`close1`**: final head `38709520` at 10:00 (the code as `5de03919`, which I read,
  and two commits of the changelog only). Review Z's eighth read has run since 09:53
  and was told of the two commits to read last. The engineer's whole runs (the app's
  crate, the demos, the file tests) started at 10:00.
- **`refgone`**: the code for N-171 settled at `635406aa` (10:09), 14 minutes after
  the ruling was sent: `unheld` leaves out an end whose face is of the same item as
  one of the edge's own two faces; an Edges session keeps a `renew` slot for each
  edge found with such an end and Return stores it by its name as found now; the
  status says "...; Return keeps it as it is now"; a test through the panel. Read by
  me (the engine's filter and the session's code). `7f81a2c0` (10:10) adds three
  lines to the changelog: a sketch's notice has no door and stands. The brief of
  review AG's fourth read is written (`review-ag-brief-4.md`) and waits for a place.
- **Trial merges at 10:11** (`git merge-tree`): each of `close1`, `refgone` and
  `status1` goes into `main` without a conflict; `close1` with either of the others
  without a conflict; `refgone` with `status1` conflicts in `CHANGELOG.md` and
  `app/src/patterns.rs`, as foreseen: the second of the two to be clean merges
  `main` on its branch and its engineer resolves ("ends elsewhere" is N-165's first
  kind: health, short).
- **At work, five:** review Z (`close1`); review AI (`status1`, since 08:56, on runs
  of its own); the engineers of `close1` (runs), `status1` (runs), `refgone`
  (rule-outs and runs). **Waiting for a place, in this order:** review AG's fourth
  read of `refgone`; review AJ's second read of `smalls1`. The load is 115 to 118
  on 18 cores: three whole runs of the app's crate overlap.

## State at 10:20 by the clock: review Z's eighth read of `close1` not clean (N-172); the fourth round goes to a fresh engineer; review AG's fourth read of `refgone` started

- **Review Z, eighth read of `close1`: not clean** (`review-z8-close1.md`; 09:53 to
  10:16). Everything N-169 and N-170 asked holds on the window. F1: a last corner held
  0.008 mm off a side of a metre is "square already" by N-170 (c)'s angle, and the
  solver moves the first corner 0.008 mm without a word. F1b: from the origin the cue
  says "vertical" and the file holds none. F2: the Path tool with two corners promises
  a close its click refuses (new). F3, minor: the rounding's edge at 0.0005 degrees.
- **Decision N-172**: F1 and F1b are my rule's. Square already is by the last
  corner's distance from the closing axis alone (reads 0 mm), never by the angle; a
  close left unsquared is said in degrees where they read as more than nothing and in
  millimetres otherwise, and its cue never reads as an axis; four claims stated in
  place of N-170's three, with one limit accepted in the open (a corner tied to a
  slanted fixed line slides by the hair over the sine of the slant); a check over
  every cell from the saved file. **The fourth round goes to a fresh engineer**
  (N-169, N-103): its brief is `close1-brief-4.md`; it takes `.worktrees/v015` at
  `38709520` when the first engineer has handed back (told at 10:17 to wind down; its
  whole runs on that head are no longer needed).
- **`close1` and the box**: a fresh engineer, a ninth read and the whole runs will not
  all be done by 14:00 unless everything goes right at once. If it is not merged,
  v0.34.2 is tagged without it (N-167) and the changelog's known problems begin with
  what `main` does to a typed chain closed on its start.
- **Review AG's fourth read of `refgone`** started at 10:16 at `7f81a2c0`, in the
  place review Z left.
- **At work, five:** review AG (`refgone`); review AI (`status1`, since 08:56); the
  engineers of `close1` (winding down), `status1` (runs), `refgone` (rule-outs and
  runs). **Waiting for a place, in this order:** the fresh engineer of `close1`;
  review AJ's second read of `smalls1`. Decisions run to N-172. Load 113 to 126.

## State at 10:22 by the clock: the fresh engineer of `close1` started

- The first engineer handed back at 10:22 and is released (`close1-handback.md`, its
  last section: the worktree clean at `38709520`; its whole run of the app's crate
  stopped at 1022 of about 1036 passed, none failed; what the next engineer should
  know). The **fresh engineer** (a Claude subagent, Opus 5.5, high effort, who wrote
  none of it) started at 10:22 in `.worktrees/v015` with `close1-brief-4.md`.
- **At work, five:** review AG (`refgone`, fourth read); review AI (`status1`, third
  read); the engineers of `status1` (runs), `refgone` (rule-outs and runs) and
  `close1` (the fresh one). **Waiting for a place:** review AJ's second read of
  `smalls1`; review Z's ninth read of `close1` when its code is settled.

## State at 10:45 by the clock: the fresh engineer settled `close1`'s code at `55ecdec1` in 22 minutes; N-173; review Z's ninth read waits for a place

- **The fresh engineer** read for a few minutes, asked one question before building
  (a Path of an arc and two corners does close on its click: **decision N-173**, the
  cue promises a close wherever the click makes one, and the two read one test), and
  settled the code at `55ecdec1` at 10:44: `close_square` (c) by the distance alone;
  one function `unsquared_words` for the cue and the receipt; the close tests 12 of 12
  (they were 7), the sketch module 300 of 300. Read by me (`relations.rs`): it is the
  ruling. Its changelog, rule-outs, window runs and whole runs follow.
- **Review Z's ninth read**: the brief is `review-z9-brief.md`, the worktree
  `.worktrees/reviewB` is at `55ecdec1`; it starts in the first place that frees.
- **At work, five:** review AG (`refgone`, since 10:16); review AI (`status1`, since
  08:56); the engineers of `status1` (runs), `refgone` (runs), `close1` (the fresh
  one). **Waiting, in this order:** review Z's ninth read; review AJ's second read of
  `smalls1`. Decisions run to N-173. The load fell to 71 when the first engineer's
  run of the app's crate stopped.

## State at 11:15 by the clock: the owner's instruction (N-174); review AI's third read of `status1` clean (N-175); review AK of `close1` started on Fable 5.2

- **The owner at 10:50**: "how many reviewers do you have?" and then "change the
  reviewer for the most important branch/task to use Fable 5.2 model". **Decision
  N-174**, AGENTS.md and the memory. `close1` is the most important branch (N-167's
  order) and its ninth read had not started: it goes to a fresh reviewer on Fable
  5.2, **review AK**, briefed from reviewer Z's three reports (`review-ak-brief.md`),
  in `.worktrees/reviewB` at `b5d4f334`. Reviewer Z (Opus 5.5) is not resumed for it;
  `review-z9-brief.md` was written and not sent.
- **`close1`**: the fresh engineer's changelog is `b5d4f334` (10:48) on the code
  `55ecdec1`; its rule-outs and window runs are done by its account; the whole runs
  started at 10:48.
- **Review AI, third read of `status1`: clean** (`review-ai-status1-3.md`, handed
  back at 11:12 after 2 h 16 min, most of it one run of the table at a load of 80 to
  100). **Decision N-175**: a Revolve's notice is a report, as the engineer built it;
  the reviewer's own rule-outs (four switches) were not run and are owed before the
  merge; two cells and a comment owed to the table go to `smalls1`'s engineer.
- **Review AK** started at 11:13 in the place review AI left.
- **At work, five:** review AG (`refgone`, since 10:16); review AK (`close1`, Fable
  5.2); the engineers of `status1` (runs since 08:55), `refgone` (runs), `close1`
  (runs). **Waiting, in this order:** review AI's four rule-outs of `status1`; review
  AJ's second read of `smalls1`. Decisions run to N-175.

## State at 11:20 by the clock: review AG's fourth read of `refgone` not clean (N-176); review AI runs `status1`'s rule-outs; the machine quiet

- **The machine went quiet at about 11:13** (load 90 to 10): the three whole runs of
  the app's crate ended within minutes of each other; the engineers of `status1` and
  `close1` went on to their demos.
- **Review AG, fourth read of `refgone`: not clean** (`review-ag-refgone-4.md`; five
  parts in `review-ag-4-parts/`, the file tests 3 and 7 with them staged). The door
  of N-171 (2) holds in every form; H1 silent; the corpus's same six of 851. F1: the
  changelog's "a sketch's notice has no door" is false (Replace Reference on the same
  edge clears it). F2: a Fillet on an arc of a boss's rim whose ends are on the web's
  sides grows from 21.892 to 94.248 mm without a word when the web is widened:
  N-171 (1)'s letter, my rule. F3: a rim cut by a pattern's copy of its own boss has no
  ends stored (older). F4: Return's `kept()` taken out fails nothing.
- **Decision N-176**: N-171 (1) withdrawn. An end is held by its face at the edge's
  end, or, when none of its faces is made any more, by another face of the same
  feature standing there (the curve drawn again: H1); otherwise it is said, whoever's
  feature it is. The sketch's door said in the changelog and on the row; no part whose
  removal fails nothing; F3 listed. Third round on the notice for this engineer. Sent
  at 11:19; this round is built to merge after `status1` (the engineer merges `main`
  when told, resolves `patterns.rs`, and makes the whole runs once on that head).
- **Review AI** resumed at 11:17 to run `status1`'s four switches itself (N-175).
- **At work, five:** review AK (`close1`, Fable 5.2, since 11:13); review AI
  (`status1`'s rule-outs); the engineers of `status1` (demos), `refgone` (N-176),
  `close1` (demos). **Waiting:** review AJ's second read of `smalls1`; review AG's
  fifth read when `refgone`'s code is settled. Decisions run to N-176.

## State at 11:37 by the clock: `close1`'s fresh engineer handed back (mergeable after its review); review AJ's second read of `smalls1` started

- **`close1`**: the fresh engineer handed back on `b5d4f334` (`close1-handback.md`,
  its last section): the app's crate 1046 passed and none failed, 34 demos, the file
  tests 3 and 7; F1, F1b, F2 and F3 answered, each rule out failing cells. It waits
  only for **review AK** (Fable 5.2), running since 11:13.
- **Review AJ's second read of `smalls1`** started at 11:37 at `0c4c694f`, in the
  place the engineer of `close1` left; it was told of the engineer's correction (F0
  alone and F1 alone were not run) and that the app's whole crate waits for the head
  that holds `status1`.
- **At work, five:** review AK (`close1`); review AI (`status1`'s rule-outs, since
  11:17); review AJ (`smalls1`); the engineers of `status1` (demos) and `refgone`
  (N-176). **Waiting:** review AG's fifth read when `refgone`'s code is settled.

## State at 12:06 by the clock: review AK (Fable 5.2) of `close1` not clean on one finding (N-177); `refgone`'s code settled and its fifth read started; two hours to the box

- **Review AK of `close1`: not clean** (`review-ak-close1.md`, 11:14 to 12:00). Every
  finding of review Z repaired; nothing undone; the counts reproduce. **AK-1**: typed
  30, 40 and 30.15 toward the axis, closed: the cue says "Segment 37 mm, vertical",
  nothing else is said, and the last corner is saved 0.004 mm from where it was drawn
  (0.129 with Alt held). Its reading: the limit N-172 accepted, AK-1 and two smaller
  ones are one thing: (c) hands a hair to the solver, which does with it the hair
  over the sine of whatever leaves the last corner one freedom. The first read on the
  new model found the class, where three reads had found its members one at a time.
- **Decision N-177**: a close hands the solver nothing whose size it has not been
  told. (a) exact; (b) the last corner moved alone, and for a hair also swung about
  the corner before where its side has a typed length and a free direction, said; (c)
  square already for a hair only in a chain typed in full, where ruling 1 answers;
  (d) otherwise not squared and said, with a third form of words ("less than
  0.001 mm off vertical"). N-172's accepted limit is withdrawn. The brief is
  `close1-brief-5.md`; **the engineer waits for a place** (five are at work).
- **`refgone`**: the code for N-176 settled at `6a63bd06` (11:41; read by me: the
  rule as ruled). **Review AG's fifth read** started at 12:00 in the place review AK
  left (`review-ag-brief-5.md`). The engineer waits for `status1` on `main` before
  it merges `main` and makes the whole runs.
- **`status1`**: review AI has been on the four switches since 11:17 (the table is
  slow even on today's quieter machine); the engineer has not handed back.
- **At work, five:** review AG (`refgone`); review AI (`status1`'s rule-outs); review
  AJ (`smalls1`, since 11:37); the engineers of `status1` and `refgone`.
  **Waiting for a place:** the engineer of `close1` (N-177). Decisions run to N-177.
- **The box (N-167), 14:00:** nothing is merged yet today. `status1` is nearest;
  `refgone` needs a clean fifth read, the merge of `main` and its runs; `close1`
  needs a round, a read and its runs, and will most likely go to v0.34.3.

## State at 12:10 by the clock: `status1`'s engineer found a red demo on the head its review called clean; a new head, `a6ef9e53`

- **`status1`**: the engineer's run of the demos on `ec99dcb0` gave 33 of 34:
  `demos/v0.31.sh` failed. The Hole made at a sketch's four points no longer said "4
  of 4 holes cut" in its receipt: that count had come from the comparison N-165
  removed. Repaired at `a6ef9e53` (12:09, 35 lines): a command that makes a row is
  that row's own (`own_receipt`), so the receipt reads "Created Hole 1: at the 4
  points of sketch 1. 4 of 4 holes cut". The crate had passed on `ec99dcb0`
  (1057 + 2 + 5, none failed); it and the demos are run again on the new head.
- **What it shows:** review AI's third read was clean with `demos/v0.31.sh` listed as
  not run. N-130 again, and caught this time because the engineer ran every demo
  before handing back. The clean of N-175 stands for `ec99dcb0` only; review AI was
  given the delta at 12:10 (the demo, every door that makes a counted row, the
  own-count switch and `own_receipt` taken out by it).
- **At work, five:** review AG (`refgone`); review AI (`status1`: the switches, then
  the delta); review AJ (`smalls1`); the engineers of `status1` (runs on
  `a6ef9e53`) and `refgone`. **Waiting for a place:** the engineer of `close1`
  (N-177, `close1-brief-5.md`).

## State at 12:22 by the clock: `refgone`'s old chain of whole runs is still going and is used; whichever of `refgone` and `status1` is ready first merges first

- A whole run of the app's crate was going in `refgone`'s worktree, against my word
  of 11:19 and 11:42. The engineer's answer: it is the chain it started at 10:12 on
  `7f81a2c0` (`final.sh`, a detached script: the model's crate, the engine's, the
  app's, the volumes, the demos), which builds the tree as it stands at each step. It
  cannot be ended by a task's stop and the engineer will not kill it: right. The
  model's crate went green at 12:06 **from binaries built before the N-176 edits**
  (so of `7f81a2c0`); the engine's (green 12:14) and the app's (914 passed so far)
  were built after `6a63bd06`.
- **Changed plan:** the chain runs to its end and is used. If review AG's fifth read
  of `6a63bd06` is clean before `status1` is on `main`, `refgone` merges as it
  stands (after the model's whole crate once more on this head) and `status1` merges
  `main` and resolves `patterns.rs`; otherwise the order of 11:19 holds.
- The load is back at 86 (two whole runs of the app's crate again: `status1`'s on
  `a6ef9e53` and this one).

## A correction at 12:23: the chain's run of the app's crate is not of `6a63bd06` either

The engineer of `refgone`, unasked: the chain compiled the app's crate at 12:14 while
its rule-out C (`kept()` made `set()`, 11:59 to 12:16) was still in the tree the
chain builds from, so that run is of an edited tree and its
`a_kept_edge_is_stored` test hangs as it does under that rule-out. Its fault, it
says: rule-outs run in the tree a chain builds from. The engine's run (compiled 12:06,
the engine's sources restored at 11:59 and not touched after) stands. The tree is
clean at `6a63bd06` since 12:22; when the chain ends it runs the model's crate, the
app's crate and the two file tests once on that head with no edit in the tree. So of
the chain only the engine's crate, the volumes and the demos (built from the clean
tree) count for `6a63bd06`.

## State at 12:44 by the clock: review AJ's second read of `smalls1` not clean on one finding (N-178); the engineer of `close1` started its fifth round

- **Review AJ, second read of `smalls1`: not clean** (`review-aj-smalls1-2.md`,
  handed back at 12:41; its diff and log in `review-aj-2-evidence/`). F0, F1, F3, F4
  and F5 hold on the window and by each repair taken out alone. **F2b**: the twelve
  field sites put back to `show_number` still compile and pass all 25 field tests:
  the table calls the functions, not the fields. **Decision N-178**: N-166 (3) stands;
  a type or a table that reads the panel. `smalls1` waits for a place and for
  `status1` on `main`; it goes to v0.34.3.
- **The engineer of `close1`** was resumed by 12:43 for N-177 (the clock read 12:43 just after the message went) (`close1-brief-5.md`),
  in the place review AJ left.
- **At work, five:** review AG (`refgone`, since 12:00); review AI (`status1`: the
  switches, then `a6ef9e53`); the engineers of `status1` (runs on `a6ef9e53`),
  `refgone` (its chain, then the runs on `6a63bd06`) and `close1` (N-177).
  **Waiting for a place:** the engineer of `smalls1` (N-178). Decisions run to N-178.

## State at 12:52 by the clock: the 14:00 check cannot start at 14:00 (decision N-179)

- `refgone`'s old chain ended at 12:48 at the app's crate (1029 passed, 1 failed: the
  one test built with rule-out C in the tree); it ran no volumes and no demos. The
  engineer then started the runs on the clean `6a63bd06` **as a detached script
  again** (its words: "My slip"), in the order model, app, volumes, build, demos. By
  that script's own log the last model crate took 114 minutes and the app's 34: it
  ends at about 16:00.
- **Decision N-179**: a release check runs alone, the chain cannot be stopped, so the
  check starts at 14:00 or at the chain's end, whichever is later, and v0.34.2 is
  `main` as it stands then. No branch is waited for. The workers go on until then.
  A run of more than a minute is a task its owner can stop: into every brief.
- v0.34.2 as `main` holds it now: sketch9, sketch9d, exact2a, step2, step3,
  refreshflake2, solver1, sketch10. Out: `status1` (its runs and review AI's read of
  `a6ef9e53`), `refgone` (review AG's fifth read, the chain), `close1` (fifth round
  since 12:43), `smalls1` (N-178, waiting for a place and for `status1`).
- **Asked of the owner, not blocking:** whether a detached test script that starts no
  app may be ended by killing its process group.

## State at 12:58 by the clock: `close1`'s code for N-177 is settled at `b76d8926`; its reviewer waits for a place

- **`close1`**: the fresh engineer committed the code and cells at `b76d8926`
  (12:56, 13 minutes after it was resumed; close tests 14 of 14; the 301 tests named
  "sketch" pass). Read by me: `close_square` is (a) to (d) as ruled; the swing is
  `swung_last` (the circle of the typed length about the corner before, the nearer
  meeting, within N-168's bound); "typed in full" and "held" are read from the made
  segments (`length` and `axis` or a typed `angle`), for the cue and the commit
  alike. The changelog, the rule-outs, the window and the whole runs come next.
- **Review AK's second read** (Fable 5.2): `review-ak-brief-2.md` is written; it
  starts in the first place that comes free. Asked of it beyond the delta: the class
  and not its members (what the solver is still asked for wherever a close is called
  square already, sides held at typed angles included).
- **At work, five:** review AG (`refgone`); review AI (`status1`, `a6ef9e53`); the
  engineers of `status1`, `refgone` (waiting on its chain) and `close1`.
  **Waiting for a place:** review AK (`close1`), then the engineer of `smalls1`.

## State at 13:30 by the clock: review AG's fifth read of `refgone` not clean (N-180); review AK's second read of `close1` started

- **Review AG, fifth read of `refgone` at `6a63bd06`: not clean**
  (`review-ag-refgone-5.md`, handed back 13:24; probes in `review-ag-5-evidence/`).
  The web made wider is now said and cleared; every true case still said; the corpus
  the same six of 851. **F1**: two circles in one Cut, a Fillet on the left piece of
  the edge (25 mm); circle A deleted: the Fillet rounds 65 mm without a word, because
  circle B's wall is "another face of that feature at the edge's end": N-176 (1)'s
  second clause by its letter. **F2**: a failed Fillet's Edges status says "it is
  rounded from end to end". F3: a sentence begins with a small letter.
- **Decision N-180**: the clause is withdrawn. A stored end is held by its own face
  at the edge and by nothing else. A face still made and not at the end: "ends
  elsewhere", as today. No face of the end made any more: "end face gone", a sentence
  that claims only that, the length now, and the same door. H1 (a line drawn again in
  its place) is then said, truly, and cleared in one session, until `redraw1` gives
  the line its old name. **My third wrong rule on this notice**: each tried to keep
  H1 silent by guessing from names what they do not hold.
- **Who:** a fresh engineer (N-103), on a branch `refgone2` from `6a63bd06` in a
  worktree of its own (`refgone-brief-6.md`); `refgone`'s tree is held by its
  chain until about 16:00, and the chain's runs are now of a head that will change.
  **It waits for a place.**
- **Review AK's second read of `close1`** (Fable 5.2) started at 13:25 at
  `89561224` (code `b76d8926`, cells `d4e2386b`, changelog `89561224`), in the
  place review AG left. The engineer's whole runs on that head are going.
- **At work, five:** review AK (`close1`); review AI (`status1`, `a6ef9e53`); the
  engineers of `status1`, `close1` and `refgone` (its chain). **Waiting for a
  place, in this order:** the fresh engineer of `refgone2` (N-180); the engineer of
  `smalls1` (N-178, and `status1` on `main`). Decisions run to N-180.

## State at 13:58 by the clock: review AK's second read of `close1` not clean on one finding (N-181); the fresh engineer of `refgone2` started; both engineers at work

- **Review AK, second read of `close1` at `89561224`: not clean on AK-2**
  (`review-ak-close1.md`, "Second read", 13:25 to 13:52; its window scripts in
  `review-ak-2-evidence/`). N-177 as built holds everywhere it looked but (c). **AK-2**:
  typed `30 0`, `40 93` (a wall leaning 3 degrees), `27.907 180`, closed: the 40 is
  the length that "follows from the close", because it runs back by its lean and is
  the longest; the upper corners are saved 0.0084 mm off, all four from a free start,
  unsaid; Length 1 at 32 then makes the part 78 mm high. It is the case I asked the
  reviewer to try (sides held at typed angles a few degrees off the axis).
- **Decision N-181**: (1) a typed length gives way only on a side that runs back
  across the closing axis at least as far as it runs along it; (2) a hair is square
  already only where what the pick then asks of the solver reads as nothing; (3) the
  check over every cell loses its exception for a named length. Dropping (c) was
  weighed and rejected: a draft wall never closes exactly by typed figures.
- **The engineer of `close1`** handed back at 13:53 on `89561224` (the app's crate
  1048 passed, none failed; 34 demos; file tests 3 and 7) and was resumed at 13:58 for
  N-181 (`close1-brief-6.md`): its third round, the last on this class under N-103.
- **The fresh engineer of `refgone2`** (Opus 5.5) was started at 13:54 on N-180
  (`refgone-brief-6.md`), in a worktree of its own. It asked one question before
  building (the count in Edges for an edge whose end face is gone) and was answered.
- **At work, five:** review AI (`status1`, `a6ef9e53`); the engineers of
  `status1`, `close1`, `refgone2`, and `refgone`'s chain. **Waiting for a
  place:** review AK (`close1`'s delta, when its hash comes); review AG
  (`refgone2`'s delta); the engineer of `smalls1` (N-178). Decisions run to N-181.

## State at 14:13 by the clock: `close1`'s N-181 is built (`498d6482`, changelog `e2c44c40`); `status1`'s whole runs are green on `a6ef9e53`; review AK waits for a place

- **`close1`**: the code and cells of N-181 at `498d6482` (14:09, eleven minutes
  after the engineer was resumed), the changelog at `e2c44c40` (14:12). Read by me:
  `gives_way` is the pick as ruled (a typed side whose run across the axis is at
  least its run along it; the first that remains says forward; the longest that runs
  back), asked by the cue (`closing_lever`) and by the commit's `trade`; (c) is
  "the hair times the lever reads as nothing". The engineer: close tests 16 of 16; a
  probe over the 302 sketch tests found no older cell whose pick changes and none
  that fails the tightened check. Its whole runs on `e2c44c40` started at 14:12.
  **Review AK's third read** (`review-ak-brief-3.md`) waits for a place.
- **`status1`** (the engineer's line at 14:11): on `a6ef9e53` the app's crate 1057
  + 2 + 5 passed, none failed; 34 demos passed (v0.31 with them); file tests 3 and 7;
  the own-count rule out fails both of its cells. The window: one of four sessions
  done, one waiting out a fault in its own driver. Review AI is still on the switch
  runs (a run of the health table takes half an hour on today's machine).
- **`refgone2`**: the fresh engineer is building (no commit yet; its narrow tests
  are running).
- **At work, five:** review AI; the engineers of `status1`, `close1`, `refgone2`;
  `refgone`'s chain (84 minutes into the model's crate). **Waiting for a place:**
  review AK (`close1`), review AG (`refgone2`, when its hash comes), the engineer
  of `smalls1`.

## State at 14:18 by the clock: `status1`'s engineer handed back (`status1-handback-3.md`); review AK's third read of `close1` started

- **`status1`**: the hand-back on `a6ef9e53` came at 14:16: can be merged; the app's
  crate 1057 + 2 + 5, none failed; 34 demos; file tests 3 and 7; each of the four
  rules out fails its cells; the four window sessions as the bar should read. Not
  run: a pattern whose exact body is still being built when its receipt comes. **It
  merges on review AI's word on `a6ef9e53`**, which is still out (the switch runs).
- **Review AK's third read of `close1`** (Fable 5.2) started at 14:17 at
  `e2c44c40`, in the place `status1`'s engineer left.
- **At work, five:** review AK (`close1`); review AI (`status1`); the engineers of
  `close1` (whole runs on `e2c44c40`) and `refgone2`; `refgone`'s chain.
  **Waiting for a place:** review AG (`refgone2`, when its hash comes); the engineer
  of `smalls1` (N-178; `status1` on `main` first).

## State at 14:53 by the clock: review AK's third read of `close1` not clean on a fault older than its rounds (N-182); review AG's sixth read (`refgone2`) started

- **Review AK, third read of `close1` at `e2c44c40`: not clean on AK-3**
  (`review-ak-close1.md`, "Third read", 14:18 to 14:49; scripts in
  `review-ak-3-evidence/`). Everything N-181 ruled holds as built. **AK-3** is in
  rule (a), which the branch has had since its first round: a close within the
  model's smallest length of the axis is square already whatever holds the last
  corner; a last side typed with Alt within a fraction of a pixel of square: the last
  corner saved 0.0022 mm off, the others 0.0006, unsaid. The same on `close1`'s head
  of 08:18; **not yet run on `main`** (I had first read "before the branch" as
  `main`: it is not).
- **Decision N-182.** The sixth round and the fourth door of one class, each answered
  by one more clause that predicts the solver. No seventh. (1) `close2`: the commit
  keeps a closing side's direction only where the trial that holds it moved nothing
  that reads; the cue stays a prediction; a fresh engineer; v0.34.3. (2) `close1`
  merges for v0.34.2 at N-181's head with a commit of the changelog alone (AK-3 as
  known, the claim with its exception) **if review AK's fourth read finds no chain it
  leaves worse than `main` does** (`review-ak-brief-4.md`). The review's verdict
  stays recorded as given.
- **`close1`'s engineer** was told at 14:53 (its last task on the branch: the
  changelog's commit after its whole runs; the app's crate has ended, the demos are
  running).
- **Review AG's sixth read** (`refgone2` at `07120081`) started at 14:49 in the
  place review AK left (`review-ag-brief-6.md`).
- **`refgone`'s chain**: the model's crate ended at about 14:36 (108 minutes); it is
  on the app's crate; the volumes, a build and the demos follow.
- Trial merges at 14:52: `close1` and `status1` merge together without a conflict
  in either order; `refgone2` after `status1` conflicts in the changelog and
  `app/src/patterns.rs`, as ruled.
- **At work, five:** review AG (`refgone2`); review AI (`status1`, still the switch
  runs); the engineers of `close1` and `refgone2`; `refgone`'s chain. **Waiting
  for a place:** review AK's fourth read (`close1`); the engineer of `smalls1`;
  the fresh engineer of `close2` (not yet briefed). Decisions run to N-182.

## State at 14:57 by the clock: `status1` is merged (`8b4b1125`, 14:57), the first merge of the day; review AK's fourth read of `close1` started

- **Review AI's read of `status1`'s delta at `a6ef9e53`: clean** (handed back 14:55;
  `review-ai-status1-3.md`, its last sections). Making a row is that row's own
  command; a Linear Pattern says its count once; `demos/v0.31.sh` passes; each switch
  out fails cells (class 11 tests; own count 44 faults; `own_receipt` out 22; short
  notices 44; the hold 22 in the sketch-opened cell); the health table with no switch
  31 of 31. **One table finding, not a blocker:** the hold's switch out fails none of
  D's three cells, which commit `ec99dcb0` names for it; one other cell holds it.
  Not run: Mirror, Circular Pattern, the wizard's and the radial Hole made on the
  window; `orders` on `a6ef9e53`.
- **`status1` merged into `main` at 14:57, `8b4b1125`**: no conflict; the merged
  tree differs from the reviewed head outside `docs/` in `AGENTS.md` alone (N-174's
  line); the model's file tests 3 and 7 on the merged tree before the commit. The
  engineer's hand-back is `status1-handback-3.md`.
- **Told:** the engineer of `refgone2` (merge `main`, resolve `patterns.rs`: both
  captions are health, short; no cell of either side dropped).
- **Review AK's fourth read of `close1`** (N-182, 2: `close1` against `main`)
  started at 14:56 in the place review AI left; it builds `main` first.
- **For `smalls1`'s engineer when a place is free** (N-178, N-175 (4), and now): the
  hold's switch held by D's cells too, or the commit's claim corrected.
- **At work, five:** review AK (`close1`); review AG (`refgone2`); the engineers of
  `close1` (the demos, then the changelog's commit) and `refgone2`; `refgone`'s
  chain (the app's crate). **Waiting for a place:** the engineer of `smalls1`; the
  fresh engineer of `close2` (`close2-brief.md`).

## State at 15:04 by the clock: `close1`'s changelog commit is in (`3543fbbe`) and with review AK; `close2` started; the release check's hour (N-183)

- **`close1`**: the engineer handed back at 15:03 (`close1-handback-6.md`): the
  changelog's commit `3543fbbe` (the changelog alone), the whole runs on `e2c44c40`
  green (the app's crate 1050, 34 demos, the file tests 3 and 7). It is released.
  **Review AK's fourth read** (started 14:56; it builds `main` to compare) has the
  hash; `close1` merges on "clean to merge" and stays out on "not clean to merge".
- **`close2`** (N-182, 1): a fresh engineer (Opus 5.5) started at 15:04 on the branch
  `close2` cut at `3543fbbe`, in `.worktrees/v015` (`close2-brief.md`).
- **Decision N-183**: the release check starts when the old chain has ended and
  `close1` is merged or refused, and at 16:00 at the latest. The script is
  `release-check-v0.34.2.sh` (v0.34.1's steps: build, 34 demos, the whole suite, four
  more runs of v0.34's demo, the model's crate with the solver comparison, the
  volumes), run as a task of mine in `.worktrees/gate`. v0.34.1's took 113 minutes
  alone. While it runs a worker may read and write and starts no build, test or app.
- **What v0.34.2 will not hold:** `refgone2` (so the tenth by-hand session's worst
  finding, an edge called gone, is not repaired in it: **the changelog's intro says it
  is and must be corrected at the tag**), `smalls1`, `close2`, `redraw1`. My draft
  of the release's known problems is in the scratchpad (`v0342-known-draft.md`).
- **`refgone2`'s engineer** was told at 15:01 to start no whole run of a crate before
  the check.
- **At work, five:** review AK (`close1` against `main`); review AG (`refgone2`);
  the engineers of `refgone2` and `close2`; `refgone`'s chain (its demos).
  **Waiting for a place:** the engineer of `smalls1`. Decisions run to N-183.

## State at 15:10 by the clock: `close1` is merged (`bd3727bd`, 15:08); the old chain ended (15:08); the release check of v0.34.2 is running alone since 15:09

- **Review AK's fourth read of `close1`: clean to merge, with AK-3 listed**
  (`review-ak-close1.md`, "Fourth read", 14:57 to 15:06). Twenty window scripts on
  `main` (built by the reviewer at two commits) beside `close1`: no chain that
  `close1` leaves worse. AK-3 is the same on `main` to the last digit; where they
  differ `main` is worse (AK-1 0.004 mm unsaid; the D 0.59 mm unsaid; AF's path 0.5 mm
  twice; the shaft 64884.36 mm3 for 65282.30; the rectangle and the leaning wall lean
  2 mm at the first edit). The changelog's commit `3543fbbe` is true in every figure;
  **one sentence to tighten at the tag** ("no corner moves ... holds where (b) ...
  answers": under (b) the last corner is moved, and said). Its third read's verdict on
  the claim stands as given.
- **`close1` merged into `main` at 15:08, `bd3727bd`** (N-182, 2): no conflict;
  every code file it brings equals the reviewed head, the changelog alone is of both
  sides; on the merged tree every test of the workspace compiles, the model's file
  tests pass (3, 7, and `take_sketch_edit` 7) and the close tests (43 of the app's).
  **This combination with `status1` has been run whole by nobody yet: the release
  check is that run.**
- **The old `refgone` chain ended at 15:08**, green on `6a63bd06`
  (`refgone-handback-old-engineer.md`); its engineer is released.
- **The release check of v0.34.2** runs on `bd3727bd` since 15:09, as a task of mine,
  in `.worktrees/gate` (`release-check-v0.34.2.sh`; its lines go to the scratchpad's
  `gate/v0.34.2.out`). "Stand still" went at 15:09 to review AG and the engineers of
  `refgone2` and `close2`.
- **`refgone2`**: `main` merged at `4aff3031`, the changelog `667f4067`; both
  with review AG.
- **`smalls1`'s engineer** resumed at 15:10 (`smalls1-brief-3.md`): the merge of
  `main` and writing only, until "go on".
- **Places, five:** the release check; review AG; the engineers of `refgone2`,
  `close2`, `smalls1` (the three and the reviewer read and write, and start no
  build, test or app).

## State at 15:13 by the clock: THE OWNER PAUSED ALL AGENTS (15:12, "pause all agents"); no agent is started or resumed until the owner says so

- **The owner's word, 15:12: "pause all agents".** At 15:13 the three agents that were
  running were stopped by their task's stop: the engineers of `refgone2`, `close2`
  and `smalls1`. None had a build, a test or an app running (they were standing
  still for the release check). Reviewers AG, AK and AI had already handed back.
  **Nothing is resumed or started until the owner says so.**
- **Where each stopped** (their transcripts are kept; each is resumed by a message):
  - `refgone2` (`.worktrees/refgone2`, head `4aff3031`): one file changed and not
    committed, `app/src/edge_edit.rs` (the repair of its item 2 below, written, not
    run). **Three things it had just sent, unanswered:** (1) the `kept()`/`set()`
    test waits 900 s because, with `set()`, a refused `apply_repick` in
    `finish_modifier` (`app/src/finish.rs:525-533`) returns before the edit is
    ended: Edges stays submitted and input is held for good; latent on `main` (no
    route found that refuses with `kept()`); it asks whether to repair the refusal
    branch too (my answer when resumed: yes, as a small repair with its own cell, and
    the test asserts the stored name first). (2) Its merge `4aff3031` is not clean:
    `edges_counts_each_kind_of_unheld_end_by_edge` failed in the cut-short run; by
    reading, entering Edges says the unheld words and does not set the receipt's
    hold, so `status1`'s health says them again. (3) It reads "not after another
    row's command" as: once in the row's own receipt, and as health after another
    row's command, as the table's "short:" cells do (my answer: yes, that is N-165).
  - `close2` (`.worktrees/v015`, head `3543fbbe`): two files changed and not
    committed (`relations.rs`, `close_tests.rs`); it was about to build. It may not
    have read "stand still".
  - `smalls1` (`.worktrees/v019`): `main` merged, head `89b7fb4c`, clean tree.
- **The release check of v0.34.2 is not an agent and is still running** (a shell task
  of mine, since 15:09, on `bd3727bd`; the build and the compile of every test
  passed; the demos are running). It costs no tokens. The owner was told and asked
  whether it should be stopped too.
- **Review AG's sixth read of `refgone2`** (`review-ag-refgone-6.md`): clean on
  everything it ran; the rule-outs, the head's runs and the merged build are still to
  do.

## State at 15:16 by the clock: the owner moved every worker to Fable 5.2 (N-184); agents stay paused

- **The owner, about 15:14: "change all agents who are using models to switch to fable
  5.2".** Decision N-184; `AGENTS.md` ("Who does what") says it now. Every engineer,
  reviewer and by-hand tester is started on Fable 5.2 at high effort or above. An agent
  cannot change its model, so the three stopped Opus engineers are not resumed: a
  fresh agent on Fable 5.2 takes each branch from the notes in `handover/`
  (`refgone2-handover.md`, `close2-handover.md`, `smalls1-handover.md`, with what
  each had changed and not committed).
- **The pause of 15:12 stands** (my reading: the change of model does not lift it).
  Nothing is started until the owner says so. The owner was told.
- **Still running:** the release check of v0.34.2 (a shell task, no agent). When it
  ends its result is recorded and the tag waits for the owner, as the owner was told
  at 15:13.

## State at 17:51 by the clock: the release check of v0.34.2 passed on `bd3727bd`; the tag and every agent wait for the owner

- **The release check, alone on the machine, 15:09 to 17:50, on `bd3727bd`** (`main`
  with `status1` and `close1`; `release-check-v0.34.2.txt`): the build; every
  test compiles; **34 demo scripts passed, 0 did not**; **2500 tests passed, 0 failed,
  8 ignored**; v0.34's demo four more times, 4 passed; the model's crate with the
  solver comparison, 828 passed, 0 failed; the volumes, 39 bodies as recorded; no app
  left running. (v0.34.1's check: 2335 tests, 809 with the comparison.) This is also
  the first whole run of `status1` and `close1` together.
- **Not done, waiting for the owner** (told at 15:13): the tag `v0.34.2`, its
  changelog entry (the title's date; the intro corrected: the "edge called gone"
  repair is not in; the release's known problems, drafted in the scratchpad's
  `v0342-known-draft.md`; one sentence of `close1`'s made exact), the README's status
  line, the grade (it needs a by-hand session on the tagged build: an agent).
- **Agents: paused since 15:12 by the owner, none running.** When the owner lifts it:
  fresh agents on Fable 5.2 from `handover/` (N-184).
