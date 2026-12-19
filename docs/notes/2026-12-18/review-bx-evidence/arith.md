## My arithmetic for `loftturn1` (worked from the rectangles as the test states them)

First rectangle, as drawn "ccw": (25,-5), (41,7), (35,15), (19,3).
- Sides: (41,7)-(25,-5) = (16,12), length 20, direction (4/5, 3/5); (35,15)-(41,7) = (-6,8), length 10, direction (-3/5, 4/5); (19,3)-(35,15) = (-16,-12); (25,-5)-(19,3) = (6,-8). A 20 x 10 rectangle, area 200.
- Centre: ((25+41+35+19)/4, (-5+7+15+3)/4) = (120/4, 20/4) = (30, 5).
- "cw": (35,15), (41,7), (25,-5), (19,3): edges (6,-8), (-16,-12), (-6,8), (16,12): the same four corners, the other way round. Its first side (6,-8)/10 = (3/5,-4/5) makes the turn -53.13 deg where "ccw" makes +36.87 deg, so the two directions exercise two different turns.

Second rectangle "ccw": (22.5,-10), (46.5,8), (37.5,20), (13.5,2).
- Offsets of the first from (30,5): (-5,-10), (11,2), (5,10), (-11,-2); times 1.5: (-7.5,-15), (16.5,3), (7.5,15), (-16.5,-3); plus (30,5): (22.5,-10), (46.5,8), (37.5,20), (13.5,2). Matches. Sides (24,18) = 30 and (-9,12) = 15: area 450. Centre (120/4, 20/4) = (30,5).
- "cw": (37.5,20), (46.5,8), (22.5,-10), (13.5,2): same corners reversed.

Volume: corresponding corners of two similar, concentric, parallel rectangles 40 apart give a frustum of a pyramid:
V = h/3 (A1 + sqrt(A1 A2) + A2) = 40/3 (200 + sqrt(90000) + 450) = 40/3 x 950 = 38000/3 = 12666.6666667. The test's 12666.666667 is 3.3e-7 off the true value, inside its 1e-5.

Local bounds (the side faces are ruled between corresponding corners, so the extremes are at corners):
u in [min(25,41,35,19,22.5,46.5,37.5,13.5), max(...)] = [13.5, 46.5]; v in [min(-5,7,15,3,-10,8,20,2), max] = [-10, 20].

World mapping from the plane conventions documented on `Plane` (`crates/engine/src/sketch.rs:26-33`), not from the code under test:
- Xy: u=+X, v=+Y, n=+Z: (u,v,h) -> (u, v, h).
- Xz: u=+X, v=-Z, n=+Y (X x -Z = +Y, right-handed): (u,v,h) -> (u, h, -v).
- Yz: u=-Z, v=+Y, n=+X (-Z x Y = +X): (u,v,h) -> (h, v, -u).
The second section's position (40 or -40 along the plane's normal, `[0,0,±40]`, `[0,±40,0]`, `[±40,0,0]`) gives h = ±40.

| Plane, side | Bounds by hand | Test (loft_frames.rs) |
| --- | --- | --- |
| Xy above | [13.5,-10,0]..[46.5,20,40] | line 220: same |
| Xy below | [13.5,-10,-40]..[46.5,20,0] | line 236: same |
| Xz above | x [13.5,46.5], y [0,40], z=-v [-20,10] | line 252: [13.5,0,-20]..[46.5,40,10] |
| Xz below | y [-40,0] | line 268: same |
| Yz above | x [0,40], y [-10,20], z=-u [-46.5,-13.5] | line 284: [0,-10,-46.5]..[40,20,-13.5] |
| Yz below | x [-40,0] | line 300: same |

Corners: Xz: (25,-5)->(25,0,5), (41,7)->(41,0,-7), (35,15)->(35,0,-15), (19,3)->(19,0,-3); at y=±40: (22.5,±40,10), (46.5,±40,-8), (37.5,±40,-20), (13.5,±40,-2). Yz: (0,-5,-25), (0,7,-41), (0,15,-35), (0,3,-19); at x=±40: (±40,-10,-22.5), (±40,8,-46.5), (±40,20,-37.5), (±40,2,-13.5). Xy: (u,v,0) and (u,v,±40). All 48 written corners (lines 222-310) agree with mine.
