# The architect's read of `chamfersize1` round 8's facade commit (N-085), 2026-12-20

Read by the architect, 16:24 to 16:29, while the round is still in work (the branch at
`17ae46f6`; the facade commit is `2ddead93`, the only commit of round 8 under `vendor/`:
`vendor/csg_brep_model/src/engine.rs` +46 −1, `src/ops.rs` +47, `tests/chamfer_size.rs` +29).
Nothing under `vendor/csg_brep`. `tools/gate/volumes.txt` is `main`'s on the branch
(`00331b89`); the commit adds a read and changes no operation a part is built by. No test
was run by me: the facade's tests and the volumes go to the Mac mini with the round's head.

## What the commit does

- `ops::chamfer_as_before(k, b, edges, size)`: reads the angle inside the part along each
  picked edge on a private clone (`tess::inspect_chamfer_edge`, as `chamfer_prepare` reads
  them), then `blend(k, b, edges, &vec![size; n], size, Linear, true)` and
  `check_solid(b, "chamfer")`; answers `ChamferAngles { least, most }`.
- `Engine::chamfer_as_before(steps, edges, size, chord, cancelled)` and a `Want` of its own:
  in the worker's read path, on the read's own renewed kernel and a copy of the kept body,
  it selects the edges, bevels the copy, takes its volume and its triangles and returns.

## What I checked, and holds

1. **It is `main`'s Chamfer.** `main`'s `ops::chamfer` is
   `blend(k, b, edges, size, Linear, true)` then `check_solid(b, "chamfer")`, and `main`'s
   `blend` passes `&vec![size; edges.len()]` to `prepare_per_edge_constant_radius`. The
   branch's `blend` takes the radii as an argument and is otherwise `main`'s line for line
   (the corners bevelled, `stitch_and_orient`, `refresh_cached_topology`). The new function
   passes the same vector. The two size and empty-selection refusals are `main`'s.
2. **Nothing is kept.** The new arm returns before the `keep` closure and before any write
   to `kept`; the early `match` on a kept answer passes it through with the reads that have
   none. The bevel is made on `ops::copy_body(kernel, &kept.body, 1)`, never on `kept.body`,
   and the angle read on a clone of that copy (N-522, N-529).
3. **The selection.** `select_edges(kernel, copy, edges, None, …)`: with no names, a
   selection that names edges by their faces is refused in words ("edges named by their
   faces need the body's names"), never answered with other edges. The one caller,
   `Exact::chamfer_as_before`, passes `plan.sel`, which `recipe::finish_plan` builds as
   `EdgeSel { named: vec![], any: filters }`: it never names.
4. **Volume and triangles** are taken as the `Volume` and `Mesh` reads take them
   (`volume_centre`, else `volume` at 1e-9, a cancel passed on; `tessellate` at the chord).
5. **The test** holds the setback Size / tan(a/2) by the volume at 60, 90, 120 and 135
   degrees to 1e-6 mm3 and the angle answered to 1e-9.

## One thing to change before the round is handed back

**The angles answered may cover less than the edges bevelled, and the engine prices the
volume's doubt from them.** `chamfer_as_before` drops what `inspect_chamfer_edge` returns:

- an edge that gives `Ok(None)` (it does not separate two distinct faces with trim curves
  and surfaces) adds no angle and is bevelled with the rest; the function refuses only when
  no edge at all gave one;
- an edge whose samples end at a zero-length normal (`break` in the loop) adds only the
  angles before it. For `chamfer_measured` that is harmless, because it measures the built
  rails afterwards. Here nothing is measured afterwards.

`as_before_allowance(removed, angles)` in `crates/engine/src/mesh_engine.rs` then states
`R max(1, 3/2 T_hi − 1, 1 − T_lo / 2)` with T from `least` and `most`, and its comment says
that this holds the run at Size where every angle is past about 109.5 degrees. An edge at
150 degrees that was not read removes 13.9 times its bevel at Size, and the allowance does
not know it. The function's own comment gives the reason for refusing when no edge gives an
angle ("the caller cannot say how far from Size it is"); the same reason holds for one edge
of several, and for the part of an edge after the samples end.

**Ruled:** `chamfer_as_before` builds only when every picked edge was read whole. An edge
with no target, or one whose samples ended early, refuses with
`CHAMFER_UNTARGETED_REFUSAL`, before the blend; the engine then goes on to its link 4, the
build in triangles, which is what `main` does when its exact Chamfer fails. No body is
lost. `inspect_chamfer_edge` tells its caller that it ended early (its other caller keeps
its behaviour). A facade test for each case that can be made, and if no selection the engine
passes can give either case, the hand-back says why and the refusal stays as the guard.

## Two remarks, not conditions

- The facade's own tests reach `ops::chamfer_as_before` and not `Engine::chamfer_as_before`.
  "Nothing of it is kept under any key" is held by no facade test: after the read, a
  `volume` of the same steps is the stock's, and the Chamfer's own step answers as before.
  One test of that in the facade's crate would hold point 2 above.
- The blend is not cancellable once started, as on `main`.

## Not read here

The engine's chain (`d1273ef8`, `17ae46f6`: `crates/engine/src/exact.rs`,
`exact/recipe.rs`, `mesh_engine.rs`) is the reviewer's, with `as_before_allowance`'s
derivation; the facade's whole test crate and the kernel's go to the node.
