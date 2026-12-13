# `smalls2`, the round after review AS: the architect's message to the engineer (decision N-261), 2026-12-12

On top of `b2dd2bd4`, same branch, same worktree
(/Users/edwardtan/git/solid-new/.worktrees/tester). Review AS (a Codex reviewer who wrote
none of it) is **not clean**: read it whole first,
/Users/edwardtan/git/solid-new/docs/notes/2026-12-12/review-as-smalls2.md , with frames,
parts and scripts in `review-as-evidence/` beside it and, while this session's scratchpad
lives, the reviewer's own folder
/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-smalls2/ (`frames/`, `parts/`,
`gate/`; read only). No lost work, no changed volume or saved byte; the engine's whole
crate passed (459). What it found, and what is ruled:

## First: what is false, and what is red

**1. The bar cuts only what a marked row holds, and between the pieces it was given.**
- (a) "There is more: select a marked row in the tree to read it" is true only of rows'
  notices. A tool's prompt, a tip and a receipt are never cut and never followed by those
  words. (Circular Pattern's first hover at 900 wide sent the designer to a marked row for
  a tip no row holds, and the once-only tip was used up unseen.)
- (b) The cut is made on the list of pieces the status is built from, before they are
  joined: the receipt, then each row's notice. Never by looking for a full stop in the
  joined text: a row named "West wing. Inner holes beyond mounting slots" was cut after
  "West wing.". The oracle in `bar_fit` is given the pieces too.
- (c) The promise is what is true: **the receipt whole, whatever its length; then rows'
  notices, each whole or not at all, while the bar stays within three lines; then the
  closing words if a notice was left out.** A row's notice is a piece even when that row
  is the one selected ("Selected Sketch 4." is the receipt; what Sketch 4's row says is a
  notice, and its panel shows it whole). Only a receipt longer than three lines makes the
  bar taller, and the changelog says so. The 637-character case at 900 wide is a cell.

**2. For a status of one line, nothing moves.** The status row is as tall as the tag's
whether or not the hint beside it shows (v0.9's step 8: with the hint hidden the canvas
grew two points and the script read an empty string). And the panel's notice box keeps at
least the height it had: it grows for a third line and does not shrink for one, so the
fields under it do not move when a notice of one or two lines comes or goes (Count moved up
17 points).

**3. The demo scripts read the status by what it is, through one function in
`demos/lib`,** not at a fixed point: a status of two lines starts higher, and a script that
reads at 11,789 cannot see it (v0.12). Every script that has its own `status_text` uses the
one function. Expected words that this branch changed by a ruling are brought up to date in
the scripts that hold them (v0.1.1-checks: the radius as typed; v0.3 and v0.5: a typed
circle's receipt). **All 34 demos are run on the final head** (`tools/gate/demos.sh`): this
branch moved what every one of them reads, and five of the twelve the reviewer ran are red.

**4. A rename says the rename.** Return in the Name field of a Hole or a Pattern still
says "Renamed to Corner holes. 4 of 4 holes cut". The repair is on the path Return takes
(the reviewer points at `commands.rs:76`); the cell goes through the field's real exits
(Return, Tab, a click away), for each kind of row that has a count. The cell you wrote
used a helper that goes round that path.

**5. Delete's words on a shared plane.** "and what other parts build on it" is said of a
part only when another part the deletion takes builds on it. Today it is said when any
other part is among the deletions (two independent sketches on one plane: both parts get
the clause). Cells from the routes by which one part builds on another (the list the
model's `delete_table` is generated from), each with and without the dependence, and the
reviewer's `twins`.

**6. A refusal's number is the field's.** "Radius cannot be "-1"; it stays 12.346" beside
a field that reads 12.34567. One function gives the number a field shows, and every
sentence about that field's value uses it, accepted or refused, for every kind of number
field (generated from the list of field kinds).

**7. Two repairs no cell holds.** The reviewer took each out and every test stayed green:
the tree's ellipsis (the cell checks that the caption is truncated and on one row, not that
a sign is drawn) and the panel's line about the run (no test reads `edges_said`; the
model's cell is handed a stock mesh the window does not have). Each gets a cell on what the
window draws; the rule-outs as the reviewer made them (`isolate-out`, `display-out`).

## Then: the panel's line on a part that builds

**8. The panel says how far the fillet runs when the part builds, too.** That was C ("the
panel says what Return will do"), and a designer needs it most before anything has failed:
at r4 on the link four edges are rounded and the panel says "1 edge picked". The count
comes with the build's answer for the row, through the interface, as "4 of 6 holes cut"
does: the engine knows the run when it builds the finish; the app does not work it out and
needs no stock mesh. Chamfer the same. **If that is more than a contained addition to the
answer the engine already gives for a row, stop and tell me what it takes before you build
it.**

## Smaller, in this order, and cut where the hour runs out (say what was cut)

9. A long name and its mark: the ellipsis takes the name and leaves the mark, if the row's
   layout allows it in a contained change (name and mark as two labels); otherwise one line
   of the changelog: a name longer than the tree is wide hides its row's mark.
10. A notice's last sentence ends with its stop (the single missing copy's did not).
11. Narrow windows: if the platform lets the app set a smallest window size, set one at
    which the closing words fit and the canvas keeps its place, and say which; if it does
    not, list it. The platform is not edited.
12. What the reviewer read in the engine and could not show: another trim of the same curve
    counted as picked, and every-edge mode counted as picked. A cell each, or a line saying
    why neither can give a wrong name or width.
13. The changelog piece: the three-line promise as item 1 states it; "nothing else moves"
    as item 2 makes it true; the two-click circle's words with the snapped case; "r5.5
    fails" only with its path named (below); the smallest window.

## Not this branch's

- "2 copies of Hole 1" on a suppressed seed is `seed1`'s to hold (its guard on creation
  receipts). Change nothing for it here; the tree that joins the two branches gets the cell.
- **The link at r5.5 shows two things by two paths, on the tag as on your head:** typed in
  the panel from r4 it is an approximate body of about 19000 mm3 with no failure, and the
  same file saved and opened again is a failed fillet over 20318.584. That is a fault of
  its own (`approx1`, after this batch's repairs). In your changelog piece: one sentence
  under the known problems, with both paths.

## Runs, on the final head (four threads: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`)

All 34 demos; the engine's whole crate; the model's tests you touch; the app's crate
without the three status-table modules (`--skip refresh::tests::health_table --skip
refresh::tests::orders --skip refresh::tests::meanings`), since the bar's check runs in
every test that writes a status; then the notices table by itself; the volumes script.

## Hand back

At most 350 words: items 1 to 8, each with its cell and what fails with it out; the 34
demos' verdict line and the names of any that failed; item 8's seam in a line (what the
answer carries); what of 9 to 13 was done, listed or cut; the runs with counts and
real/user/sys seconds; what you did not run; the head. The rules are as they were: never
`patch` typed (use `git apply` or `/usr/bin/patch`), the app only hidden with private
folders and stopped with `quit`, never `solid --help`, nothing left running.
