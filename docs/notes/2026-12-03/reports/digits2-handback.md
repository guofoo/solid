# The digits a body can bear: first hand-back of branch `digits2` (2026-12-03, about 10:55), and the ruling that followed

By a Claude engineer (Opus). The architect's record of the engineer's message. The brief
is `../rulings/digits2-brief.md`; the findings are review J's fourth and sixth, its first
"found on the way", and review I's sixth.

**Can this be merged: No**: ruling 1 not done and ruling 4 partly; `main` had moved; one
test failed once under load.

- **Ruling 2, the cause, under `vendor/`, nothing changed there.** The kernel's boundary
  for a cylinder cut by a cylinder is itself off. Integrated at 1e-9, 1e-10, 1e-11 and
  1e-12 it converges to a value that misses the closed form (two half Steinmetz volumes,
  by the elliptic integrals K and E), and how far depends only on the world axis the
  drill runs along. The smallest case uses no Hole code: a cylinder of radius 10 by 40
  less a cylinder of radius 2 through it. **Along Z: off by 2.9e-4 mm3. Along X: 2e-7. At
  45 degrees: 7.2e-5.** Turning the drill or the stock about its own axis changes
  nothing. The bound was left as it was. The probe: `zz_probe_cause.rs` in the
  engineer's scratch folder (`digits2`).
- **Ruling 3, done.** The facets' shortfall is worked out from the mesh's normals and
  added back, with a bound from the mesh (`crates/engine/tests/facet_digits.rs`, 15
  closed forms). Review J's Revolve read "about 5752" and reads "about 5760" (5,759.587).
  Many approximate bodies show a digit or two fewer: the loft of v0.10 reads "about 7900".
- **Ruling 6, done.** The primitive's override in `combine.rs` is removed: in the
  triangles-only mode all four numbers come from the body shown and all say "about"
  (`every_number_of_a_body_of_triangles_says_about_and_all_come_from_one_body`).
- **Ruling 4, partly.** The panel's measure line, the mass, the area and the centre go
  through `Mesh::shown_*`. Not routed: face areas in `parts.rs` and `measurement.rs`,
  the message in `mesh_boolean.rs:73`.
- `demos/v0.10.sh` changed: its bodies are written to coarser steps (tolerances: handle
  2, longer handle 10, loft 100).
- Checks: 33 of 34 demo scripts on the first run (`v0.10.sh` after its change); the
  table of volumes all as recorded; two app tests on old figures repaired, 773 pass.
  `review_h_ring_counts` failed once under load (55,297.14 against 55,291.65) and passes
  alone.

## The architect's ruling (10:58)

1. **No kernel change in this round.** The exact kernel keeps a fitted curve where two
   cylinders meet, and its body is that curve's body. The window must not claim more
   than the kernel delivers: the bound of an exact body counts what the kernel fitted,
   measured where both surfaces are known by formula (how far an intersection edge's
   points lie from the two surfaces), times the area it can move. A hub with crossing
   holes will show two decimals where it showed three. The smallest case stays as a test
   that records today's miss per axis. The engineer was sent back with this, with ruling
   1, the rest of 4 and a merge of `main`.
2. **For the owner** (the vendored kernel is theirs): a cylinder through a cylinder is
   exact to about 3e-4 mm3 in the worst orientation and 2e-7 in the best, by the world
   axis of the drill. Every volume a designer checked by hand tonight agreed to 0.001;
   this is below what the window writes, and it is the reason the window may write one
   digit fewer for such parts.
3. The test that failed once read an early preview where it must wait for the final
   exact body; the sketch engineer repaired the test on `sketch7`.
