v0.27 "Exchange in" is merged into `main` and goes to the gate when v0.22 clears it. The
round trip that is byte-identical on its second and third export, and the plain statement
that every foreign-looking fixture is hand-written, are what I needed. The owner has been
asked for real files from SolidWorks. Thank you.

While you worked, two independent reviews of today's versions came back with thirty-four
confirmed faults. Two are in export (a destination replaced after its check; bytes prepared
before a document change and written after it) and three in the file lock. A fresh engineer
is repairing those five now on branch `fixfiles`, in `app/src/export.rs`, `app/src/disk.rs`
and the Save, Save As, Open and export paths of `app/src/main.rs`. You will meet their work
in your merge round. What I want from you is the piece of file handling that nobody has
asked for yet because nobody has lost work yet: **v0.29 "Nothing lost"**.

## In your worktree

You are on a new branch `v029`, cut from `main` (everything tagged so far, v0.22 and v0.27).

## The bigger picture

Solid is about to be put in front of people who will spend an afternoon in it. The first
time it stops (a panic the reviews did not find, a power cut, a force-quit of a window that
seems stuck) and an hour's part is gone, that person is lost to us, whatever else is good.
Every tool they use keeps a copy behind their back and offers it when they come back.
Solid keeps nothing. And every time they start it, they go through the system's file panel
to find the part they closed yesterday. After your version, work survives the app, and the
app remembers what a person was working on.

## Rulings

1. **A recovery copy.** While a document has changes that are not saved, a copy of it is
   written, off the UI thread, soon after each change (coalesced: at most one write every
   few seconds, and one when the app goes idle). It is an ordinary `.solid` file. It is
   never written beside the document and never over it.
2. **Where Solid keeps its own things.** Recovery copies and the list of recent files live
   in the standard place for an application's data for the current user. One environment
   variable, `SOLID_DATA_DIR`, moves all of it. **A scripted run must never touch a
   person's real data:** when Solid is started with `--remote` and `SOLID_DATA_DIR` is not
   set, it keeps no recovery copies and no recent list. Every demo script and test that
   wants them sets the variable to a folder of its own.
3. **A clean end removes the copy:** a Save of that document, and a New, Open or Quit after
   the person has chosen to discard. Nothing else removes it.
4. **After an unclean end, Solid offers it back,** in the window, the way the warning for a
   file open elsewhere is offered (N-053), not in a system dialog: what document, from
   when, **Open Recovered** or **Discard**. It is offered at start, and when a document is
   opened that has a newer recovery copy. Opening the recovered copy gives a document with
   unsaved changes whose Save goes to the original path (or asks for one, if it never had
   one). Discard asks for a second press, as New does.
5. **Untitled documents too.** Work that was never saved has a recovery copy, and each
   untitled document has its own.
6. **Two copies of Solid** do not take each other's recovery copies: one that belongs to a
   running copy is not offered.
7. **It can never stand in the way.** If the copy cannot be written (no space, no
   permission), Solid says so once in the status and goes on; saving, opening and
   everything else work without it.
8. **A build never changes the document and so never causes a recovery write**; only what
   makes the document modified does.
9. **Recent.** A **Recent** button beside Open lists the last ten documents, newest first,
   in the window; a click opens one, through the same path as Open (unsaved changes ask
   for a second press; a file open elsewhere warns). A file that is gone is shown as gone
   and can be removed from the list.
10. **A way to stop without quitting, for the tests.** Under `--remote` only, the remote
    client can tell the app to end at once, as a crash would (no clean-up, no save). The
    rule against `kill` stands; this is the app ending itself. The demo uses it.
11. **The demo**, `demos/v0.29.sh`, with `SOLID_DATA_DIR` in its own folder: a part edited
    and not saved; ended at once; started again: the offer, Open Recovered, the same
    volume, Save to the original path, and the copy gone; the same for an untitled
    document; Discard; a clean Quit leaving nothing; two copies not offering each other's;
    a data folder that cannot be written, and work going on; Recent listing, opening, and a
    file that is gone.
12. **Not in this version:** versions of a document over time, preferences, restoring the
    window's view or selection.

## How to work

- Keep the recovery and the recent list in files of their own; touch `app/src/disk.rs` and
  `app/src/main.rs` as little as you can and name each change, because `fixfiles` is in the
  same functions. In work beside you as well: v0.26 (hole kinds, ribs), v0.28 (the tree),
  v0.25.1 (sketch speed), two rounds of audit repairs, and three more fix engineers.
- Everything else as in your last brief: tests with their neighbours; the demo scripts'
  texts and click places (a new toolbar button: `demos/v0.12.sh` counts them); the
  changelog entry, README lines, a few lines of `docs/ARCHITECTURE.md`; the release checks
  before you hand back (your demo five times, every other demo once, the whole suite;
  `CARGO_BUILD_JOBS=4`); about three hours; and a hand-back that **leads with "Can this be
  merged: Yes" or "No"**, in your last message and in `DIR/report-v029.md`.

The environment rules are the ones you were given. Commit on `v029` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v018
