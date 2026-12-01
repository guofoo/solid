# v0.6 exact-kernel trial

**Choose A, the restored Makepad kernel, for modeling. Treat STEP as a separate release decision.** A built all ten requested solids. Its largest relative error across the twenty volume and area comparisons was **8.9 × 10⁻⁹**, on cylinder area. B built four solids and had the best persistent naming. C supplies the mesh backend and an exact-engine interface. **None of the three supplies a STEP reader or writer.**

## Measured cases

Each geometry cell gives **volume / surface area · triangles @ milliseconds**, in mm³ and mm². A reports integration on the exact body, followed by its first uncached tessellation at 0.05 mm chord. B reports triangle integrals and first mesh time, with its chord rounded down to 0.031623 mm. C reports triangle integrals and cold time for the entire mesh recipe, including inputs. Timings are single release samples.

| Case | Formula V / A | A · restored B-rep | B · old kernel | C · current graph, mesh only |
|---|---:|---|---|---|
| Box | 3840 / 1504 | 3840 / 1504 · 12 @ 0.221 | 3840 / 1504 · 12 @ 0.413 | 3840 / 1504 · 12 @ 0.093 |
| Cylinder | 565.487 / 433.54 | 565.487 / 433.54 · 310 @ 2.441 | 559.552 / 431.955 · 96 @ 0.197 | 564.579 / 433.298 · 256 @ 0.004 |
| Box minus cylinder | 3500.708 / 1673.646 | 3500.708 / 1673.646 · 330 @ 2.256 | Unsupported | 3501.253 / 1673.646 · 536 @ 3.885 |
| Overlapping box union | 5760 / 2064 | 5760 / 2064 · 12 @ 0.215 | Unsupported | 5760 / 2064 · 44 @ 0.945 |
| Extruded L | 180 / 222 | 180 / 222 · 20 @ 0.217 | 180 / 222 · 20 @ 0.348 | 180 / 222 · 20 @ 0.193 |
| Revolved rectangle | 395.841 / 395.841 | 395.841 / 395.841 · 468 @ 3.561 | 394.053 / 394.632 · 208 @ 0.380 | 391.334 / 393.586 · 192 @ 0.026 |
| Fillet one edge | 3835.708 / 1494.987 | 3835.708 / 1494.987 · 46 @ 0.388 | Unsupported | 3836.157 / 1495.569 · 150 @ 1.331 |
| Fillet all edges | 3800.136 / 1420.46 | 3800.136 / 1420.46 · 660 @ 3.437 | Unsupported | 3804.641 / 1426.958 · 1,428 @ 26.982 |
| Chamfer one edge | 3830 / 1491.284 | 3830 / 1491.284 · 16 @ 0.215 | Unsupported | 3830 / 1491.284 · 74 @ 0.416 |
| Shell, top open | 1068 / 2208 | 1068 / 2208 · 28 @ 0.377 | Unsupported | 1069.736 / 2207.987 · 38,778 @ 71.503 |
| Top face after width 20 → 24 | +Y, same height | Role and outward normal survive. Saved full name loses its origin key. | Saved name resolves exactly to the new +Y face. | No exact face entity. |
| Top/front edge after width edit | Length 20 → 24 | Stored selector fails at index 0. Rebinding both face origins gives the correct edge and fillet at both widths. | Saved name resolves exactly to the same physical edge, now 24 mm. | Named selector rejected. A bounding-box filter recovers the edge at both widths. |
| STEP export, holed box | Closed solid with inner cylindrical wall | Unsupported | Unsupported | Unsupported |
| STEP export, all-edge filleted box | Closed solid with curved blends | Unsupported | Unsupported | Unsupported |
| STEP import and volume round trip, both files | Match pre-export volume | No codec or exported files | No codec or exported files | No codec or exported files |

B’s primitive descriptors also returned exact volumes of **3840** and **565.486678 mm³**. Its four bodies passed the full topology checker. It has no general body-volume or area query. All ten A meshes had positive signed volume and two oppositely directed uses per indexed edge. A returned no validation warning or panic. The holed box had six planes and one curved wall. The all-edge fillet had six planes, twelve cylindrical blends and eight spherical corners.

