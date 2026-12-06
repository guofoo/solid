# Review AE: `step2` before its merge (read-only)

You are a reviewer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. You wrote none of this branch and you start without its author's context. The
branch `step2` repairs a fault found by a designer: a STEP file that Solid itself wrote was
refused by Solid's own read-back ("tessellating face 10: 128 of 255 boundary edges did not
survive triangulation"). The cause was found in the vendored geometry kernel and repaired
there. Its engineer says "Can this be merged: Yes". You read it and run it and you try to
break it. You fix nothing and commit nothing.

Read first, whole:
- /Users/edwardtan/git/solid-new/AGENTS.md (the rules).
- Decisions N-085 and N-109 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md (a kernel
  change is read by the architect in person: that is done, see below; a kernel fault is
  repaired in the kernel).
- In /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/ : `step2-brief.md` (what was
  asked), `step2-handback.md` (the first hand-back, with the cause), `step2-round2-brief.md`
  (rulings A to E). In `../2026-12-06/` : `step2-handback-2.md` (the second hand-back and
  the architect's reading: the kernel diff is read and accepted, the kernel's own 2589
  tests pass with the same names as on `main`).

Setup:
- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v019 , detached at the branch's
  head `c0f91bf0`. Build there (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid
  -p solid-remote-client`). The branch's work is `git log --no-merges main..c0f91bf0`: five
  commits under `vendor/` only, and model, engine and app commits.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAE (make it).
- A frozen build of `main`'s program to compare with:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-bc746045/ (`solid`, `solid-remote`).
- STEP goes out and in **from the command line only**: `<binary> --export-step <out.step>
  <part.solid>` writes a file (with its own read-back check and its words); a `.step` file
  is read by starting the hidden app on it (`--remote <a copy of the .step file>`), or by
  the tests' own way (`crates/model/tests/imported_step.rs`, `step_round.rs`).

"Clean" means: no loss of work, no wrong part or number (a body read from a file with a
volume other than the body written; a good file refused; a bad body accepted in silence),
nothing a saved file loses or changes. Say which findings are of that kind and which are
small.

## What to do, in this order (about seventy-five minutes by the clock)

1. **The fault, by the designer's part.** The lever whose export was refused is named in
   `step2-handback.md` and in the branch's tests (grep `lever` under
   `crates/model/tests/step_seams*` and the first brief). On the frozen `main` build the
   command-line export of a copy of it is refused or leaves the body out, with the
   tessellation words; on your build it is written, and the file read back (hidden app)
   gives the part's volume. Say both outputs.
2. **The repair out, in a private copy** (`git archive c0f91bf0` into your scratch folder,
   its own target; the switch `uv_trim_seam_within_zone_tol` set false where
   `UpstreamFixes` gives its defaults): the engineer's counts are 4 of 12 in the facade's
   first table (`vendor/csg_brep_model/tests/kernel_seam_trims.rs`), 35 of 128 in the
   model's `step_seams`, 1 of 64 in the model's file-read sectors. Yours? Then rule A's
   once-used half alone replaced by the binormal (the pair offered and the binormal
   asked for every once-used edge): 9 of the facade's 112 sector cells, all half turns?
3. **Every body Solid can write, out and back.** The branch's table does it for the
   gate's parts and the samples (to 1e-8 relative). Do it by the command line for parts
   the table does not hold: the three parts of `docs/notes/2026-12-06/by-hand-10/parts/`
   (`link.solid`, `cover-changed.solid`, `plate-changed.solid`), the two of
   `docs/notes/2026-12-06/review-ab-work/parts-p4/`, and ten more of your choosing from
   `docs/notes/` (parts with Holes on round faces, Revolves, Sweeps, Lofts, Fillets,
   Shell, patterns): each volume read back against the volume the window shows for the
   part, on your build and on the frozen `main`. A part `main` writes and reads right and
   the branch does not is a finding that holds the merge.
4. **Files Solid did not write.** Find every `.step`/`.stp` file in the repository
   (fixtures, samples, notes). Each read on both builds: the same volume, the same
   words. A file the branch reads differently from `main`: say which is right.
5. **One step to the side of the table** (bodies made through the document's commands or
   the facade in a test of your own in the private copy, each written with noise as
   `step_seams` does, or by editing the file's numbers): a torus (periodic both ways); a
   sphere; a body of revolution with a spline profile; a cone cut through near its apex;
   a cylinder whose seam line is in two edges; an edge that crosses the seam instead of
   running along it; a full bore and a half bore in one body; a seam 1e-6 and 1e-5 mm off
   (the three cells "still refused" at 1e-7: are the words a person reads true, and is
   the body refused rather than read wrong?). For each: read back exact, the volume
   within 1e-6 relative of the body written, the preview closed; or refused in words.
6. **The read-back's new comparison** (`5b5d50ae`: count of solids, volume and area to
   1e-6 relative): can it refuse a good export (a part of several bodies; a body with a
   very small volume or area; an approximate body, which is not exported exact)? Try
   five. And the export's words (`67d86493`): on a part with one failed feature and on
   one with two, the command line's output names each with its own reason; is each
   sentence true?
7. **The two app expectations changed in the merge** (a Mirror that failed now succeeds,
   by `main`'s `c25a5326`): read them (`git show c0f91bf0`, the merge's own changes): is
   the new expectation what `main` itself expects for that case?
8. **Runs, once each, one at a time**: the facade's suite (`cargo test --release
   --offline --manifest-path vendor/csg_brep_model/Cargo.toml`, as the engineer ran it:
   one of its tests waits out a 900 s limit by design); the model's whole test crate;
   the engine's tests; `tools/gate/volumes.sh` (39 lines; note its CPU time).

If time runs short, 1, 2, 3 and 4 come first.

## Rules that are not negotiable

Read-only: no file edited in the worktree, nothing committed; private copies for faults
put back and for tests of your own. To apply or reverse a diff use `git apply` / `git
apply -R`: **never type `patch`** (in this shell it is an alias that fetches a package
from the network), and never `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`. `../mp/makepad`,
`../mp/relax` and `../solid` are read-only; no network requests, no installs. Offline
builds with `CARGO_BUILD_JOBS=6`; the machine is shared with four other workers: one
heavy run at a time, **in the foreground of your own turn: never leave a run in the
background and end your turn.** After any change of tree, rebuild before a run, and
write the binary's path and its commit at the top of every run's log.

The app is started only in these forms: hidden, `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
folder of yours> SOLID_LOCK_DIR=<a folder of yours> <the binary> --remote <a COPY of a
file, in your scratch folder> > app.log 2>&1 &` (it prints `[makepad-remote] pid=N`;
drive it with the `solid-remote` beside that binary; `solid-remote N help` lists the
commands; the scripts under `demos/` and `demos/lib/` show how text is read; an earlier
reviewer's driver is at
`/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes/w.py`, to copy and
adapt), stopped with `solid-remote N quit` (confirm with pgrep that it has gone), **also
when a probe of yours is stuck: quit the app first**; and the two command-line exports
`--export-step <out> <part>` and `--export-stl <out> <part>`, which open no window.
**The binary has no `--help`: `solid --help`, a bare `solid` or any unknown flag opens a
real window on the owner's screen. Never start it in any other form.** Never kill, pkill
or TaskStop a running app; never touch a `solid` process you did not start. Never press
Open, Import STEP, Save As, Export STL or Export STEP in a window, and never Save a
document with no path. If the session's permission check refuses a command, do not work
round it: list the probe as not run and say what was refused. Build nothing and change
nothing in the shared checkout /Users/edwardtan/git/solid-new . A check that a body is
exact uses the display worker's final answer. Times from `date`. Honest reporting.

## What to hand back

Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAE/review-ae-step2.md , its first
line **"Clean"** or what holds the merge. Then the findings worst first, each with its
kind, CONFIRMED or SUSPECTED, the steps and the file, whether it holds the merge or is
small, and whether `main` has it too; your counts for step 2; the parts of steps 3 to 6
with their volumes out and back; the runs; and every probe you did not run, and why.
Your final message: at most 300 words, the first line the report's first line, then the
findings in a line each, the counts, and the report's path.
