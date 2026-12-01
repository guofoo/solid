# Solid

A SolidWorks-class 3D CAD application, written in Rust on the
[Makepad](https://github.com/makepad/makepad) framework.

**Status (2026-12-01): v0.8 "Sketch tools" is done** (tags `v0.1`, `v0.1.1`, `v0.2`, `v0.3`, `v0.4`, `v0.4.1`, `v0.5`, `v0.7`, `v0.7.1`, `v0.8`). v0.9 "Look inside" and v0.10 "Sweep, loft and draft" are being built; v0.6 "Exact" waits for the owner's kernel decision.
You can draw a sketch on the Front, Top or Right plane (lines, rectangles, circles, with snapping
and typed sizes), extrude or revolve it into a body, cut a hole with another sketch, and edit a
sketch afterwards: the part rebuilds. You can also add primitive solids, move, rotate and resize
them, combine bodies with Union, Cut and Intersect, undo and redo, save and reopen, and export
STL. The four demo scripts pass on a release build. [CHANGELOG.md](CHANGELOG.md) has a step-by-step
how-to and the known problems.

Next: decided after this version is shown (see `docs/ROADMAP.md`).

```sh
cargo build --release --offline -p solid     # needs the Makepad checkout at ../mp/makepad
./target/release/solid                        # or: ./target/release/solid part.solid
./target/release/solid --export-stl part.stl part.solid   # export without a window
for d in demos/*.sh; do "$d" || break; done              # play every demo, hidden, and check it
```

This is the MVP restart of the project in `../solid`. It ships small usable versions every few
days instead of large gated milestones.

| Document | What it holds |
| --- | --- |
| [docs/ROADMAP.md](docs/ROADMAP.md) | The versions, what each lets you do, and its demo script |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | The crates, the modeling interface, the platform |
| [docs/DECISIONS.md](docs/DECISIONS.md) | Decisions and their reasons, including the open kernel decision |
| [AGENTS.md](AGENTS.md) | How we work and the rules for engineers and agents |
