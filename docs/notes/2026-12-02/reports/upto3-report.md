Can this be merged: Yes

The 0.05 mm bands beside the far flat disqualified the whole bore cylinder as an exit, falsely reporting re-entry at Extrude 1 / Arc 1 before the opposite neck cleared. An equivalent Extrude Cut failed identically.

Trim bands now obscure only exits they can reach. Matching copied faces by order restored the keyway cylinder.

For drill radius $a=1.65$, removal is
$$\int_{-a}^a 2\sqrt{a^2-z^2}\left(\sqrt{12.5^2-z^2}-\sqrt{3^2-z^2}\right)dz=82.030934\ \mathrm{mm}^3.$$
The gap is 5.005494 mm. [Knob section](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/upto3-checks/merged/window/neck-section.png)

- Knob volumes (mm³) were **21,954.235** reversed, **21,730.764** with the 8 mm bore, **21,953.762** off-axis and **21,950.899** across the D corner.
- Opposite plane, Reverse off gave **21,954.235** in v33 and **21,950.969** under v32’s saved rule. Hole supplies the signed direction.
- Removal (mm³) was **779.369** through the pillow base, **82.031** from outside the tube or inside its bore, **43.776** from within its wall, and **69.362** across the keyway.
- Sphere overlaps (0.001/0.01/0.03 mm) and rear-wall chord-tolerance cases still refuse. The post-cut check independently caught the nick.

Table change for `knob-hole-timeout.solid | Hole 1 #13`.

```diff
- failed: Hole 1: Up to Next meets the side of Extrude 1 along Arc 1 again before the whole profile clears the curved face (the side of Revolve 1 along Line 2). Choose Blind or Up to Face.
+ exact | 21954.234547 mm3 | 5722.1272 mm2 | 33 faces | 71 edges
```

Changed `CHANGELOG.md`, engine `{digits,exact,lib,extrusion_end/first_wall,extrusion_end/first_wall/band}.rs`, model test `up_to_next_drills.rs`, and `tools/gate/volumes.txt`. 1,752 tests passed, 8 ignored. All 36 demo runs passed. All 38 bodies matched.
