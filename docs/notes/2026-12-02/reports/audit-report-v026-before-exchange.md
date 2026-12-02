Can this be merged: Yes

`v026` is clean at `967a0b4`. Git reports a clean merge with `main` at `da7e700`. **File version 24** is the first version that writes a non-simple Hole or a Rib. The release gate passed **5/5 runs of the v0.26 demo, 25/25 earlier demos and 1,194 suite tests**. Seven isolated subprocess test runs also passed. One existing manual timing test remains ignored. I confirmed that every hidden app I started had exited.

**Holes.** The one Hole command supports Simple, Counterbore, Countersink and Tapped, blind or through. Entering a metric size fills the dimensions. Editing a preset dimension displays “custom”. An M3 tapped hole drills at 2.5 mm and retains “M3 tapped” in its row and panel after reopening. The exact-volume tests check shafts, annular seats and conical frustums to within 0.0005 mm³. They also check face names, mirrors, bolt circles and a chamfer that follows its counterbore rim from M8 to M10. The six-hole M8 flange measured **173,498.853 mm³** both on the window and in the independent STEP reader.

**Size data.** The coarse metric table is in `crates/model/src/hole.rs`. Its test pins clearance, counterbore diameter and depth, countersink diameter and tap drill for M3, M6 and M10. **The owner should have this table checked against the standards before shop use.** I had no network. The table identifies the standards used and the workshop allowances for seating depths and non-preferred sizes.

**Ribs.** The demo draws one open line on a plane 10 mm in from the bracket end. Rib adds exactly **2,700.000 mm³**, bringing the bracket to **57,420.000 mm³**. With an 80 mm wall and an 8 mm base, the rib closes against both faces again at **75,312.000 mm³** total. Tests cover connected chains, extending short ends, ignoring construction guides, flipping between two pockets, and following a named end face after resizing. The demo also checks an open-end refusal and the surviving stock. Curved contacts can require triangles. A pocket that changes across the rib thickness is refused.

**Merge neighbours.** History passes a failed Rib’s stock to later features. A diameter-driven sketch keeps version 21, a Through All cut keeps 22, and two-edge Hole placement keeps 23. Each round-trips alongside a version-24 feature. A two-edge M6 counterbore keeps both distances, its outer rim and its volume after resizing the stock. A Simple hole can keep its metric label without raising the file version.

**Release timings.** Median exact-engine milliseconds from three fresh CLI processes per feature, at one-minute loads of 13.4–15.5.

| Body | Volume (mm³) | Exact build (ms) |
|---|---:|---:|
| Flange, one M8 counterbore | 185,996.108 | 255 |
| Flange, six M8 counterbores | 173,498.853 | 954 |
| M10 counterbore and M6 countersink | 183,559.041 | 842 |
| Same part with named rim chamfer | 183,529.719 | 1,052 |
| Enclosure with four M3 tapped bosses | 45,028.238 | 486 |
| Original bracket and rib | 57,420.000 | 17 |
| Resized bracket and rib | 75,312.000 | 16 |

The shipped samples retained their exact volumes. Twelve alternating runs per build and sample, at loads of 9.2–17.8, gave these medians.

| Sample | Before v0.26, `411edbf` (ms) | v0.26 (ms) | Change |
|---|---:|---:|---:|
| Flange | 1,204 | 1,268 | +5.4% |
| Bracket | 1,365 | 1,198 | −12.2% |
| Plate | 248 | 247 | −0.6% |

The five final v0.26 runs took 37–59 seconds each. The full release suite took 263 seconds. During integration, the new demo initially typed before the placement fields were ready. It now waits for the intended field. Two preliminary runs of v0.3 and v0.4 failed when updated scripts saw the preceding binary’s status text. Both passed in full on the matched release build.

**Merge surface.** The following paths include the new files and every shared file changed by v0.26.

- `app/src/` — `combine.rs`, `finish.rs`, `finish/{hole_spec,tests}.rs`, `main.rs`, `sections.rs`, `sections/tests.rs`, `sketch_ui.rs`.
- `crates/engine/src/` — `bindings.rs`, `exact/{names,recipe}.rs`, `face_plane.rs`, `hole_shape.rs`, `lib.rs`, `mesh_engine.rs`, `names.rs`, `repeat.rs`, `rib.rs`, `tests.rs`.
- `crates/engine/tests/` — `{enclosure,exact,exact_limits,finish,hole_profiles,loft_names,mass_properties,names,owner_identity,rib,step}.rs`.
- `crates/model/src/` — `document.rs`, `document/{deletion,finish,history,rib}.rs`, `document/sketch/{paths,sections}.rs`, `file.rs`, `file/finish.rs`, `hole.rs`, `lib.rs`.
- `crates/model/tests/` — `{command_picks,hole_specs,island_names,names,part_references,reference_planes,removed_owner}.rs`.
- `CHANGELOG.md`, `README.md`, `docs/ARCHITECTURE.md`, `demos/v0.26.sh`.

**Three things to try by hand.** Resize the stock beneath a two-edge counterbore with a chamfered rim. Make a blind hole shallower than its counterbore. Move a rib line across the middle of an aperture, then flip it and check which side fills.
