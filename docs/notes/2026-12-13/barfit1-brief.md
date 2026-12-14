You are a fresh engineer on Solid, a 3D CAD application in Rust on Makepad. You take one
small piece, `barfit1`, on a branch of that name that already exists for you:

    worktree: /Users/edwardtan/git/solid-new/.worktrees/fixhist   (branch `barfit1`, cut from `main` at `5d63584c`)
    report folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/barfit1/

The rules of the house are at the end of this brief. Read them first; every line binds
you.

It is the fifth round on one class of fault, and by this project's rule it comes to someone
who wrote none of the four before it. You start from the reviewer's report, not from the
author's context. One round is its timebox.

## The bar, and what is wrong with it

At the bottom of the window a bar holds two texts on one line: the **status** on the left
(what the last command said, then what rows of the tree say, then what a worker reported)
and the **hint** on the right (what to do next with the tool in hand). The rulings that
shaped it are decision N-283 in `docs/DECISIONS.md` (read it, with N-272, N-277 and N-301):

- the status comes first: its receipt is never cut while a later piece is shown; a row's
  piece is shown whole or not at all, and "There is more: ..." closes a status that left
  one out;
- the status takes three lines at most, growing upward over the bottom of the view; what
  still does not fit is cut at a word and ends in "…";
- the hint takes what a one-line status leaves of the line, cut with "…", or nothing where
  less than a word's room is left; a status of more than one line leaves it nothing.

All of that is built and merged (`smalls2`, four rounds). Its last review found that **the
fit goes stale**: what the bar shows depends on what it showed before. The reviewer's
report is `docs/notes/2026-12-13/review-as-smalls2-third-read.md`; its cases, each made on
a hidden window:

1. At 640 by 700, Save a part with a long path: "Saved…" sits beside a whole hint. Widen the
   window to 900 and back to 640: the path now fits in two lines. The reviewer's reading:
   `refit_status` fits the status in the width the last hint left it, and `fit_hint` then
   measures the shortened text, so the cut keeps itself.
2. At 900, the part `s4-twofail`, Linear Pattern's Count typed to 7, Plane 1 selected, the
   pattern selected again: "There is more". Widen to 1320 and back to 900: all three missed
   copies are shown.
3. At 1320, a row renamed to 200 letters "W": "Renamed to…" until the window is widened and
   brought back.
4. At 640, with Fillet in hand and before Return: move the pointer over the part
   (305, 397), then off it (120, 156). "There is more: select a marked row…" has become
   "Fillet 1: Extrude 1…", cut in the middle of a notice. The reviewer's reading:
   `part_hover` puts the text back without its pieces. At 900 it is put back right.
5. Open `near.solid` and select its failed Fillet 1 at once: the bar keeps "beside an edge"
   after the row's panel names Line 2. Selecting the row again corrects it. This one may be
   another cause. Look; if it is not the fit, say what it is and leave it.
   A later review saw the same on the link of `approx1`'s table opened with its Fillet at
   5.5, on the flange (Circle 1), and through Open Anyway
   (`docs/notes/2026-12-13/review-ay-approx1-second-look.md`, finding 3).
6. Since then `main` took `savehand1` (Save ends nothing: the tool, its picks and its form
   stay in hand, and one sentence names what is open and not in the file). Its review found
   the fit again, in Save's own words
   (`docs/notes/2026-12-13/review-ax-savehand1-second-look.md`, the finding): at 640 by 900,
   a part with a Fillet, Linear Pattern pressed, the Fillet 1 row clicked, 65 typed, Cmd-S:
   the bar reads "Spacing 65 mm. Saved…" on one line with two lines free; the file's name
   and "Linear Pattern is still open and is not in the file" are not shown. Three times in
   three. A plain Save with a long path shows only "Saved…" on `main` too. The reviewer's
   part and frames: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAX/look2/
   (read only). `savehand1`'s piece of the changelog says under "Still open" that a
   receipt ends in "…" on the third line; here it ends on the first. When your repair
   holds, that sentence comes out; if it does not, it is corrected to what is seen.

Nothing in these is false and nothing is lost: a receipt is cut more than it need be until
the next layout. That is why the branch merged with them listed. They are yours now.

The reviewer's parts, scripts and frames are under
/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-smalls2/read3/ (read only;
copy what you need into your report folder).

## The law

**What the bar shows is made from three things and nothing else: what was said, whole and
in its pieces; the hint; and the bar's width now. The same three give the same lines,
whatever the bar showed before.**

