# loftmatch1, round 5: an addendum to the round's message, 2026-12-20 (decision N-594)

The round's message (`docs/notes/2026-12-19/loftmatch1-round5-message.md`,
decision N-549) was written at noon on the 19th and has waited for a
place since. It stands as written. `main` has moved under it, and that
changes the first step and answers part of the round's first question.

## First: `main` in

`git merge-tree` of `main` with `279cee0a` conflicts in two places.
A conflict with substance goes to the engineer who wrote one side,
with the other described.

- **`crates/engine/src/finish.rs`**, before `blend`: `main` has a new
  doc comment on `blend` ("The second result says whether the finish
  needs a shape allowance beyond its facets…"); you have a new
  function, `carried_picks`, at the same place. Both are kept.
- **`crates/engine/src/mesh_engine.rs`**, where a finish is built:
  `main` has `let (node, uncertain) = crate::finish::blend(graph,
  source, &mesh, edges, *size, round, stop)?;` and, two lines on,
  `if uncertain { picks.spread.blend(&mesh, &result, change); }`; you
  have `let edges = crate::finish::carried_picks(..);` and `blend`
  called with `&edges`, returning the node alone. Both are kept: the
  carried picks go into `main`'s `blend`, and its second result is
  used as `main` uses it.

`main`'s side is `aboutdigits1` (merged on the 19th at 16:16, decision
N-412) with `copysay1` and the first batch after it. Its tests stay as
they are.

## The round's first question, partly answered by `main`

You were asked first where a finish's doubt is made on the head and
how a term added there reaches the written figure. On `main` it now
has a place of its own: `crates/engine/src/finish_spread.rs`,
`FinishSpread { volume, area, span }`, filled by
`picks.spread.blend(stock, result, change)` in `mesh_engine.rs` when
`blend` says the finish is uncertain, carried on the facets
(`f.finish = picks.spread`), part of the mesh cache's key, and read
in `crates/engine/src/digits.rs` (the volume's doubt, the area's
error, each span). Measure on the merged head what the round asks
(each route, and that an exact final answer carries none of it), and
say what `main`'s spread already gives at the ends where your wedge
is left: if it already bounds the wedge, law J (f) is met by `main`
and the round says so with the cells; if it does not, the wedge's
term goes **into `FinishSpread`**, where the finish's doubt is made.

**Not in `digits.rs`,** where the doubts are combined: `sweepdoubt1`'s
round 3 is changing those lines this night for a bent Sweep's doubt,
and two rounds in one expression would meet again.

## Otherwise as the message says

Its gates, its runs (the engine's and the model's whole crates, the
volumes, the seven guards), its rules and its hand-back. Add to the
hand-back: the merge commit and how each of the two places was
resolved, as a diff; `main`'s tests of a finish's measures digit for
digit on the merged head. One test of the model's crate,
`exact_profiles`' resized pillow blocks, times out on a busy machine
on `main` too: if it is red, rerun that binary alone and report both.
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; one run at a time, in the
foreground.
