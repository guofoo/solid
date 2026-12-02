You are reviewing code for "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad framework. It is built MVP-style: small versions a person can use. In the last five hours seven engineers, each in a worktree of its own and all at the same time, built eight versions on top of v0.14.5 and merged them one after another, most of them through one or more merge rounds with conflicts of substance:

- v0.15 "On the face": a sketch on a face keeps its face's name and a reference to its support body, follows the face, and Extrude on it wraps that body (N-057).
- v0.16 "History": a failed feature passes its body on; Roll Back shows the part before a feature and a feature made then goes in there; one operation wraps the body shown (N-050). It merged five times.
- v0.17 "Outlines": a sketch's outlines are found from its curves; a side can be deleted and redrawn (N-049).
- v0.18 "Exchange": STEP export, our own AP214 writer over the exact bodies (N-052).
- v0.19 "Everyday": the model view without perspective, a reader for units and sums in every numeric field, an OS lock and a warning for a file open in another copy (N-053), a linear pattern along a named edge (N-054).
- v0.20 "Measure and mirror": a mirror across a picked face, a circular pattern about a picked axis, Measure between edges and axes, density and mass (N-058).
- v0.21 "Enclosure": an exact Shell of rounded and composite bodies, with a change in the vendored facade (N-060).
- v0.24 "Planes": reference planes as items that follow faces; sketches, mirrors and the section on them (N-059).
- and a round of small repairs from a code audit (the engine's worker, the vendored facade's job queue).

I am the architect. Every version was checked by its own engineer with tests and on the real window, and twenty-two demo scripts and about 1,100 tests pass on the merged tree. That is exactly the state in which three earlier reviews found twenty faults each. Nobody who did not write this code has read it. I want that look from you, in **about forty-five minutes, the worst first**: what loses a person's work or a file, what silently makes a wrong part or shows a wrong number, what hangs or crashes, and what a merge quietly dropped.

Form your own view from the code, not from what its comments, tests, reports or changelog claim.

Where things are (you are in a git worktree of the project, on a branch of your own cut from `main` at the commit that holds all of the above; everything is committed):
- README.md, AGENTS.md, docs/ARCHITECTURE.md, docs/DECISIONS.md (N-045 onward), CHANGELOG.md (the top eight entries; their known problems are known: do not report those again). Read these first, quickly.
- To review: crates/engine/src, crates/model/src, crates/viewport/src, app/src, and the changed facade files under vendor/csg_brep_model/src. Do not review the kernel under vendor/csg_brep.
- `git log --oneline --merges v0.14.5..HEAD` shows the merges; `git diff v0.14.5..HEAD --stat -- crates app vendor/csg_brep_model demos` the size of it.
- The platform is Makepad at ../mp/makepad (read-only; never edit it).

Rules: this is a read-only review of the product code. Do not change any file under crates/*/src, app/src, vendor, demos or docs, and commit nothing. You may add throw-away test files to prove a finding (say where they are, and remove them before you finish) and run `CARGO_BUILD_JOBS=4 cargo test --release --offline`. You run with the sandbox off, so you can also prove a finding on the real app: build with `CARGO_BUILD_JOBS=4 cargo build --release --offline -p solid -p solid-remote-client`, start it only with its window hidden (`MAKEPAD_HIDE_WINDOWS=1 ./target/release/solid --remote <file>`, which prints `[makepad-remote] pid=N`), drive it as the demo scripts do, and stop it with `./target/release/solid-remote N quit`. Never use kill or pkill, and leave no process behind. Never press Open, Save As, Export STL or Export STEP, and never Save on a document without a file: each raises a native panel on the owner's screen. Edit files only in your worktree and in OUT_DIR. No network. Six engineers are building other versions on this machine in other worktrees: do not read their work, and expect the machine to be slow.

What I want back, written to the file REVIEW_OUT (path below) and also as your final message:
1. Findings, most severe first. For each: file and line, what is wrong, and a concrete scenario (what the user does, what happens instead of what should). Mark each CONFIRMED (you showed it with a test or on the window, or can show it from the code beyond doubt) or SUSPECTED (say what would confirm it). Say which version it belongs to, or which merge. Severity: data loss or corruption, crash or hang, wrong geometry or wrong numbers shown, wrong behaviour, cosmetic.
2. Places where the architecture's rules are broken: the UI thread blocked by modelling work; a kernel type reaching the model, the app or the view; the app looking inside a name instead of asking the engine or the document; a build changing the document, marking it modified or adding an undo step; modelling rules written in `app` that belong in `model` or `engine`.
3. At most eight suggestions for tests that would catch the most likely regressions.

It is fine to say "I found nothing wrong in X". Do not pad the list, and do not report style.