So neither fit reads the other's last result. The status is fitted from what was said
(`status_said`, whole, with its pieces) in the width the whole line has, never from a text
already shortened nor in a width an earlier hint left; then the hint is given what that
status leaves. A pointer's words over a part are a status like any other: they are put in
front of the base's pieces, and when the pointer leaves, the base comes back with its
pieces.

## The code

`app/src/refresh.rs`: `StatusPieces`, `fit_status`, `cap_status`, `App::status` and
`publish_answer`, `refit_status`, `fit_hint`, `hint_room`, `lift_status`; `status_said`
(what was said, with its pieces) and `status_fitted` (the width of the last fit).
`app/src/parts.rs`: `part_hover` and `pick_hover` (`base`, `shown`). `app/src/selection.rs`:
`split_row`, `receipt_row`. The tests of the fourth round, which show how a test measures
text with the window's own labels at a given width: find them from `fit_status`'s and
`hint_room`'s callers under `app/src/**/tests`.

## What to do

1. **The cause, shown before anything is changed.** For cases 1 to 4, log at each of
   `publish_answer`, `refit_status`, `fit_hint` and `part_hover` what goes in (what was
   said, the hint, the width) and what comes out (the text set, the hint's width), and
   name the stored value that is stale in each. Half a page in your report. If the
   reviewer's reading of a case is wrong, say so.

2. **A table that asserts the law, generated from lists.** The lists, made from the code
   and not from this brief:
   - the makers of a status (a command's receipt, a field's answer, Save's words, a status
     with rows' pieces, a pointer's words over a part and their leaving, a worker's report
     added afterwards);
   - the changes of the other two (a hint that appears, changes and goes with a tool; a
     resize narrower and wider);
   - texts by their length at the width in play (under a line, just a line, two lines,
     three, over three; with no row's piece, one, three);
   - the widths 640, 900 and 1320.
   A cell is a short sequence of these that ends in some (said, hint, width). It asserts
   that the bar shows what a bar shows that was given those three at once, with no
   history: the status's text, the number of lines, the hint's width. The rule is asserted;
   nothing is recorded from today's behaviour. Count the cells and say how many fail on
   the merged tree before your repair, by case.

3. **The repair: the smallest that makes the law true.** I expect one function that takes
   the three and gives the status's text and the hint's room, called from every place that
   fits either today, and a hover that keeps its base's pieces. If it comes out otherwise,
   say why. Not to change: any status's words; the rulings above; the ink of a one-line
   status (rows 795 to 804 at 1320 and 675 to 684 at 900 of the frame, as on the tag); the
   view, the camera and what a click picks under the painted lines.

4. **Case 5**, as said above.

If the law cannot be made true without rebuilding more than the fit in `refresh.rs` and
the hover in `parts.rs`, stop and report what it would take. Do not start a larger change.

## Done means

- Each repair's rule-out by a run: with it out, which cells fail.
- **A hidden window** at 640 by 700, 900 and 1320 (the remote client's `resize`, see its
  `help`): cases 1 to 4 replayed, the bar's text before and after the widen-and-return
  equal, a frame of each; case 5 as you found it.
- **Runs** (four threads, one at a time, each waited for): your table;
  `visit::tests::savehand` and `refresh::tests::bar_fit` whole (265 cells record the bar's
  words after a Save: not one may change); the app's whole
  crate with the three status modules skipped
  (`-- --skip refresh::tests::health_table --skip refresh::tests::orders --skip refresh::tests::meanings`:
  they read what was said, whole, and not the bar's label; if you change what
  `status_text()` returns, run them too, about 1 h 40 min); the demos
  `tools/gate/demos.sh demos/v0.12.sh demos/v0.21.sh demos/v0.32.sh demos/v0.34.sh` and
  any other whose script reads the status's label.
- **The changelog:** your piece under `## v0.34.5 (in work, untagged)`, in a designer's
  words; the three items of "Known, not repaired" that you close are taken out of the
  `smalls2` piece's list; what you leave stays listed. Tagged entries are not touched.
- **Your report** (`report.md` in your report folder, and its substance in your last
  message): the head; the cause per case; the table's lists and counts, failing before
  and after; the rule-outs; the window's lines; the runs with their counts; what was not
  run.


---

The rules of the house follow in the prompt as sent: `.worktrees/keep/common-rules.md`, word for word.
