# freeread1: a sketch no feature uses reads as a used one before the history answers and whatever is selected (brief for a fresh engineer), 2026-12-19 (decision N-575)

You wrote none of this code. The branch `entryomit1` (three rounds by
another engineer, two reads by review CH) made one place answer what
a sketch waits for: the model's `Document::failed_support_in`, asked
by the app (law V (h), decision N-524). Its second read holds at rest
in 63 of 63 cells and found the same class in two states the rounds
did not cover. You repair those two, and nothing else.

Read first: the common rules; rows N-524, N-533, N-534, N-546 and
N-575 of the decisions; the reviewer's second report
(`review-ch-entryomit1-report2.md`) and its evidence folder
(`review-ch-evidence2/`: the probe sources `probe-src/review_ch2.rs`
with `ch2_interim` and `ch2_select_other`, the tables `out2/interim-trial2.tsv`
and `out2/select_other-trial2.tsv`, and `out2-main/` for `main`).

## Where you work

Branch `freeread1`, made for you at `f8af345b`: that is `entryomit1`
(`e403bc58`) merged with the `main` of that hour (`f9182407`), the
tree review CH read and built. Commit on it; do not merge `main` in.

## The two faults, in `app/src/combine.rs` on that tree

**A. Before the history answers** (lines 333 to 344,
`checking_input_history`). The function says "checking" only for a
row whose own parent chain reaches a part in the history request. A
sketch no feature uses has no parent, so it never reads "(checking)";
`failed_input` then answers from the display's failures, and for about
two seconds the row reads "(waiting for Fillet 1)" for a Fillet the
history will leave out, where the same sketch with an Extrude on it
reads "(checking)". Eight of eight routes in `interim-trial2.tsv`. On
`main` both read "is gone" there.

**B. After another failed row is selected** (line 360, in
`failure_note`). The Waiting sentence takes its reason from
`self.failures[&cause.id]`, the display's map, which holds what the
display last built. With a failing Fillet, Shell or Hole under a
failing Intersect, selecting that row makes the free sketch read
"Sketch 1 waits for Intersect 1, which failed: The face of Box 1 is
20 mm wide beside this edge…", the Fillet's reason under the
Intersect's name, and it stays so. The used sketch keeps the
Intersect's own reason: its history row has it. Three of six routes
in `select_other-trial2.tsv`. `main` has the same dependence on one
other route (`two_stocks_fillet200_first_intersect_second`, "Box 1
edge" becomes "Box 2 edge").

## Law V (i)

- **(i1)** A sketch or a reference plane with no history row of its
  own reads "(checking)" for as long as the history of a part it is
  supported by is asked for and not yet answered: the reading of a
  used sketch in the same state. It names no feature in that time.
- **(i2)** The reason after "which failed:" is the cause's own, from
  the cause's history row where it has one. The display's map is
  asked only for a cause that has no row.
- **(i3)** What is selected changes no row's state or sentence.

Nothing new is asked of a worker and no job is added: (i1) reads the
request the app has already sent. (f), (g), `jobs_at_opening` (42)
and every sentence a test fixes today stay.

## The round

1. **A table first, before any commit.** The reviewer's two probes,
   widened, each cell free, used (an Extrude on the sketch) and for a
   reference plane with nothing on it:
   - *interim*: its eight routes with a failure and the two-stock
     routes, with the display's and the nested answers delivered and
     the history held; then the history delivered.
   - *selection*: its six routes and `main`'s one, with every row of
     the document selected in turn, the failing ones twice, and the
     sentence read after each.
   Columns: the reading on `f8af345b` as it is, the reading with your
   change, the used reading beside the free one.
2. **Go on if** with your change free equals used in every cell of
   both tables, no used cell differs from today's, the reviewer's 63
   cells at rest (`ch2_routes`) read as today, and `jobs_at_opening`
   and the refresh counts are unchanged. **Stop with the table if** a
   used cell would have to change, or (i1) cannot be had without a new
   request. A difference you can show is `rollwalk1`'s (a rolled-back
   stock, N-533) is listed with its mark and is not a stop.
3. **Commits:** the repair; the two tables as tests beside the law's
   others (`app/src/editor_entry/tests/law_v.rs`), asserting the
   sentences. No changelog line: the branch's entry already says a
   free sketch reads as a used one, and this makes it so.
4. **Done means** each of the two changes taken out alone turns its
   table's test red; show the panic lines; put it back.
5. **Runs,** release, offline, four threads, one at a time: the seven
   guards (`tests::seam:: tests::clocks:: tests::temp_places::
   tests::sources:: tests::new_features:: tests::window::
   tests::demo_lines::`), `editor_entry::`, `refresh::` (about a
   hundred minutes; it holds the order tests that read "checking").
   If you touch a file under `crates/model`, the model's whole crate
   as well.
6. **A window,** if you can open one hidden: the reviewer's 1b free
   cell (`scripts/win_timeline.py` shows how it watched), before and
   after. If your sandbox does not allow a window, say so and leave
   it: the third read does it.

## Hand back

`report.md` in your folder and as your last message: start and end
from `date`; the two tables before and after with counts; the diff's
file list; the take-outs; the runs with exit, passed, failed,
ignored; what you did not run.
