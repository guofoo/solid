# Brief: v0.6 "Exact": the restored kernel behind the modeling interface

## The bigger picture

"Solid" is a SolidWorks-class 3D CAD application in Rust on the Makepad framework, built
MVP-style: small versions a person can actually use, each shown to stakeholders. Tagged so far:
v0.1 to v0.5 and v0.7 to v0.10.6 (solids, booleans, sketches with constraints, extrude, revolve,
fillet, chamfer, shell, hole, patterns, mirror, section view, measuring, sweep, loft, draft).

Every body so far is built by Makepad's mesh graph. Curved faces are facets, volumes are a
little off, fillets and shells are fragile enough that we wrote some of them ourselves
(decision N-031), a hole that touches its plate's edge cannot be built at all, and a face or an
edge has no identity: a pick is remembered as a point (N-019), so a fillet can jump to another
edge after a large edit.

On 2026-12-01 a trial showed that the exact B-rep kernel Makepad removed from its tree can be
restored and builds every test solid exactly, and the owner approved bringing it in (N-035).
**You bring it in, behind the engine interface.** After you, another engineer gives faces and
edges lasting names on top of your work (v0.6.1). Right now other engineers are adding features
in `crates/model`, `crates/viewport` and `app/` on other branches.

What a person must notice: numbers are exact, round things are round, fillets and shells stop
failing, things the mesh engine could not build now build. What they must never notice: an
earlier demo breaking, the window stalling, a body that used to build and now does not.

I am the architect. The rulings say what must be true afterwards; how is yours. If a ruling is
wrong against the code, tell me what you found instead of working around it.

## Where things are

- You are in a git worktree on branch `v06`, cut from `main` (v0.10.6).
- Read first: `AGENTS.md`, `docs/ARCHITECTURE.md` (the seam), `docs/DECISIONS.md` (N-004,
  N-005, N-019, N-030, N-031, N-035 and the section "The kernel" with the trial's table),
  `docs/ROADMAP.md` (v0.6), and the known problems in `CHANGELOG.md` that name the mesh engine.
- The trial: `TRIAL_REPORT` (path at the end) and the trial's worktree
  `.worktrees/v06-kernel` (read-only for you; it is on a much older base, v0.3). In it,
  `crates/kernel-trial/restored/csg_brep` is the kernel (608,000 lines of Rust, Apache-2.0, no
  dependencies, 2,588 tests) and `restored/csg_brep_model` its modeling facade, which plugs into
  the platform graph's `BrepEngine` and already carries the +58/−15 line repair that fits it to
  today's platform. `crates/kernel-trial/src` and `tests` show how the ten solids were built
  and measured and how faces and edges were named.
- The seam is `crates/engine`: a `Solid` goes in, a `Mesh` comes out; `MeshEngine` implements
  it and `Worker` runs it off the UI thread. The engine's own builders (the exact shell for
  flat-faced bodies, the straight fillet, the mitred sweep, the ruled loft, the draft) are
  there because the platform's mesh operation was wrong.
- The platform is Makepad at `../mp/makepad` (read-only; never edit).

## Rulings

1. **Where the code lives.** The two restored crates go to `vendor/csg_brep` and
   `vendor/csg_brep_model`, copied exactly as they are in the trial's worktree, with their
   LICENSE, NOTICE and ATTRIBUTION files. They are not workspace members (exclude them), so
   `cargo test` at the root does not run their tests; `docs/ARCHITECTURE.md` says how to run
   them. **Your first commit is the vendored code alone, untouched**, so that every later
   change to it shows in git. Change vendored code only where you must, each change small and
   listed in your report. Only `crates/engine` depends on it. No kernel type crosses the seam.
2. **One engine for the app.** `crates/model`, `crates/viewport` and `app/` keep asking for a
   `Solid` and getting a `Mesh`; their code does not change for this version (a small additive
   field on `Mesh` is fine). The exact path is tried first. A recipe it cannot build (a kind it
   lacks, an error, a panic inside the kernel) is built whole by the mesh path as today. The
   `Mesh` says which path built it, for tests and logs. `SOLID_ENGINE=mesh` in the environment
   forces the old path everywhere: it is the way back and the way to compare.
3. **What a `Mesh` carries on the exact path.** Everything the app reads today: triangles and
   normals, the edges drawn in the shaded-with-edges display, face and edge membership and
   info for picking, bounds, volume, area, centre. Faces and edges come from the body's true
   topology: the wall of a cylinder is one face, a fillet is one face, and a smooth seam is not
   an edge to draw or pick. Volume, area and centre come from the exact body, not from
   triangle sums. On screen a round thing is at least as smooth as today, and no frame takes
   longer than today because of triangle counts.
