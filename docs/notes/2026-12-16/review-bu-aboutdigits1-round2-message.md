# Review BU, second read: aboutdigits1, stage 2, round 2 (message to the Codex reviewer), 2026-12-16

Your first report ("Not clean — valid Shells refused and positive measurements
displayed as zero") went to the engineer as decision N-425. Its round 2 is in the
same worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/trialB`, clean,
`aboutdigits1` at `3c953d5b`, nine commits on the `ee7e753b` you read). This
read's report is `report2.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-aboutdigits1/`.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/DECISIONS.md`, rows N-425 (laws D (e), H (b), H (c), as ruled from your
  report) and N-433 (round 2 in, and what I read myself).
- `docs/notes/2026-12-16/aboutdigits1-stage2-round2-message.md`: what the
  engineer was asked.
- `docs/notes/2026-12-16/aboutdigits1-stage2-round2-handback-codex.md`: what it
  built, its tables with what was red before, its five take-outs, its windows,
  its runs, and what it says it did not prove. Its scripts and scans are in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/aboutdigits1/`.

## The laws you are judging against

**Law D (standing).** Every figure written about an approximate body is within
one written step of the true value; the step is the smallest power of ten not
smaller than twice the doubt, never finer than 0.001.

**Law D (e) (N-425).** A figure its doubt leaves without a digit is withheld, and
one place decides: a measure that cannot be nothing (a volume, a mass, an area, a
side, a face's area, a selection's total) is withheld when it rounds to 0 at its
step; a centre coordinate is withheld when its step is not smaller than the
body's size on that axis; a coordinate that keeps a digit is written. As built:
`Bounded::readable` in `crates/engine/src/digits.rs`, reached through
`fields::measure_text` and two direct callers, held by the source check
`tests::seam::every_bounded_writer_has_a_digit_table`.

**Law H (b) (N-425).** The Shell's closure check refuses only what is open: exact
pairs are found before anything is welded; the weld's reach is a share of the
body's size; the same answer at ×0.01, ×1 and ×100. As built:
`crates/engine/src/shell/closure.rs`.

**Law H (c) (N-425).** When the selected feature failed, the bar names the body
whose figures the panel shows.

**Decided, and not a finding by itself:** a mesh finish's doubt is its whole
change, so its figures are crude ("about 1000 mm²" for 508.28 is within one step
and stays); the exact Shell's low last digits, the Chamfer rule and the short
ends are `main`'s and listed.

## What I ask of this read

1. **Your three findings by your own steps**, on both routes where there are
   two: the four closed Shells (hand 0.00015264 and 0.00012432 mm³) build and
   what the panel says of them; `Face.solid`'s top face and the selection total;
   the centres of `flat-0.05-big`, `round-2-second`, `round-1-filcirc`,
   `round-1-lin40`; the bar on eight fresh selections of the refused Shell.
2. **Each repair put back** (five take-outs are listed): yourself, each alone.
3. **One step to the side.**
   - *A closure check that now accepts what is open.* This is the direction that
     makes a wrong part. I read `closure.rs`: only unmatched edges reach the weld,
     a collapsed unmatched edge refuses, a T is compared by intervals, a line
     touched by more than two triangles must close sheet by sheet. The engineer
     says it did not prove general validity. Try to get an open or wrong skin
     past `closed` and then past `check_volume`, by private meshes and, where you
     can, by a real document: a missing triangle; a slit just inside and just
     outside the reach at three scales; a rim whose two sides differ by more than
     the reach; a T with a gap; a fin (one edge used three times); a triangle
     used twice; a reversed patch; two closed skins touching along a line with a
     third open sheet on it; a large body (1,000 mm and more, where the reach is
     no longer tiny beside a real small feature) with a real edge shorter than
     the reach on an unmatched seam.
   - *A closure check that still refuses what is closed.* Other stocks than Box
     and Loft (Revolve, Cone, a filleted Box, a patterned body), one to three
     openings, at ×0.01, ×1, ×100, both routes; your corpus of 143 tracked and
     216 generated documents against your own first-read results.
   - *Its cost.* The weld reads every triangle when any edge is unmatched. On the
     largest Shell you have: CPU time or counts of the check at `ee7e753b` and at
     head (never the clock).
   - *A figure written by another road.* The guard reads source text. Look for a
     figure about an approximate body that reaches the screen, the bar, a
     receipt, the tree, a tooltip, Measure, a section's readout or a saved file
     without `measure_text`: say each you find and what it wrote.
   - *The rule's edges.* A value exactly at half a step (0.0005; 500 at a step of
     1000; 5 at 10); a negative coordinate; a span exactly the step; a body far
     from the origin (a small part at X = 1,000); a turned body, where the
     engineer says the box's projection can exceed the true width: find a
     coordinate that is written because of that and check it against law D.
   - *Withheld too much.* An exact body of ordinary size reads as on `main`, to
     the digit: your first read's exact figures (1,098) by sample, the demos'
     parts, `samples/plate.solid`. Say every place where the panel now says
     "unavailable" for an **exact** body and what `main` wrote there (a side of
     1e-7 mm; a volume under 0.0005 mm³): I want the list, with the words as a
     person reads them, mixed centres included ("(1000, unavailable,
     unavailable)": read the panel whole at 1320, 760 and 483 points).
   - *Law D still holds.* The engineer did not repeat your independent
     measurement matrix. Repeat enough of it that you can say so: every figure
     **written** at head within one step of your hand figure, and none written at
     `ee7e753b` within a step that is now withheld without reason.
   - *The bar's name.* A failure that is not a Shell's (Fillet, Chamfer, Cut);
     selected from the tree and from the canvas; after Undo and Redo; a hidden or
     nested selection; **a document with two bodies, the failed feature on one
     and the other on screen: does the bar ever name the wrong body?**; at 483,
     760 and 1320 points, what gives way. The engineer says this repair is on a
     path shared with `main` (eight of eight missing there): confirm on your
     `43b8f981` build.
4. **What the tables prove.** For the digit table and the openings-and-scales
   table: where each expected reading comes from (a hand figure, a reference
   build); what a cell would not catch.
5. **The changelog** against the build: what it says of withheld figures, of the
   coarse allowance, of what stays open.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid-engine --no-fail-fast`
- `cargo test --release --offline -p solid-model --no-fail-fast` (the model's
  crate builds Shells through the engine, whose answer changed; the engineer did
  not run it; one run, as a task you can stop, about two hours)
- `cargo test --release --offline -p solid -- mass_properties:: measurement:: finish:: features:: patterns:: refresh:: health:: parts:: fields:: selection::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/volumes.sh`
- the demos of your first read

Not yours: the app's whole crate and every demo on the head merged with `main`.
That run is made after your read.

## Your report

First line: **"Clean by N-101"** or **"Not clean"** with the class of what you
found (N-284). A review is clean when it confirms no loss of work and no wrong
part or number. You judge this branch against the laws above (N-322): what `main`
does too is listed apart, with the build you saw it on. Then: findings, each with
the steps, what was shown and saved, the hand figure, what should have been; what
held; the take-outs with their failing lines; what the tables prove; the list of
"unavailable" on exact bodies; the runs as a table (command, exit, passed,
failed, ignored, seconds); every probe you did not run; the windows counted, each
ended with `quit` and seen gone; the tree clean. Times from `date`. Your last
message is the report in full, the same text in `report2.md`.

## Rules (unchanged; the ones that bite)

- You change nothing in the worktree: no commit, no edit left behind. Private
  tests and builds live in your folder or in an archive of the head with a target
  of its own (your `base` and `mut` folders may be reused).
- The app is started only hidden and private: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
  file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of its own. The `solid` binary has no
  `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on
  the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export
  STEP, and never Save a document with no path.
- End every window with the remote client's `quit` and see it gone; never `kill` or
  `pkill`. Other `solid` processes on this machine are not yours.
- No sleep as a wait. A run of more than a minute is a task you can stop, never
  detached.
- About 550 shell aliases: never type `patch` bare (`git apply` or `/usr/bin/patch`),
  no short bare word as a command or a helper's name; in zsh `"${b}:path"` and quoted
  globs.
- No web request. No installs.
