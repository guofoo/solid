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
