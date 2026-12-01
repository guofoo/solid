# Decisions

Short on purpose: one row per decision that changes what is built or how. Newest last.
Decisions of the old project (`../solid/docs/DECISIONS.md`, D-001 onward) no longer bind unless a
row here keeps them.

| ID | Date | Decision | By | Why |
| --- | --- | --- | --- | --- |
| N-001 | 2026-11-30 | The project restarts in `solid-new` as MVP-style development: small usable versions, each shown to stakeholders, features added as needed. | Owner | The old plan took 17 days to reach view-only samples and a sketcher; its second milestone was on its ninth gate night. |
| N-002 | 2026-11-30 | The stage gates are dropped: no 95/100 grading, no three reviewers, no gate nights, no requirements trace. A version is done when its demo script works on a release build. | Owner (direction), architect (mechanism) | The gates, not the code, were what made progress slow. |
| N-003 | 2026-11-30 | A lean new codebase sized to the MVP. Old code is borrowed piece by piece when a version needs it, not forked whole. | Owner | The old workspace (about 377,000 lines, 30 crates) is built for the full design and its UI crates cannot be separated from its document stack. |
| N-004 | 2026-11-30 | Modeling goes through our own interface. Its first backend is Makepad's mesh-based solid graph (`makepad-csg-graph`). The exact kernel is chosen at v0.6 from: (a) restoring the B-rep kernel Makepad removed, from Makepad's git history; (b) the old project's own kernel; (c) whatever the platform offers by then. | Architect proposed, owner approved | See "The kernel" below. |
| N-005 | 2026-11-30 | Old decisions D-002 (own kernel only) and D-008 (clean-room: no third-party kernel code) are set aside. Platform libraries may be used freely. Bringing in any other third-party code still needs the owner's approval. | Owner | Speed to a usable product comes first. |
| N-006 | 2026-11-30 | Kept from the old project: Rust on Makepad; platform checkouts are read-only; no installs and no external crates without the owner's approval; commits stay local, nothing is pushed; no personal or project details in web requests; failures are reported as failures. | Architect | Cheap to keep, and none of them slowed the old project. |
| N-007 | 2026-11-30 | The old repository `../solid` is read-only reference. Its running gate night is not protected by this project. | Owner | "Old run no longer matters." |
| N-008 | 2026-11-30 | The owner reviews the plan before any product code is written. Reviewed and approved the same day: the kernel proposal (N-004), v0.1's scope and timebox, and the platform update policy (N-009). | Owner | |
| N-009 | 2026-11-30 | The owner updates the Makepad and Relax checkouts between versions, not in the middle of one. After each update the demo scripts are rerun and the revisions recorded in `ARCHITECTURE.md`. | Architect proposed, owner approved | Makepad removed a crate this project depended on within days. |
| N-010 | 2026-11-30 | `tools/remote` (the client that drives a running app for scripted demos) is copied from the old project, `../solid` commit `ab424578`, file `tools/remote/src/main.rs`. | Architect | First code borrowed from the old project; it is our own code and 71 lines. |
| N-011 | 2026-11-30 | Who does what: the main session is the architect (Fable, high effort or above) and does no routine development or testing. Delegated work goes to Codex agents first (`gpt-6.2-sol` at high effort by default, `gpt-6.2-astra` at high or above for hard work), and to Claude subagents on Opus 5.5 at high effort or above for what Codex cannot do. Every agent works in its own git worktree. | Owner | Keeps the architect free for decisions. Codex's sandbox cannot open the app's window (it denies the GPU), so on-window checks go to an Opus subagent. |
| N-012 | 2026-11-30 | The Relax JIT edit-run loop is not set up for now. | Architect | Building its runner without writing into the read-only Makepad checkout needs the old project's 126-line recipe, and incremental cargo builds (10 to 40 s) are fast enough at this size. Revisit when builds hurt. |
| N-013 | 2026-11-30 | v0.1 ships when its demo script passes, with the faults found off the demo path listed in the changelog. An independent code review's findings are fixed right after, as v0.1.1. | Architect | "Done means the demo script works." The review found 14 faults and a startup panic, none on the demo path. |
| N-014 | 2026-11-30 | History is "inputs under their result": a combination or feature is an item whose inputs are other items, and editing an input rebuilds what is above it. No separate feature list per body. | Architect | The smallest model that gives parametric rebuild, and it reuses the tree, undo and files as they are. |
| N-015 | 2026-11-30 | A sketch is closed outlines only (rectangle, circle, path) until v0.5 brings constraints. | Architect | Closed by construction means no outline detection and no solver now. v0.5 will rework the sketch's insides. |
| N-016 | 2026-11-30 | The move and rotate handles sit at the middle of the selected bodies' bounds, and a turn is about that point. | Architect | Found on the window in v0.2: a combination's own origin is the world origin, so its handles were drawn away from the body. |
| N-017 | 2026-11-30 | After v0.3 the order of the next versions waits for the owner's and stakeholders' feedback on what has been shown. | Architect | "Features are added as needed." v0.3 completes the core workflow; what comes next should follow what people ask for. |
| N-018 | 2026-12-01 | v0.4 "Finish" goes next, and after it the architect picks the order and keeps going without waiting. | Owner | "Go v0.4 and continue running next steps based on your architecture opinion." Replaces the wait in N-017. |
| N-019 | 2026-12-01 | A picked edge or face is remembered as a point on it (and a face's normal) in its body's own frame. A feature rounds the edge nearest that point when it rebuilds. | Architect | The mesh engine has no lasting names for faces and edges. A point survives small edits below it; after a large one it can land on a different edge. Exact names come with the exact kernel (v0.6). |
| N-020 | 2026-12-01 | A fillet, chamfer, shell or hole is an item over its body (N-014) and takes over the body's position, rotation, colour and visibility. Delete removes the whole part; Remove Feature takes only the feature out. | Architect | Picked points stay valid, moving a finished part rebuilds nothing, and Delete keeps meaning "what I selected goes". |
| N-021 | 2026-12-01 | A sketch on a face is an ordinary sketch placed on the face when it is made. It does not follow the body afterwards. | Architect | Following needs lasting face names (N-019). Placing costs nothing new in the document. |
| N-022 | 2026-12-01 | Cut from v0.4: the rollback bar. Suppress covers the four new features only. | Architect | The tree is "inputs under their result", not a timeline; a rollback bar needs its own design and nobody has asked for it yet. |
| N-023 | 2026-12-01 | v0.5's constraint solver is the platform's `csg_cad::constrain`, behind the engine's own sketch types. The old project's solver is the fallback. | Architect | A trial ran the same eleven cases through both (branch `v05-solver`). Both passed all of them. The platform's is already a dependency, about 4,200 lines against 44,000 to copy, and solves an ordinary sketch in microseconds. The old solver is faster on very large sketches (5 ms against 385 ms for 200 chained lines) and can prove which dimensions conflict. The trial's cases become engine tests, so a platform update that changes the solver fails at the seam. |
| N-024 | 2026-12-01 | A sketch is points, curves (line, circle, arc), constraints and the closed loops that extrude. Curves that meet share a point. A sketch in a document is always solved: an edit that the solver cannot satisfy is refused. Loops are made by the drawing tools, not detected. Replaces N-015. | Architect | Shared points made the large case ten times faster in the trial. Always-solved keeps files and undo simple. Loop detection can wait until someone draws loose lines and wants them to close. |
| N-025 | 2026-12-01 | Solving a sketch runs on the UI thread, like meshing a sketch's lines. | Architect | It takes microseconds at ordinary sizes and must follow the pointer while dragging. Bodies still build on the worker. Revisit if large sketches stutter. |
| N-026 | 2026-12-01 | The order after v0.5, picked by the architect: v0.7 patterns and mirror, v0.8 sketch tools, v0.9 section view and measuring, v0.10 sweep, loft and draft. v0.6 (the exact kernel) is skipped until the owner decides on the kernel. | Architect, under N-018 | Each is what a SolidWorks user reaches for next, each fits the mesh engine, and none depends on the kernel choice. |
| N-027 | 2026-12-01 | A pattern or a mirror follows the combination's placement rule (it starts at zero and its body keeps its own placement), not the modifier's (N-020). | Architect | A bolt circle turns about the flange's centre, not about the bolt hole. Its axis, centre and plane are the world's when it is made. |
| N-028 | 2026-12-01 | A section plane, the display mode and a measurement are ways of looking. They are not saved, not part of undo, and never change the document. | Architect | Looking at a part must not make it "modified", and a demo script can prove that: the file saves byte for byte the same. |
| N-029 | 2026-12-01 | After each batch of versions an engineer who did not write the code reviews all of it, read-only, and tries to break the previous round's fixes. Confirmed findings are fixed as a point release (v0.1.1, v0.7.1, v0.10.1) with the review's probes kept as tests. | Architect | Two reviews in one night found 46 real faults that the unit tests and the demo scripts had missed, among them lost work and silently wrong geometry. The second review found holes in the first round's fixes. |
| N-030 | 2026-12-01 | Limits, each checked before an edit is made and on open, with a message: 2,048 levels of nesting in one part's history; 4,096 patterned or mirrored bodies in a document; sketch coordinates within 100 km of the origin when entered (a file that already holds more still opens). | Architect, from the reviews | Each closes a way to hang the window, overflow a stack or write a file that will not reopen. The numbers are far beyond a real part and can be raised. |
| N-031 | 2026-12-01 | Where the platform's mesh operation gives a wrong or ugly result, the engine builds that body itself behind the same interface: the shell of a flat-faced body, a straight fillet, a sweep with mitred corners, a loft as a ruled surface. | Architect | The platform's shell was 108,000 triangles with saw-tooth corners, its sweep lost volume at corners, its loft twisted a square into a circle. None of this is visible outside `crates/engine`, and an exact kernel replaces it all (v0.6). |
| N-032 | 2026-12-01 | Before anything is shown to people, an engineer uses it by hand on the real window: the README's tour exactly as written, then a part of their own off any script, reporting findings only. What they trip over is fixed or listed before the tag. | Architect | Scripted demos and code reviews both missed what a newcomer hits in ten minutes: a fillet's radius shrinking the sketch, a typed value moving the part because the panel had changed, the app starting in the wrong tool. Two sessions of ten minutes each found sixteen such things. |
| N-033 | 2026-12-01 | A sketch edit moves what it is about and leaves the rest where it is, whenever the constraints allow: a dimension change first holds every other point; a relation moves the picked things before it resizes anything; Equal follows pick order. The preference lasts for one solve and is never stored. | Architect | People sketch under-constrained. A solver that satisfies an edit by the smallest overall change moves things the person never touched, and they stop trusting it. |
| N-034 | 2026-12-01 | The app starts in Select with face and edge picking on. A point dropped on a sketch's origin gets a removable Fix. A click prefers a dimension label, then a point, then a curve, then a relation mark. A refused command never changes what is picked. | Architect, from the by-hand sessions | Each is what a SolidWorks user assumes without thinking. |
| N-035 | 2026-12-01 | The exact kernel is the one Makepad removed (`csg_brep` and its facade `csg_brep_model`), restored from Makepad's git history at commit `2b8b9e267` into `vendor/`, behind the engine interface. STEP is a later version of its own ("Exchange") with our own writer. | Architect proposed, owner approved | The trial below: it builds all ten test solids exactly, the old project's kernel builds four, and no candidate reads or writes STEP. The code is Apache-2.0 (a Rust port of NVIDIA's SMLib by way of solidcore 1.0.1); its LICENSE, NOTICE and ATTRIBUTION files stay beside it and bind us if the app is ever distributed. We maintain it from now on: the platform does not. |
| N-036 | 2026-12-01 | After v0.10 comes the "first feedback" list, cut into small versions: v0.11 (repeat a hole or a cut, place a hole by numbers, one fillet radius for several corners), v0.12 (the sketch view without perspective, six views, a section plane that can be dragged, dimension lines and arrows, point-to-face measuring), then toolbar icons. v0.6 "Exact" is built beside them. | Owner approved the list, architect cut it | Small versions ship one at a time and a late one does not hold the others. |
| N-037 | 2026-12-01 | Codex agents run with the sandbox off. They launch the app's window (hidden), run the demo scripts and commit on their own branch, so a version no longer needs a blind app half and a separate on-window pass. The rules that the sandbox used to enforce are now in every brief: edit only the own worktree, the platform and the old project are read-only, no network, no installs, no `kill`, no push, never `main`. | Owner | A trial the same day: with the sandbox off a Codex agent started the app, grabbed a frame, quit it and committed. Replaces the reason given in N-011. |
| N-038 | 2026-12-01 | Commits carry the git identity the owner configured on the machine. Until now they were made as "Solid architect". | Owner | |
| N-039 | 2026-12-01 | v0.13 borrows the toolbar SVGs from the old project, `../solid` commit `0473f1b6219eeefe058f701099de3e85f387332c`, and draws the missing commands on the same 16-point grid. | Architect | Makepad draws the SVGs as vector geometry and applies one toolbar ink colour. |
| N-040 | 2026-12-01 | Every build has two phases. The mesh engine answers first, as fast as before, and that preview is shown. When the document has been quiet for 200 ms the exact kernel builds the same recipe in the background, and its result replaces the preview if the recipe is still current: picture, picking and measures together. The exact result is the truth; a recipe the kernel cannot build keeps its preview; only a refusal by both is a refusal. `SOLID_ENGINE=mesh` keeps the old engine everywhere. | Architect | The first v0.6 branch tried the kernel first and fell back to mesh. Its own timing table decided against that: a bracket rebuilt in 590 ms instead of 70 ms, eight times slower on every drag. With two phases the first picture after an edit is as fast as v0.13 and the exact answer follows in 0.3 to 1.8 s. |
| N-041 | 2026-12-01 | v0.6 keeps its number although it was tagged after v0.13. Lasting names for faces and edges, planned as v0.6.1, become v0.14. Fix releases after v0.6 are numbered v0.6.1 onward. | Architect | The roadmap, the changelog and the demo script already call the kernel version v0.6. A new feature should not hide in a point release. |

## The kernel (background to N-004)

- The old project wrote its own exact kernel. It can make primitives, extrude and revolve. It has
  no booleans, fillets or shells; those were the hardest part of the old plan.
- On 2026-11-30 the owner chose "lean app on Makepad's bundled kernel". That choice was made on a
  test against the Makepad checkout as it stood that morning (`63f80c998`), which contained an
  exact B-rep kernel (`csg_brep`, an Apache-2.0 Rust port of NVIDIA's SMLib) and its modeling
  facade (`csg_brep_model`).
- The same day the checkout was updated to `1af3f268f`. **Upstream had removed both crates on
  2026-11-28.** The kernel the owner chose is no longer part of the platform.
- What the platform still has, and what was tested on the new revision:
  - `makepad-csg-graph`: a graph of solid operations (primitives, extrude, revolve, sweep, loft,
    boolean, fillet, chamfer, shell, hole, mirror, transform) evaluated to triangle meshes. All of
    box-minus-cylinder, fillet, chamfer, shell, extrude and union ran correctly.
  - A plug-in point in that graph for an exact engine (`BrepEngine`).
- The removed kernel is still in Makepad's local git history (commit `2b8b9e267`). Restored into a
  scratch folder it compiled against the new revision; its facade failed on two errors where the
  plug-in interface has since changed. Restoring it means carrying about 613,000 lines that the
  platform no longer maintains.

**Decided (owner, 2026-11-30).** Start on the mesh graph: it is maintained by the platform, needs nothing copied, and
covers v0.1 to v0.5. Decide the exact kernel at v0.6, when STEP export first needs it.

**What mesh costs until then.** Curved faces are facets (fine on screen and for STL, not for STEP).
Fillets on complicated edge sets are less robust than an exact kernel's. No exact face identity.

**The alternative.** Restore the removed kernel now and be exact from v0.1. It adds about a day and
the maintenance of the restored code.

### Trial of 2026-12-01 (for the v0.6 choice; decided the same day, N-035)

Ten solids were built with each candidate and measured against the formulas (branch `v06-kernel`,
left uncommitted in its worktree because it holds the restored code).

| | (a) Restored Makepad kernel | (b) Old project's kernel | (c) Platform today |
| --- | --- | --- | --- |
| Box, cylinder, extrude, revolve | Exact | Built; cylinder and revolve volumes about 1% off | Mesh |
| Boolean cut and union | Exact | Not supported | Mesh |
| Fillet, chamfer, shell | Exact (shell of a box: 28 triangles) | Not supported | Mesh (shell: 38,778 triangles) |
| Face and edge names after an edit | Roles survive; our side must rebind them | Survive exactly | None |
| STEP export or import | None | None | None |
| Size | 613,000 lines, no outside dependencies, 2,588 tests pass | 110,000 lines | Already in |
| Cost | 37 MB more in the app, 50 s more on a clean build, a 58-line fix to fit today's interface | Several engineer-months to add booleans, blends and shells | Nothing |

- **No candidate reads or writes STEP.** v0.6 as written (exact geometry and STEP in a week)
  cannot be met by picking a kernel alone.
- **Architect's proposal:** (a) for exact modeling, behind the engine interface, in four steps
  starting with exact box and cylinder measurements; STEP export becomes a version of its own
  with our own writer. Against it: we would own half a million lines that the platform dropped.
- (a) is no longer platform code, so bringing it in needed the owner's approval (N-005). Given on 2026-12-01 (N-035).
