# chamferabout1, round 4, a go-on: the runs a changed build owes, and three counts (message to the same engineer), 2026-12-20 (decision N-604)

Round 4 is taken as you handed it back at `d86cb939`. I counted your
logs and tables again: the engine 493 passed in 49 result lines, the
app's `finish::` 116, the guards 44, the volumes 39 as recorded, the
take-out 3 passed and 2 failed; on the repaired table 1,040 shown, 144
"did not change", 96 "could not verify", no cutter or volume refusal,
and none of the 80 cases answers differently by place (55 did on the
head before, by my count of your table). I read `f3ff8846` line by
line. The measure about the stock's middle with its own bound, and
the finish's Boolean in the stock's frame as `main`'s Cut and Join
already are (`boolean_in_stock_frame`), are right, and the second is
more than I asked and inside the law.

It is that second change that owes more runs than the round's message
listed: **a Fillet or Chamfer on a body whose box does not reach the
origin is now built in another frame, so the branch changes how a
body is built** (N-522). Nothing is repaired in this go-on unless a
run is red; if one is, find the cause first and say what you did.

## Asked

1. **The model's whole crate** on `d86cb939`:
   `cargo test --release --offline -p solid-model --no-fail-fast`.
   Exit, result lines, passed, failed, ignored, seconds. A red test:
   its name, its panic line, whether it is red on `main` too (your
   private build of `main`), and the cause.
2. **The tracked parts, `main` against your head, from triangles.**
   Every part the model's `every_tracked_part_round_trips` reads
   (its list, not a list of yours), built with the engine's
   triangle route on both builds: shown or refused and the sentence,
   closed or open, the volume and the area to every digit. The lines
   that differ, and for each whether the part has a Fillet or Chamfer
   on a body whose box does not reach the origin. I expect no other
   kind; say so if there is one.
3. **Any raw figure that moved** in item 2 or in a test of yours is
   searched for in the whole repository, `app/` and `demos/` and
   `tools/gate/` included (N-595): `git grep -n -F '<figure>'` for
   its first six significant digits. List the places. Change none
   outside your own tests; they are mine to move at the merge.
4. **The cells left out of `moving_the_part_changes_no_answer`,
   counted.** You sampled 91 and left out two kinds by name, and said
   so. Over all the cells of your three class tables (the 252, round
   3's 140 and this round's 80 cases), each built at the origin and at
   your two other places on the head: how many answer differently,
   by cause: (i) a stock that spans the origin is built where it is
   and the same stock moved is built from its near corner, and the
   platform's Boolean closes one and not the other (`slot_cutout_R4`);
   (ii) the cutter is made in world coordinates before the shift and
   loses its last digits (`prism_60deg_bend` Fillet 1e-7); (iii)
   anything else. For each cell that differs: both answers, and
   whether either is a body shown that is wrong (open, unchanged, or
   outside its written step). Counts and no repair.
5. **The changelog,** under what is still open for this entry, one
   line each, with one example: (i) and (ii) of item 4 as you count
   them; and that Properties' allowance for a finish is still summed
   about the world's origin, so that far from it the written figure is
   coarser than at the origin (your item 7: `7999.99957` at the
   origin, `8000` at 100000 on the diagonal). One commit, the
   changelog only.

## Ruled on your item 7 (nothing to build here)

- No written volume of a flat-sided body is outside its step at any
  of the sixteen places; the half ball's 144 are the comparison's (the
  written figure allows for the facets and is the true half ball's).
- The twelve areas (`2401` or `2410` for `2400.000`, a Fillet of 1e-7
  to 1e-4 on the 20 mm box) are a wrong number on `main` and here: a
  piece of its own, queued (`areabulge1`), measured first.
- The allowance about the world's origin: a piece of its own after
  this branch is on `main` (`spreadplace1`), with your
  `volume_about`.

## How

In the foreground, one run at a time, release, offline,
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; a program of yours keeps
to four threads. **No background task: your round 4 left one, and
its last line was "waiting for 1 background task(s) to finish".** A
run of ninety minutes is waited for ninety minutes in the same turn.
The model's whole crate took another engineer 89 minutes tonight on
this machine.

Rules as before: nothing under `vendor/`, `docs/`, `tools/`,
`demos/` or the platform checkout; no app window is needed and none
is opened; `patch` in this shell fetches from the network (`git
apply` or `/usr/bin/patch`); nothing is pushed.

## Hand back

`report4b.md` in your folder and as your last message: items 1 to 4
with their counts and tables under `round4b/`; the changelog commit;
`git log --oneline d86cb939..HEAD`; times from `date`; every probe
not run.
