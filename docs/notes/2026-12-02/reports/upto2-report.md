Can this be merged: Yes

Up to Next calculates contact with a whole sphere ahead of the sketch from its projected disk and hemisphere equations. Cylinders keep their formula. Other curved faces and unresolved curved trims use triangle bounds widened by 0.05 mm across and along the cut, so a close clearance can be refused.

After the exact cut, each stock face outside the first wall must match a result face by area, centroid, edge count and name when available. This check independently caught the reviewer’s 0.0018133 mm³ nick and named the damaged face.

- At 0°, 13°, 45° and 90°, sphere overlaps of 0.001, 0.01 and 0.03 mm were refused. Clearances of 0.001, 0.01 and 0.05 mm gave 26,979.321230 mm³ at R10 and 30,028.760499 mm³ at R12.
- For the cone, toroidal fillet, spline loft and off-centre cylinder, one outline removed 157.079633 mm³. Two outlines reaching the rear wall were refused. Two clear of it removed 609.468975 mm³.
- The enclosure cut removed 600 mm³. The pillow-block oil hole opened into the bore, leaving 191,667.448 mm³. [Enclosure](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/upto2-checks/frames/verified-enclosure.png) · [Oil-hole section](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/upto2-checks/frames/after-pillow-section.png)

Release suite at `b41d391` passed 1,625 tests, with 0 failures and 6 previously ignored. All 33 demo runs passed, including three v0.23 runs. All 32 volume-table bodies matched.

Changed `CHANGELOG.md`, `crates/model/tests/up_to_next.rs` and engine sources `{display,exact,lib,sketch/footprint,extrusion_end,extrusion_end/{cap,sphere,first_wall,first_wall/band}}.rs`. The Hole engineer can use the existing signatures.