**Formula inputs.** The box is 20 × 12 × 16, height along Y. The radius-3 cylinder is 20 high, with 12 mm inside the box. The union shifts an identical box 10 mm along X. The L has area 36, perimeter 30 and depth 5. The revolve sweeps radii 2 to 5 through height 6 for 360°. The single fillet and chamfer remove sections of area 1 − π/4 and ½ along a 20 mm edge. The all-edge radius-1 fillet wraps an 18 × 10 × 14 core. The top-open 1 mm shell removes an 18 × 11 × 14 cavity.

## A · restored Makepad

The last commit containing both crates was `2b8b9e26704ab01ac39340de938921c9ebf7ebd0`. On 2026-11-28, `cdd77725709fe304588111d3892157cdd1499b7b` deleted all 464 files in the two directories. It references commercial tip `4d6c1928ec`. Makepad’s private-check allowlist names `fab/brep/upstream/kernel` as synced Solidcore code, and DevHub fixtures refer to its sync rules. That suggests a separately maintained Fab copy. The public commit records a deletion, and neither optional companion checkout is present here.

- **Size and dependencies.** The original pair is **613,074 physical lines** including manifests, licences and tests. The kernel has 608,048 Rust lines, zero Cargo dependencies and **2,588 passing tests**. Its Apache-2.0 LICENSE, NOTICE and ATTRIBUTION identify solidcore 1.0.1 at `e83425f7942c10ca806242af220e5a2901a9db60`, a port of NVIDIA SMLib / SM_API. The MIT OR Apache-2.0 facade has 3,999 Rust source lines and 611 integration-test lines. All **12 facade tests passed**. It depends on the kernel and seven current platform crates covering CSG boolean, CAD, graph, math, mesh, CPU budget and jobs.
- **How much must travel.** The release compiler read 446 of 448 kernel source files and all eight facade source files. A disposable copy with test-only files and inline test modules removed still passed the geometry and naming probes at **518,036 kernel + 4,042 patched facade Rust lines**. This establishes a sufficient size. The spike retains the tests. The crates have no feature split for individual algorithms. The archive excludes the upstream OCCT translation layer and contains no STEP codec.
- **Interface repair.** E0046 identified three missing methods. E0560 identified the obsolete centroid field in `BrepMeasure`. The fix was **+58/−15 Rust lines** in two facade files and seven dependency-path substitutions. Bounds reads the body box on the worker, centroid integrates on request, and `measured(key)` reads the shared cache with eviction tied to the body. The probes exercised all three. The low-level kernel compiled as archived.
- **Adoption cost.** Linking the reachable exact worker into a disposable copy of the real v0.3 app added **49–52 s** to a clean release build over two paired runs. A compiled app string edit added **0.44 s** in the run below. Separate edits to a facade message and a kernel message took **3.19 s** and **14.21 s** to rebuild the linked app.

| Release measurement | Existing app | App with A |
|---|---:|---:|
| Clean | 58.02 s | 107.18 s |
| No source change | 0.16 s | 0.57 s |
| Same app string edit | 0.94 s | 1.38 s |
| Executable bytes | 46,891,096 | 83,626,904 |

**Maintenance risk.** The project takes ownership of kernel fixes and future graph-interface changes. Its worker reserves 1 GiB of virtual stack. The restored copy omits the upstream differential reference harness. The observed selection failure also needs a host-side fix. The old top/front selector returned “fillet: no edge between top and front is left on this body (the faces no longer meet)” even though the faces still met. The width edit changed the generating step’s content hash.

## B · old project kernel

At `0473f1b6219eeefe058f701099de3e85f387332c`, seven kernel crates plus geom total **87,267 Rust lines**, with 45,921 in src. Adding base, math and par gives **11 local runtime crates**, 59,538 lines in src and 109,510 Rust lines overall. It uses metres and caller-supplied operation IDs. The brief identifies it as owner code. I found no explicit licence declaration in the inspected kernel/geom manifests or source. A clean release library build took **5.85 s**. The archived kernel/geom suites had **558 passed, 7 ignored, 0 failed**, and another **156 foundation tests passed**. The ignored cases include four benchmark or nightly workloads and three documented issues in checked import signatures, fault diagnosis and folded-surface intersection.

