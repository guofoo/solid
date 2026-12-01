# Solid

A SolidWorks-class 3D CAD application, written in Rust on the
[Makepad](https://github.com/makepad/makepad) framework.

**Status (2026-11-30): v0.1.1 is done** (tags `v0.1`, `v0.1.1`). You can add boxes, cylinders,
spheres, cones and tori, select, move, rotate and resize them, undo and redo, and save and
reopen a file. v0.1.1 fixed what an independent code review found. Both demo scripts pass on a
release build. [CHANGELOG.md](CHANGELOG.md) lists what works and the known problems.

Next: v0.2 "Combine" (union, cut, intersect, STL export), in progress.

```sh
cargo build --release --offline -p solid     # needs the Makepad checkout at ../mp/makepad
./target/release/solid                        # or: ./target/release/solid part.solid
./demos/v0.1.sh && ./demos/v0.1.1-checks.sh   # play the demos on a hidden window and check them
```

This is the MVP restart of the project in `../solid`. It ships small usable versions every few
days instead of large gated milestones.

| Document | What it holds |
| --- | --- |
| [docs/ROADMAP.md](docs/ROADMAP.md) | The versions, what each lets you do, and its demo script |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | The crates, the modeling interface, the platform |
| [docs/DECISIONS.md](docs/DECISIONS.md) | Decisions and their reasons, including the open kernel decision |
| [AGENTS.md](AGENTS.md) | How we work and the rules for engineers and agents |
