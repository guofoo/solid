# shellwalls1, the commit round: the stop is lifted; go on (message to the Shell engineer), 2026-12-19 (decision N-570)

Your stop was right to make and your reading of it is right: the
scorer mixed the body with the written figure. I re-scored
`round1_base.tsv` and `round1_both.tsv` with the two apart (a body is
right when its raw volume and area agree with hand to 1e-6):

| Route | Bodies right, base → A2 and V5 | Off 0.5 % or more | Off under 0.5 % | Refused |
|---|---|---|---|---|
| final (`new`) | 4,771 → 5,561 | 236 → 172 | 900 → 866 | 1,891 → 1,199 |
| `for_command` | 4,289 → 5,328 | 606 → 498 | 1,011 → 772 | 1,891 → 1,199 |
| `mesh_only` | 3,277 → 4,552 | 603 → 497 | 810 → 772 | 3,107 → 1,976 |

No right body goes off or is refused on any route; four off rows are
refused. Your 104: all right bodies (4.08e-13), all written within one
step, all exact on the base and from triangles now on `for_command`
only; **their final answer is unchanged in 104 of 104** (state,
volume, area, step). What changed is that the command's first answer
is the right body from triangles, written to its doubt, where it used
to wait for the exact one. That is taken.

## The gates for the commits, in place of line 49 to 52 of the last message

1. **The body.** No row whose built body agreed with hand on the
   merged base is off or refused after, on any route.
2. **The final route.** No right final reading changes its state or
   its written figures.
3. **The written figure** is within one step of hand (N-538).
4. No tracked part's and no demo fixture's figure changes.

Reported and not gated, for base and after, by route: how many written
steps are over a tenth of the volume, and over half (I count 291 and
117 on the final route of the base, 406 and 132 after). That is a
fault of its own, named below.

Everything else in the last message stands: the commits as ruled
(N-559), the tests, the stop rule for the round, "done means", the
runs (the engine's whole crate, the model's whole crate, the seven
guards, `tools/gate/volumes.sh`), the hand-back. In the tests' tables
keep the body and the written figure apart as above.

## Two things more

- **Your own programs run at most four threads** (decision N-568,
  the owner's: the number of workers follows the machine's load).
  `base6.binary` ran 25. Give a probe its thread count; do not take the
  machine's number of cores.
- **For the changelog** (yours on the branch): the still-open lines
  for `shellwalls1`, `shellsolid1` and `slabtilt1` go, replaced by what
  the repair does and what it leaves; give in the report what `main`
  writes today for those three cells (your merged base), since the
  lines quote the build before `aboutdigits1`.

## Queued, not for this round

- `coarsestep1`: a figure whose step is a large share of itself
  ("100000 mm³" at a step of 100000 for 50527.158, your cell 1119).
- `flatdoubt1`: a Chamfer between flat faces that is measured to be
  its planes need carry no doubt; a flat Shell built from such planes
  would then be written to the thousandth on every route. You named
  where the doubt enters (`finish.rs:394`–398, `mesh_engine.rs:798`–803,
  `finish_spread.rs:48`–74). A table first, later.
- `shellmass1` and `shellcurve1`, as before.

Hand back `report7.md` in your folder and your last message the same
text.
