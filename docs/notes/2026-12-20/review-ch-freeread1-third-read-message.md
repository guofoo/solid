# Review CH, a narrow third read: freeread1 (`b1fa2792`) on its trial (`23ee61dc`), 2026-12-20 (decision N-598)

Your second read found the class of N-524 back in two states: (A)
before the history answers and (B) after another failed row is
selected, a sketch no feature uses read otherwise than a used one
(decision N-575, law V (i)). It went to a fresh engineer as a small
branch of its own, `freeread1`, on top of `entryomit1`. This read is
narrow: those two states, in your hands, and one step to each side.
What you held in the first two reads is not read again.

## What changed

Three commits on `freeread1` after the trial you read (`f8af345b`):

- `27447a62`, `app/src/combine.rs` (+20 -11): a
  support is checked against the history requests still outstanding,
  and the waiting sentence takes its reason from the cause's own
  history row, from the display only where that row is absent.
- `2c9aefb3`, `app/src/editor_entry/tests/law_v.rs` (+164) and
  `tests.rs`: two tables, `interim_read` (14 routes, three subjects,
  two stages) and `selection_read` (18 openings, 180 clicks), each
  asserting free against used.
- `b1fa2792`, `app/src/tests/sources.rs`: the tap-count guard's
  number, after the click helper was shared.

The engineer's report: `docs/notes/2026-12-20/freeread1-report-codex.md`,
its tables, take-out diffs and logs in `freeread1-evidence/`. Its
figures: free and used agree in all 28 interim pairs and all 60
shared selection cases; before the repair 11 of 11 held routes named
a feature for the free sketch (A) and 18 of 60 free and 21 of 60
unused-plane readings gave another row's reason (B); your 63
`ch2_routes` readings byte for byte; no worker request added.
**It worked with its sandbox on and opened no window:** the two
observations on your 1b free cell are marked "needs a window" and are
yours.

**You read the trial:**

    trial/freeread1-main = 23ee61dc
      parents: main c6120a35, freeread1 b1fa2792

No conflict. Take it and `main` (`c6120a35`) into private copies as
before; your folder and its rules are as in the earlier reads.

## Asked

1. **Finding A in windows.** Your 1b free cell, three hidden windows
   of the trial as before: what the free sketch's row and sentence
   read from the moment the row appears until rest, beside the used
   cell over the same span. It must not name a feature it is not
   waiting for at any moment you can observe; "(checking)" is what
   the used one shows. Then two other routes of your eight in a
   window each (your list of probes not run had "a window check of
   finding A on routes other than 1b").
2. **Finding B in windows.** After the failed Fillet 1, Shell 1 and
   Hole 1 row is selected, and after Intersect 1 is selected again:
   the free sketch, the used sketch and the unused plane read the
   same reason, the cause's own.
3. **The two take-outs, again by you** (the diffs are in the
   evidence, `without-A.diff` and `without-B.diff`): each alone in a
   private copy, the table's test red with its panic line; restored,
   green.
4. **One step to the side** (your second report's own list: "other
   selections and other features were not tried"): (a) a failed row
   selected that is *above* the cause, and a row that did not fail;
   (b) two failing causes at once, the free sketch waiting on the
   second; (c) Undo and Redo across the selection, and the file saved
   and reopened in each state, bytes compared with `main`'s where
   `main` saves the same document; (d) `main`'s own free-only change
   that you noted (on `two_stocks_fillet200_first_intersect_second`
   the free sketch went from Box 1's edge to Box 2's after Fillet 1
   was selected): what the trial reads there.
5. **The changelog's entry** for this against the windows: every
   sentence true of the trial.

**Runs:** the two table tests of item 3
(`cargo test --release --offline -p solid -- editor_entry::tests::law_v::freeread`)
and your own probes; no module run and no whole crate (the engineer
ran `refresh::`, `editor_entry::` and the seven guards on this head,
and I have recounted its logs: 212, 43 and 43 passed, none failed).
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` for every cargo command and
four threads for any program of yours; one run at a time, in the
foreground. The machine is shared and loaded tonight.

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
then items 1 to 5 with what you saw, the take-outs' lines, every
window's quit confirmed, times from `date`, and every probe you did
not run.
