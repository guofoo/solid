# Review AH (draft, starts when `step3` has its last runs and a place is free): `step3`, every fitted edge lies on both its faces

To a fresh reviewer. You are a reviewing engineer on "Solid", a SolidWorks-class 3D CAD
application in Rust on the Makepad framework. You wrote none of this code and start
without its author's context. A repair is reviewed on its branch before it merges
(decision N-101); a review is **clean** when it confirms no loss of work, no wrong part
or number and no false sentence. You change and commit nothing in the repository: you
read, run and try to break. What you find goes back to the engineer.

The branch repairs a kernel fault: an edge fitted where two faces meet (a fillet's rail,
a cut through a round) could lie up to 4.4e-5 mm off its faces, more than the 1e-5 mm a
STEP file states, so a part was left out of an export or read back wrong. The kernel's own
code (`vendor/csg_brep`) has been read by the architect (decision N-085) and is not yours
to review line by line; **yours is whether the claims are true of real parts**.

Read first: /Users/edwardtan/git/solid-new/AGENTS.md (the paragraphs on reviews, "Done
means" and "Checking the running app"); decisions N-109, N-138 and N-141 in
/Users/edwardtan/git/solid-new/docs/DECISIONS.md ; then, in
/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/ : `step3-handback.md`,
`step3-handback-2.md` and `step3-handback-3.md` (three rounds; the third ends with the
architect's own read and names the first probe), and the branch's section of
`CHANGELOG.md` under `## v0.34.2`.

## What you have

- Your worktree, detached at the branch's head `@HEAD@`:
  /Users/edwardtan/git/solid-new/.worktrees/reviewA . Read there; build there
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`);
  leave `git status --short` empty. The change is `git diff main...@HEAD@`.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAH (make
  it): private copies (`git archive HEAD` there, its own target) for putting a repair back
  out, logs, files.
- The engineer's logs: /private/tmp/claude-501/s/283008210176/scratchpad/step3 (`r3-*`).
- The build before the change, frozen:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-5309ecaf (`solid`,
  `solid-remote`).

## What is claimed

@CLAIMS@

## What is asked, in this order

1. **The designer's two parts to STEP, by the command line** (`<binary> --export-step
   <out> <part>`, which opens no window): the link and the changed lever (the model's
   step tests name the files). On the frozen build: what is written and what is said
   ("Left out Part 1 ..."). On the head: the file, its size, and that the model's
   read-back test holds it to the part's volume. Never Export STEP or Import STEP in a
   window.
2. **The table's measure.** `vendor/csg_brep_model/tests/kernel_fitted_edges.rs` holds 664
   real bodies and says how far each fitted edge lies from its two faces. Is the distance
   measured independently of the code that fits the edge (closed forms for planes,
   cylinders and rounds where it can be; what for the rest)? Could it pass with an edge
   off its face (too few sample points; the ends only)? Sample one cell's worst edge
   your own way and compare with the table's figure.
3. **Each repair put back out** in a private copy: the measuring step after the fit
   (`fit_within_tolerance` in `intersect/surface_intersector/p2.rs`: make it do nothing):
   how many of the 664 cells then fail, and do the two STEP tests fail; the switch
   (`fit_to_trace_tolerance: true` at `blend/fillet_geom/p5.rs` made false): the kernel's
   ball-fit test must fail.
4. **The architect's probe: the switch covers one of three ways.**
   `srf_srf_intersection` (`blend/fillet_geom/p2.rs`) tries a plane's own intersection
   (when its first surface is a plane), then the two-point intersection, then the general
   intersector; only the second carries the switch. Make real parts where a round that
   does not fit ends at a corner whose side face is a plane, and one that goes the third
   way if you can reach it: is the refusal the same as on the frozen build, word for
   word ("no room" before the corners, not a failure at the corner)? Then the table's
   refused cells: is each refused for the same reason as on `main`, not only refused?
5. **What a designer meets for what is left.** The changelog lists as known: 18 edges in
   9 cells still over 1e-5 mm (a corner's side-face cut, up to 2.525e-5), the other
   fitter (a fillet along a cylinder cut by a slanted plane, 3.72e-5), and cells refused
   as on `main`. The engineer did not try the read-back for these. Build one part of
   each kind as a document, export it by the command line and say exactly what happens:
   written whole, a part left out with words, or written and wrong on read-back. The
   changelog's sentence must say that.
6. **One step to the side:** a part with many rounds (the tracked knob, the enclosure,
   the pillow): exported on the frozen build and on the head: the same parts written,
   the same volumes on read-back; the CPU time of each export on both (the measuring
   step adds points: the engineer has 892 s against 778 s for the table). A sphere cut by
   a cylinder; a round on a cone; a chamfer beside a round.
7. **The volumes:** `tools/gate/volumes.sh` on the head: 39 as recorded. Three lines moved
   in their last digit against `main` (the two knobs and the knob with a hole): the
   same faces, edges and area?
8. **Runs** (one at a time, in the foreground of your own turn, each written whole to a
   log with the commit at its top; the machine is shared with four other workers): the
   kernel's library tests (2589, by the same names as on `main`); the facade's crate; the
   model's step tests and its `opens_as_main` and `sketch_file_roundtrip`. The engineer
   ran the engine's and the model's whole crates, the app's and every demo on this head:
   do not repeat those unless a finding needs it.

## Rules that are not negotiable

The app is started only as `<binary> --export-step <out> <part>` or `--export-stl <out>
<part>` (no window), or hidden: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of
yours> SOLID_LOCK_DIR=<a folder of yours> <a binary> --remote <a COPY of a file, in your
scratch folder> > app.log 2>&1 &`, driven with the `solid-remote` beside that binary and
stopped with `solid-remote N quit` (confirm with pgrep that it has gone). **The binary
has no `--help`: `solid --help`, a bare `solid` or any unknown flag opens a real window
on the owner's screen. Never start it in any other form.** Never kill, pkill or TaskStop
a running app; never touch a `solid` process you did not start. Never press Open, Import
STEP, Save As, Export STL or Export STEP in a window, and never Save a document with no
path.

**Never type `patch`** (in this shell it is an alias that fetches a package from the
network: use `git apply` / `git apply -R`), nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`.
No network requests, no installs. `../mp/makepad`, `../mp/relax` and `../solid` are
read-only. Nothing is changed in the shared checkout /Users/edwardtan/git/solid-new or
under `docs/notes/`. Offline builds with `CARGO_BUILD_JOBS=6`. If this session's
permission check refuses a command, do not work round it: list the probe as not run and
say what was refused. Times from `date`. Every figure in your report comes from a
command's own output; list every probe you did not run.

## What to hand back

About ninety minutes. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAH/review-ah-step3.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then: the two
parts before and after; whether the table's measure is independent; the counts with each
repair out; probe 4 (the parts you made and each refusal beside the frozen build's);
what a designer meets for each known kind; findings worst first, each with steps and the
saved file; the runs with counts; what you did not run.