4. **Picks.** A stored pick stays a point, with a normal for a face, in the body's frame
   (N-019: names are the next version, not this one). On the exact path it is resolved against
   true faces and edges. Every existing file, sample and demo builds its features on the same
   edges and faces as before.
5. **Kinds.** The aim is every `Solid` kind on the exact path, in this order of value:
   primitives and placement, booleans, extrude, revolve (also about a drawn axis), fillet,
   chamfer, shell, hole, mirror, pattern, drafted extrude, sweep, loft. Where the kernel does
   a thing right, the engine's own mesh builder is not used on the exact path (it stays for
   the fallback). For each kind, your report says: exact, or falls back and why. This is a
   one-day version cut thin: when a kind fights you for more than about half an hour, let it
   fall back, write down what you saw, and go on.
6. **A hole that touches its plate's edge extrudes** (the known problem of v0.10.6: a sketch
   whose circle touches or crosses its rectangle's side). Find where today's refusal is made
   and let the exact path build it; the mesh path keeps its refusal.
7. **Never worse.**
   - Threads: all kernel work runs on a worker, never on the UI thread, and that includes every
     other thread that evaluates today (the section worker, measuring, export). The kernel
     needs a large stack (the trial reserved 1 GiB of address space): give each such thread
     what it needs and say what you chose.
   - A panic or an endless loop inside the kernel must not take the app down or hang it: a
     panic is caught at the seam and that recipe falls back; say honestly what a hang would do
     and whether anything can bound it.
   - A superseded build stops at least between kernel operations. Say what cannot be
     interrupted and the worst case you measured.
   - Speed: time the bodies of the ten demos and the four samples on both paths. Nothing a
     person drags (a size, a sketch point with a body above it) may become noticeably slower:
     where the exact path is more than three times slower and over 50 ms, report it with a
     proposal.
   - The limits of N-030 still hold.
8. **Files.** No change to the file format in this version.
9. **Earlier demos.** Every script in `demos/` passes on the exact path. They pin numbers
   (volumes, areas, triangle counts) that change legitimately with exact geometry: change the
   expected text only, as little as possible, and list each with its old value, its new value
   and the formula that says the new one is right. A number that moves away from its formula
   is a fault, not an update.
10. **The v0.6 demo**, `demos/v0.6.sh`, in the style of the others and checked on the hidden
    window: a cylinder of radius 3 and height 20 reads π·9·20 = 565.487 mm3 to the digits the
    app shows; a 20 by 12 by 16 box with every edge rounded at 1 mm reads 3800.136; the same
    box shelled at 1 mm with its top open reads 1068; a plate with a hole on its edge builds;
    the four samples open; `--export-stl` writes a closed STL from an exact body; with
    `SOLID_ENGINE=mesh` the cylinder reads its old value (so the switch is proven).

## How to work

- Other engineers are changing `crates/model`, `crates/viewport` and `app/` right now, and
  adding small things to `crates/engine`. **Add, do not rearrange**: the exact path lives in
  new modules; existing files are touched only where it is hooked in; no reformatting, moving
  or renaming.
- Tests where the logic lives, named as sentences, each seen to fail for the right reason
  first: every kind against its formula on the exact path, the fallback, the panic guard, the
  switch, picks resolving to the same edge and face as before on the demos' bodies. The
  trial's ten cases become permanent engine tests.
- Never weaken or delete an existing test to get a pass. A test that pins a mesh-path number
  keeps doing so on the mesh path.
- Look at the result on the real window before you say it works: grab frames of a filleted
  box, a shelled box, a revolved ring, the bracket sample, with edges on, and look at them.
- Check with `CARGO_BUILD_JOBS=5 cargo build --release --offline -p solid -p solid-remote-client`,
  `CARGO_BUILD_JOBS=5 cargo test --release --offline`, and
  `for d in demos/*.sh; do "$d" || break; done`.
- Write the v0.6 entry at the top of `CHANGELOG.md` in the style of the entries there, with
  its known problems. Add the two paragraphs `docs/ARCHITECTURE.md` needs (the exact path, the
  vendored code). Leave `README.md` and `docs/ROADMAP.md` to me.
- Commit as you go on your branch, in steps a reviewer can read.

## Report back (your final message, also written to `REPORT`)

Lead with what state the branch is in: can it be merged and tagged as v0.6, yes or no. Then:
each ruling, done or not, with its test; the table of kinds (exact, or falls back and why);
every change to vendored code; every change to a demo script's expected text with old value,
new value and formula; the timing table for both paths; binary size and clean build time
before and after; threads and stack sizes; what a kernel hang would do; anything you added to
the seam's API; the test command with pass and fail counts; the demo scripts' results; known
problems. Then what the next engineer needs for lasting names: what the kernel gives for a
face's and an edge's identity, what survived an edit in your hands and what did not. Do not
paste source.

TRIAL_REPORT = /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v06-kernel/report.md
