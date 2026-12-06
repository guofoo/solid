# Where the kernel fits the edge that the STEP reader refuses: a read-only survey for `step3` (received 06:50)

Asked of a read-only agent while the release check of v0.34.1 had the machine (it ran
nothing). The fault: the link and the changed lever cannot be written to STEP ("a boundary
edge lies off its surface"); `step2`'s engineer measured the edge between a fillet's torus
(R 28, r 3) and a plane as a cubic B-spline 2.4e-10 mm off the plane and up to 2.36e-5 mm
off the torus, in a file that states 1e-5 mm (`step2-handback-3.md`).

## The survey, as received

### 1. Where the curve is made
- Plane against a torus or revolved fillet: the special case in `vendor/csg_brep/src/surface/surf_of_revolution/p1.rs` only handles a plane square to the axis (`:1702`) or one containing it. A plane parallel to the axis but off it returns `if dist_plane_to_center.abs() > tol { return Ok(true); }` (`:1659-1660`), which means "use the general intersector". An oblique plane does the same (`:1765`). The plane-first dispatch says `// (an SmTorus has no special case: the default branch)` (`surface/plane/p2.rs:1539`) and falls to `base_global_surface_intersect_into` (`:1549-1561`). Torus-first goes the same way (`surface/surface/p2.rs:3512-3533`). The kernel's fillet torus is built as a `SurfOfRevolution` (`blend/fillet_solver/p2.rs:1139`).
- There are two routes into the general intersector:
  - **Boolean:** `face_intersect` passes `Some(approx_tol_3d)` (`topology/face/p3.rs:2420-2432`), then `AdvSurfaceIntersector::do_intersection_in` (`intersect/surface_intersector/p5.rs:492`), which marches with `trace_curve_with` (`p4.rs:1018`).
  - **Fillet ending on a side face:** `CalcFilletIntSideFace` (`blend/fillet_geom/p5.rs:1118`) calls `srf_srf_intersection` (`fillet_geom/p2.rs:802`). That tries `intersect_with_plane` (no curve here), then `two_pnts_intersection`, which runs `point_based_surface_intersect` → `do_point_intersection` (`fillet_geom/p1.rs:2854`).
- **The fit, on both routes:** `flush_curve` (`surface_intersector/p2.rs:768`). It is a cubic Hermite interpolation through the marched points (exact point and tangent at each), turned into Bezier spans: `p2 = p1 + d1 / 3.0` (`:885`). The knots are the marching parameters. It is not least squares.
- **Refinement loop:** the first step is `100.0 * self.this_approx_tol_3d` (`p1.rs:859`); a rejected step shrinks, `step_size /= 1.5` (`p4.rs:1156`); an easy step grows by 1.5 while `st.deviation < tol/8` (`p4.rs:1197-1208`); the trace stops at 5000 points (`p4.rs:1328`). Two kinds of span are added without a new accuracy test: a span that snaps to a through or end point (`p4.rs:1176-1191`), and a short last span merged into the one before it (`p2.rs:854-863`).
- **Which route this part took:** not proved from the code. The numbers point to the fillet route (see 2).

### 2. Tolerance of the fit
- **Span test:** `test_span_accuracy` checks 5 interior points per span (`NUM_SPAN_TEST_POINTS: usize = 5`, `p1.rs:126`) against `this_approx_tol_3d` (`p1.rs:1089-1127`).
- **Default:** `size / 1000.0`, "accuracy is 1/1000th size of surface" (`p1.rs:710`). A caller's value replaces it (`p5.rs:505-506`).
- **Boolean value:** `driver.construct(..., 0.0, 0.0, ...)` (`boolean/api_brep.rs:240`) means "compute one": `min2(brep_tol, edge_size * 0.33)` with `brep_tol = 0.5 * min(...)` (`boolean/merge/p2.rs:187-200`). With a body tolerance of 1e-5 that is **5e-6**.
- **Fillet value:** `const TOL_FACTOR: f64 = 4.0` (`fillet_executive/p2.rs:521`) and `approx_tol = TOL_FACTOR * ...edge_tolerance(edge)` (`:727`). A new edge's tolerance is the body's (`topology/brep/p3.rs:3218-3219`), so this is **4e-5** by default. The side-face cut uses `let approx_tol = fs1.approx_tol_3d;` (`fillet_geom/p5.rs:1046`).
- The measured 2.36e-5 is inside 4e-5 and outside 5e-6, which is why the fillet route looks more likely.
- **Constants:** `ZONE_TOL_3D: f64 = 1.0e-5` (`geom/tol.rs:189`); kernel `Tolerances`: zone `1.0e-5`, `xsect_tol_3d: 2.0 * zone`, `approx_tol_3d: zone / 2.0`, `tol_gap_gain: 1.1`, `ang_tol_deg: 0.5` (`kernel.rs:65-71`); `XSECT_TOL_3D` = 2e-5 (`surface/surface/p5.rs:119`, `heal/gap.rs:83`); `APPROX_TOL_3D` = 5e-6 (`brep_data.rs:110`, `crv_on_surf.rs:170`); `SWEEP_APPROX_TOL: f64 = 1.0e-5` (`sweep/api_surfaces.rs:65`); `EFF_ZERO_SQRT` = 1e-6 (`math.rs:48`); intersector angle limit `20.0 * (PI / 180.0)` (`p1.rs:718`).
- **Measured afterwards:** only as the maximum of the per-span samples, pushed as `out.deviations.push(max_deviation)` (`p2.rs:914`). Face intersection drops it (`face/p3.rs:2442-2445`). It never sets the edge's tolerance.

### 3. Per-edge tolerance
- Yes, "tolerant modelling" style: `Vertex.tolerance` (`topology.rs:387`), `Edge.tolerance` "m_sZoneTol3d" (`:424`), `Face.tolerance` (`:477`). `edge::set_tolerance` only grows the value and passes it on to the end vertices (`topology/edge.rs:2126-2150`).
- **Who sets it:** edge creation sets the body tolerance; curve classification sets `max(src_zone_tol_3d)` (`intersect/curve_class/p6.rs:754-756`); `check_and_set_uv_trim_curve` sets `2.0 * max_dist_to_surf` (`edgeuse/p2.rs:772`), and `brep/p9.rs:1922` sets `2.0 * max_dist`.
- Nothing in the app or the facade reads edge tolerances. The writer ignores them.

### 4. What the STEP writer states
- `pub(super) const TOL: f64 = 1e-5;` (`crates/engine/src/exact/step.rs:8`) is emitted as `UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({}),#{mm},'distance_accuracy_value','')` with `number(TOL)` (`:285-288`), inside `GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT` (`:289`). The value is fixed. It does not come from the body.
- Spline edges are written verbatim from the kernel's control polygon (`step/geometry.rs:197`, `:213-236`).
- The writer checks only each vertex against its curve: `> TOL` gives "A boundary vertex is off its STEP curve" (`step/topology.rs:60-66`).

### 5. What the reader checks
- `crates/engine/src/exact/import/flux.rs:336-337`: `if q.distance(p) > g.tol { return Err("a boundary edge lies off its surface".into()); }`. It measures the curve point's distance from the face's surface (the torus inverted in closed form, `:177`), at 12 Gauss-Legendre points per knot span (`:20-35`, `:324-325`) plus each knot (`:317-321`, "an edge endpoint lies off its surface"), against `g.tol` = `tol.unwrap_or(1e-5).min(1e-5)`, the file's stated uncertainty capped at 1e-5 (`import/units.rs:155`). No multiple is applied.
- The export's read-back calls `crate::import_step` (`step.rs:229-236`), which builds with validation on (`import.rs:168`).

### 6. Other pairs fitted, not exact
All of these go to the same `do_intersection` → `flush_curve` and the same caller-supplied tolerance: cylinder × cylinder, crossing (kept fault 2 measures 2.3e-6); cone × plane giving a hyperbola or parabola (`cone/p3.rs:306-307`; kept fault 3 measures 0.6-1.7e-6); torus or revolved surface × plane, oblique or parallel off the axis (`surf_of_revolution/p1.rs:1659`, `:1765`); torus × cylinder (`surface/surface/p2.rs:3541`); torus × cone, sphere or revolved surface not sharing its axis (`surf_of_revolution/p3.rs:3`); sphere × cylinder, sphere × torus (`sphere.rs:1036-1038`); cone × torus (`cone/p3.rs:1386`).

### 7. Existing tests
- **Asserting edge-to-surface distance:** none found. The closest: `crates/model/tests/clamp_digits.rs:84-105` (the chamfered clamp reads back; v0.34's file is still refused with "a boundary edge lies off its surface") and `crates/engine/tests/step_import.rs:130` (a moved plane must give "off its surface").
- **Kept faults** (`vendor/csg_brep_model/tests/kernel_faults.rs`): fault 1, repaired (bodies under a negative scale had trims fitted anew); fault 2, ignored ("a cylinder through a cylinder is fitted 2.3e-6 mm off"); fault 3, ignored ("a plane through a cone is fitted, not a hyperbola"); fault 4, ignored ("the miss of a fitted trim counts by z n_z"); fault 6, ignored ("a cut's floor 2e-5 mm past a face keeps its walls"). There is no fault 5 in the file (N-114: repaired by `kernel1`).

### 8. Decisions that speak of these tolerances
N-052 (a STEP file "with a stated tolerance of 0.00001 mm"), N-099, N-109 ("the boundary of a round face cut by a round face, fitted and off"), N-111 ("faces closer than 2e-5 mm (the kernel's intersection tolerance) are one face"), N-117, N-128, N-132 (the two designers' parts refused at read-back; it calls this "the writer's fault").

### Gaps
- Which operation built this edge was not established: the fillet ending on the side planes or a later boolean. The 2.36e-5 figure fits the fillet's 4e-5 bound and not the boolean's 5e-6.
- Nothing was run: the tolerance values are read from code defaults, not observed on the part.

## The architect's reading (toward the ruling for `step3`; nothing is decided before the edge's route is shown by running)

- **The likely cause is one number.** A boolean fits a curve to half the kernel's
  tolerance (5e-6 mm); a fillet that ends on a side face fits the same kind of curve, by
  the same routine, to four times the edge's tolerance (4e-5 mm). The file states 1e-5 mm
  and the reader holds the file to it. An edge 2.36e-5 mm off its torus is inside the
  fillet's bound and outside everything else's. N-132 called it the writer's fault; by
  this it is the kernel's, as `step2`'s engineer said, and N-109 applies: repaired in the
  kernel.
- **The rule I expect to write:** every edge curve the kernel fits lies within the
  kernel's own approximation tolerance of both of its faces, whichever operation made it,
  and that is measured after the fit on every span (the two kinds of span that are added
  today without a test included). The fillet's side-face cut takes that tolerance for its
  fit; the factor of four stays for whatever else in the fillet solver uses it, unless
  running shows otherwise. The writer's stated 1e-5 mm then holds with a margin of two.
  Not the other way (stating a looser tolerance in the file, or loosening the reader):
  2e-5 mm is where the kernel takes two faces for one (N-111, N-128).
- **Its table:** nothing asserts an edge's distance from its faces today. The class is
  "fitted edges, by the pair of surfaces and the operation that made them" (section 6's
  list by boolean and by fillet), built of real bodies, each written and read back, with
  the largest distance of each fitted edge from each face asserted against the tolerance;
  the link and session 9's changed lever are its first two rows.
- **First step of the piece:** show by running which operation made edge #957 and what
  tolerance its fit was given. Then the change, as commits of its own under `vendor/`,
  the kernel's 2589 tests by name, the volumes table before and after, and my reading.
