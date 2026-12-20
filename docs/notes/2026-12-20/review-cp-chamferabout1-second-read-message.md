# Review CP of chamferabout1, a narrow second read: round 3 (`657968e6`) on its trial (`557916ce`), 2026-12-20 (decision N-597)

Your one finding went back to the engineer (decision N-585) and round 3
is in. This read is narrow: the repair of that finding, in your hands,
and one step to each side of it. What you held in the first read is
not read again.

## What changed

Three commits on `chamferabout1` after `6df5f7f8`:

- `50b12de0`, `crates/engine/src/finish.rs`, in `chain_still_on_mesh`
  and nowhere else: the threshold was
  `(0.05 * expected).clamp(1e-5, 1e-2)`; it is now
  `(0.05 * expected).min(1e-2)`, with
  `noise = 1e-11 * coord` (`coord` the largest coordinate of the
  sample, at least 1) and `if thresh <= noise { continue; }`: where
  five hundredths of the set-back is not above the noise of the
  triangles' coordinates, that sample does not refuse.
- `df03d821`, `crates/engine/tests/chamferabout1.rs` (+177): a table
  generated from lists (seven sizes from 1e-7 to 1e-3 mm, Chamfer and
  Fillet, five stocks, both routes: 140 rows) and a check that the
  bent Sweeps' refusals are unchanged.
- `657968e6`, `CHANGELOG.md`.

The engineer's report: `docs/notes/2026-12-20/chamferabout1-round3-report-agy.md`,
with its tables, probes and logs in `chamferabout1-round3-evidence/`.
It opened no window. Its figure for the noise on an unchanged edge is
at most 1.42e-16 times the coordinate, measured up to 100,000 mm.

**You read the trial:**

    trial/chamferabout1-main2 = 557916ce
      parents: main c9d6dfb7, chamferabout1 657968e6

No conflict. Take it and `main` (`c9d6dfb7`) into private copies as
before; your folder and its rules are as in the first read.

## Asked

1. **Your finding again, in hidden windows of the trial and of
   `main`:** the 20 mm box with Chamfer 0.00001 on the edge at
   (10, 20, 20), Fillet 0.00001, both at 0.000001, and the
   three-section loft. Each reads on the trial as it reads on `main`,
   word for word, and the picked point lies where your hand figures
   put it. Saved bytes as before.
2. **The take-out, again by you:** the old line back in a private
   copy; `cargo test --release --offline -p solid-engine --test chamferabout1`
   red, with its panic line; restored, green.
3. **One step to the side, where the check now does not refuse.** The
   report says that on a 20 mm body the check is silent for a Chamfer
   at or under about 5.7e-9 mm at a right angle, and on a 100,000 mm
   body at or under about 2.8e-5 mm. (a) An edge that the finish
   really did not change, at a size in that silent band: what the
   trial shows and what `main` shows; it must not be worse than
   `main`, and the changelog must say what is still shown there.
   (b) A large part (coordinates near 1,000 and near 100,000 mm) with
   an ordinary small finish (0.01, 0.05): an unchanged edge is still
   refused, a changed one still shown. (c) A part far from the origin
   (a 20 mm box placed at 50,000 mm): the same two.
4. **The other side:** the 80 refusals on bent Sweeps and the
   252-cell table are as they were on `6df5f7f8` (the engineer says 0
   differences): sample them yourself, twenty cells of your choosing,
   through the engine's door.
5. **The changelog's entry** against what you saw in the windows:
   every sentence true of the trial.

**Runs:** the test binary of item 2 and your own probes; no whole
crate (the engineer ran the engine's, the app's `finish::` and the
seven guards on this head, and I have recounted its logs: 491, 116
and 44 passed, none failed). `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`
for every cargo command and four threads for any program of yours;
one run at a time, in the foreground. The machine is shared and
loaded tonight.

The app is started only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`,
a file path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended
with the remote client's `quit`; never `kill` or `pkill`; never a
window script under `timeout`; `solid --help`, `solid` alone or an
unknown flag opens a real window on the owner's screen. Never Open,
Import STEP, Save As, Export STL or Export STEP; never Save on a
document without a path. `patch` in this shell fetches from the
network: `git apply` or `/usr/bin/patch`.

## Hand back

Your last message is the report and its only copy: clean or not clean
by the measure (no loss of work, no wrong part or number), first;
then items 1 to 5 with what you saw, the take-out's lines, every
window's quit confirmed, times from `date`, and every probe you did
not run.
