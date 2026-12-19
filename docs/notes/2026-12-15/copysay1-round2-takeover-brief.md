# copysay1, round 2, taken over (brief for a fresh Codex engineer), 2026-12-15

You are taking over a branch in the middle of its second round. The engineer who wrote
it was stopped at 21:51 today and will not come back (decision N-404: every worker is
now a Codex agent). It had committed its repair and was in its last runs; it wrote no
hand-back. **You own the branch from here and you sign for all of it**, the part you
did not write included. A reviewer who wrote none of it reads it after you.

## Where

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/trialA`, on branch
  `copysay1` at `7cb7eb1d`, clean. Commit there, on that branch.
- Your folder: `/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r2/`.
  Write `report.md` there as you go.
- Read first, in the main checkout `/Users/edwardtan/git/solid-new` (read there, never
  edit it): `AGENTS.md`; in `docs/DECISIONS.md` the rows N-367 (the law of a copy's
  name), N-395 (round 1 in), N-397 (the review's findings and the law of this round)
  and N-404; and in `docs/notes/2026-12-15/`:
  - `copysay1-round2-message.md`: **what round 2 was asked. It is your brief now, every
    line of it** (the two findings, the law by construction, the tables, the guard, the
    changelog, the runs, the hand-back). This page only adds where things stand.
  - `review-bp-copysay1-report.md` and `review-bp-evidence/`: the review that found the
    two faults, with its steps.
  - `copysay1-handback-opus.md`: round 1's hand-back (the one maker `RepeatKind::place`,
    the tables, the guard).

## Where the stopped engineer left it

On the branch:
- `f39ef701`, "copysay1 round 2 (N-397)": `crates/model/src/document.rs` (+79),
  `crates/model/tests/copykept.rs` (new, 397 lines), `app/src/patterns/tests/copysay.rs`,
  `app/src/tests/copy_words.rs`, `CHANGELOG.md`.
- `7cb7eb1d`: `main` merged in (the toolbars that wrap, and decisions).

In its folder, `/private/tmp/claude-501/s/283008210176/scratchpad/copysay1/r2/`:
- the tables run red before the repair: `redcount.sh`, `red-*.log`, `kept-red.log`,
  `kept-green.log`, `app-table.log`;
- four take-outs: `takeouts.sh`, `takeout-1-kept.log`, `takeout-1-closure.log`,
  `takeout-1-copysay.log`, `takeout-2-guard.log`;
- the reviewer's two sequences on hidden windows: `win/w9.py`, `win/readings.txt`,
  `win/quits.txt` (four windows, each ended with `quit` and seen gone);
- the final runs at `7cb7eb1d`: `finalruns.sh`, `final/summary.txt`, `final/*.log`.
  Five of nine steps ended: the build; the tests' build; the app's tables and the guard
  (exit 0, 264 s); the model's three table programs (exit 0, 76 s); the engine's whole
  crate (exit 0, 341 s). **The model's whole crate was stopped unfinished** (97 test
  programs had passed, none had failed): that is not a result. The source guards, the
  volumes and the demos had not begun.

None of this is evidence until you have looked at it: a log says what a command printed,
not that the command was the right one.

## What to do

1. **Read the repair as its owner**, against N-397's law and each line of the round 2
   message: where the kept words are written, by which function, and for which holders
   of a pick; the closed list of ways a repeat leaves while a pick on one of its copies
   stays, each with what happens; the three states of saved words; a file that arrives
   with the repeat already gone (its saved words stay, the format unchanged); the guard
   as a tripwire, the colon back, `recovery copy: {e}` on its list. Where the message
   asks for something the commit does not do, do it: the table's cells first, red, as a
   commit of their own, then the repair. Where the commit does something the message
   does not ask, say so in the hand-back and keep it only if you can say why it is right.
2. **Check what was left, do not trust it.** Run the tables on the code before the
   repair yourself and count the red cells; take each repair out alone and see its table
   fail on content, not on a panic or a compile error, restoring the tree each time;
   run the reviewer's two sequences on hidden windows (a grid removed alone with an
   older file's "copy 202"; a renamed repeat, "Locating lugs", removed alone), each with
   Undo, Redo and a save and reopen, every text read whole (`json=1`). You may reuse
   the scripts in its folder once you have read them.
3. **Every final run at your final head**, as the round 2 message lists them, the
   model's whole crate among them (about 100 minutes at four threads on this machine:
   start it as soon as your head is final, as a task you can stop, and do not start it
   twice). The five that ended above are for a head you may change; run them again if
   you commit anything, and say plainly which runs are at which head.
4. **The changelog's piece** says what is true of the build, in a person's words, with
   what is still open.

**Not yours:** the app's whole crate (the architect has it run on your final head; the
run of round 1's head merged with `main` was green: 1,425 passed, 0 failed, 2 ignored,
39 volumes, 34 demos). And not yours now: `removealone1`, the fault that `main` has too
(a finish on the *original* of a repeat fails when the repeat is removed alone).

## Hand back

Your last message is the report, in full, and the same text in your `report.md`: all
that the round 2 message's "Hand back" asks, and first of all **what you found undone
or wrong in `f39ef701` and what you changed**, commit by commit. For each piece of
evidence say whether you made it or checked the stopped engineer's, and how. Then the
head, each run's command, passed, failed, ignored and seconds, what you did not run,
the tree clean, every hidden window ended with `quit` and seen gone, nothing of yours
running. Times come from `date`.
