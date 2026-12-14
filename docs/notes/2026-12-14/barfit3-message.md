# barfit3: three small things review BF left (to the engineer of `barfit2`), 2026-12-14

`barfit2` is merged on a clean review (`docs/notes/2026-12-14/review-bf-barfit2.md`;
decision N-333). The review left three small things. You are on a new branch, `barfit3`,
cut from `main` after that merge, in the same worktree (`.worktrees/fixhist`); report
folder `/private/tmp/claude-501/s/283008210176/scratchpad/codex/barfit3/`. Same rules
(four threads; hidden windows only, ended with `quit`; nothing under `vendor/`; never
`patch`; no wait on the clock). It is a short round.

1. **A no-break space is not a place to cut.** `fit_bar` takes any Unicode whitespace as
   the end of a token (`note.match_indices(char::is_whitespace)`). A sketch named
   "Load 1 400 N", the 1 and the 400 joined by U+00A0, ends at "Load 1…" at 14 widths
   between 300 and 640; with U+202F, "2 500" shows as "2…". Law 3 of N-330 says a number
   is never cut, and a no-break space says by its own definition that the line does not
   break there. The cut ends a token only at whitespace that is not a no-break space
   (U+00A0, U+2007, U+202F). The same for the status's own fit if it has the same rule:
   say whether it has.
2. **Cells whose expected text is written by hand.** The review's point 3: the expected
   readout in `bar_fit/readout.rs` mirrors production's token rule and constants, so the
   table cannot see a rule that is wrong in both places, which is how this edge passed.
   Add a small table of literal strings, typed out, not computed: for the three "14"
   documents at their widths, for "Load 1 400 N" with each of the two no-break spaces,
   and for "22.5", "-14" and "Bracket 14" at the width where each is cut: the document,
   the width, the exact text the bar must show.
3. **Two lines no test holds.** In `sketch_ui.rs`, where Finish installs the readout,
   `self.status_fitted = None; self.refit_bar(cx);`: the reviewer took them out and
   nothing failed, because the status written just before already refits. Either take
   them out, or show the route on which they matter and hold it with a cell.

Then: point 1 out again makes the two no-break cells of point 2 fail on content.
`refresh::tests::bar_fit` and `bar_history`, the app's `combine`, `savehand`,
`part_sketch::tests` and `dimensions::tests`; `tools/gate/demos.sh demos/v0.11.sh
demos/v0.21.sh demos/v0.34.sh`; two hidden windows of the release build with the two
no-break names at 640, with frames. In the changelog, the line about a no-break space
under the status bar's "Still open" comes out.

Hand back in at most 250 words in your last message, the detail in `report.md` in the
report folder: the commit; whether the status's fit had the same rule; the hand-written
cells; the put-back; what you did with the two lines and why; the runs with counts and
seconds; the tree clean and nothing of yours running.
