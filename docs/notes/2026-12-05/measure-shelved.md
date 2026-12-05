# `measure` is shelved (N-114): the replay of its second round, and the architect's reading

Written at 07:30 on 2026-12-05. The replay is `review-w-replay.md` (the same Codex
reviewer as review W, 05:53 to 07:28); its tables, probes and four named parts are in
`review-w-replay-work/` (the parts end `.solid-measure`), the rest in the scratch
folder under `codex/reviewW/replay/` (6.8 GB with its two builds, not kept).

## The verdict, as it came

> Shelve — `spacing-0.0001.solid` writes `volume 164292 mm3` on the branch and `volume
> 164291.837 mm3` on frozen main. The independent volume is 164291.836732051 mm³.

and: two masses rounded wrong on the branch and right on `main` (47.974 against 47.975 g,
47.474 against 47.475 g), on documents whose density the reviewer chose "within a few
floating-point units of a decimal rounding boundary".

## What N-110 said

One more round; shelved if the branch writes a digit wrong that `main` has right, or
fewer digits. Both happened. **Shelved.** The branch `measure` stays at `a3951c3a`,
unmerged. The worktrees `v018` (the reviewer's) and `v019` (the engineer's) are free.

## What the replay shows beside the verdict

| | |
| --- | --- |
| Quantities compared (volume, mass, area, centre, a face), both builds | 3,346 |
| Written the same | 3,167 |
| More digits on the branch, the reference inside the bound | 165 (164 of them more decimals; none misses) |
| Fewer digits on the branch | 14 |
| Of the 179 that changed: both right / only the branch right / only `main` right | 169 / 10 / 0 at the step each writes; the two masses whose last digit is wrong on the branch are on two further documents, made to sit on a rounding tie |
| The nine findings of review W | 1 to 4 gone; 5 to 9 are `main`'s own |
| The six changed lines of the volumes table | all six nearer their independent integrals |
| Faults put back | each fails rows: 299, 5, 11, 7, 6 (the last two kinds by the route list only) |
| CPU of the volumes table | 217.0 s on the branch, 206.8 s on `main` |

## The architect's reading

- The 14 losses are one cause: the branch widens the kernel's bound whenever two drills
  are close, by an allowance set when the kernel lost slivers up to 5e-4 mm. Ten of the
  14 are honest (1e-5 and 3e-5 apart, where `main` writes a wrong second decimal as if
  exact); four are not (1e-4 apart, where the kernel is right).
- The two masses are a tie: the true mass is 2e-14 above the rounding step, the
  branch's volume is nearer the truth than the kernel's and falls on the other side.
  No formatter gets that right from an interval; a rule is needed for a figure whose
  bound straddles a step (write one digit fewer), and `main` has no such rule either.
- So the way back is two changes of about an hour each, after `kernel1` has merged:
  the allowance down to the kernel's figure (2e-5 mm), and the rule for a straddled
  step. They are not started. The end N-110 stated is kept, because a timebox extended
  when the result is close is not a timebox; the owner may call the measure back.
- **What `main` has wrong on its own** (the replay's findings 5 to 9), and where each
  goes: two bores 3e-5 apart (repaired by `kernel1`'s second round), 1e-5 apart
  (N-111's known problem); a step 1e-5 high and a 0.0002 mm3 notch said to "remove no
  material" (the words piece: the sentence is said only when it is true); the swept
  arc's "about 1580" whose bound misses (the facets' estimator, waiting).
- **Worth taking later, as a piece of its own:** the reviewer's 208 documents and the
  engineer's 452 rows, each with an independent reference, as a test of what `main`
  writes.