Adoption would require booleans with intersection, classification and trimming, blend junctions, chamfer topology, shell offsets, integrated mass properties and STEP exchange. My planning estimate is **several engineer-months** for a limited analytic implementation covering these cases. For scale, A carries 23.8k Rust lines in boolean, 53.2k in intersect, 90.1k in blend and 18.8k in offset, including tests. B’s smaller maintenance footprint and demonstrated name persistence are its advantages.

## C · current Makepad

At `1af3f268fdf5cbc875a4fb9e59e5f2e9475ff6ee`, the ten CSG crates total **64,728 Rust lines**. The 3,410-line graph depends on core utilities and CSG math, mesh, primitives, CAD and SDF. The 951-line `csg_exact` supplies expansion and dyadic arithmetic over CSG math. Both are MIT OR Apache-2.0. A clean release build of the graph and dependencies took **29.37 s**. All **25 graph and 11 arithmetic tests passed**.

The whole-checkout search, including examples and tools, found one `BrepEngine` implementation, the graph’s `Replies` test fixture. The default evaluator returned “this build has no B-rep engine” for an exact box. Keeping C adds zero bytes to the existing app. It leaves exact modeling and exchange to the host.

One mesh selector gave a wrong edge. Asking for the edge nearest the top/front midpoint (0, 6, 8) selected the 16 mm side edge centred at (10, 6, 0). The selector compares sampled chain points. On that edge the fillet returned **3836.925878 / 1497.178203** and the chamfer **3832 / 1493.627417**. The table uses an explicit coordinate bound to select the intended edge.

## Work packages in order

1. **Ship exact box and cylinder measurements.** Add a backend inside `solid-engine` for those complete recipes. Reuse `Worker`, the `Arc<Mesh>` cache contract and `display_mesh`. Populate `Mesh.volume` from the exact body. Route other complete recipes through `MeshEngine`. The existing cylinder volume readout demonstrates this slice without a file migration.
2. **Prove STEP on the two target parts.** Give an engine-side codec access to worker-owned bodies. Export and reopen the holed and all-edge-filleted boxes, then compare units, volume, topology and curved surfaces. Check the files in an independent reader before promising interoperability.
3. **Translate complete feature trees and bind selections.** Cover placements, sketch planes, booleans and finishing operations. Persist document feature IDs and face roles. Resolve them to current graph keys after an edit, and resolve an edge through its two faces.
4. **Expose verified exchange and properties.** Add kernel-neutral worker requests for STEP, area and centroid. The existing `Engine::build` returns a display mesh. Keep the exact-body handle inside the engine and replay the earlier release demos on the integration branch.

**Strongest argument against A.** It adds **36.74 MB** to the executable and transfers maintenance of more than half a million lines to the project while the defining STEP requirement is still open. If STEP must ship within the v0.6 week, none of the three demonstrated that outcome.

**Verification and limits.** On v0.3 base `cd32d43dfd2e7d9147491d0fb0b696a46ff3983c`, arm64 macOS, rustc 1.100.0, all **7 trial tests passed in debug and release**, and all **91 existing engine/model tests passed**. Builds were offline with `CARGO_BUILD_JOBS=6` under `nice -n 10`. The sandbox denied the priority change. GPU demos, third-party STEP interoperability and general imported NURBS robustness were untested. The spike remains uncommitted.

Reproduce the measurements with `CARGO_BUILD_JOBS=6 nice -n 10 cargo test --release --offline -p kernel-trial -- --nocapture --test-threads=1`. Both scripts run from the worktree root. [Measurement output](/Users/edwardtan/git/solid-new/.worktrees/v06-kernel/target/trial-logs/final-release) · [Upstream suite runner](/Users/edwardtan/git/solid-new/.worktrees/v06-kernel/crates/kernel-trial/test-upstream.sh) · [App build comparison](/Users/edwardtan/git/solid-new/.worktrees/v06-kernel/crates/kernel-trial/time-app.sh)
