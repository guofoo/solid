# Hand calculations used in stage1_drop.tsv

Lengths in mm, areas in mm², volumes in mm³. The evaluated formulas are in `droptruth.py`. `drop.rs` specifies the selections. `open=1` means the first end. `open=2` adds the other end except on the top-edge box, where it adds the +Z side. All origins in local stock coordinates.

## Common terms

A kept planar support moves inward by t. A flat opening clips the cavity on its original plane. From each outer solid subtract cavity volume. Add both sets of skin areas, subtracting the cavity aperture from each open face instead of adding the corresponding cavity end.

For included angle a and equal bevel legs l, normal depth of the bevel from the apex is l cos(a/2). The sharp corner recedes t/sin(a/2). Hence the surviving leg is

    b = max(0, l − t (csc(a/2) − 1) / cos(a/2)).

A bevel exists strictly above the zero. For a right angle l = c, the reduction is (2 − √2)t. At a non-right angle the exact Chamfer gives l = c cot(a/2) on the measured stock. The mesh Chamfer gives c. For comparability the primary hand volumes use the exact stock, with separate `asStockV`, `asStockA` and `sameStockVerdict` on the other stock. The input ratio column uses the command's c. The projected inner size columns use the route's leg. The inward round is concentric with radius max(0,c − t) convex and c + t concave. At an opening tangent to a convex round with c ≤ t, where no arc survives, I left the ambiguous end treatment unscored.

## Extrusions

Use 40 in Z with −Z open first and +Z second. Compute polygon area A and perimeter P for stock and again for its inset (B,Q). For n openings and h = 40 − (2 − n)t, V = 40A − hB and S = 40P + hQ + 2A + (2 − 2n)B.

* edge and edgeR have one corner of the 80 × 60 rectangle modified. oct has all four corners cut. For u = 0 or t use spans 80 − 2u, 60 − 2u. Each bevel removes b² sin(a)/2 from the section and 2b(1 − sin(a/2)) from its perimeter. For a convex round of surviving radius r remove r²F and 2rF, where F = cot(a/2) − (π − a)/2.
* wedge and wedgeR use vertices (−40,−30),(40,−30),(0,30), with right base corner a = atan(1.5). Scale the triangle by 1 − u(40 + √5200)/2400, then take the one corner as above.
* concaveR removes a 40 × 30 corner from the same 80 × 60 rectangle. The inset has the same cutout dimensions. The rounded reentrant adds (1 − π/4)(c + u)² and shortens the perimeter by (2 − π/2)(c + u).
* L and T use a 40 × 60 trunk and a 40 × c projection on its lower or middle right side. Add 40 max(0,c − 2u) to the inset trunk area. Add 80 to the perimeter only when c > 2u.
* draft uses an 80 × 60 base at Z = 0. At height z the spans are 80 and 60 less twice (cz/40 + u√(1 + (c/40)²)). Integrate their quadratic product for volume and their perimeter times √(1 + (c/40)²) for the skin up to 40 − (2 − n)u.

## Four top edges

top and topR use an 80 × 60 × 40 block open at −Y. At depth d below the inset top, reduce each side of the horizontal rectangle by f(d) = max(0,b − d) for bevel or r − √(r² − (r − d)²) for d < r on the round and zero below it. Integrate the reduced rectangle for volume and its perimeter times the sloping line or arc element for the skin. The round integrals of f and f² over depth are r²(1 − π/4) and r³(5/3 − π/2). Over arc length, the integral of f is r²(π/2 − 1).

For +Z also open, its bevel support starts with cutback c + (√2 − 1)u instead of c − (2 − √2)u. The integral in `topsec` splits at both changes of slope. Two symmetric evaluations per interval integrate its quadratic exactly. For the open round with c > t remove an additional rectangular plug t × (80 − 2t) × (60 − c), replacing its two exposed long faces with the end strips.

## Turned profiles

cyl is R30, cone tapers from 30 to 20, height 60 along Y, lower end open first. cone has a = π/2 + atan(1/6). rev revolves the same cylinder section minus an R8 bore with a straight slanted upper edge. boss adds a 120 × 120 plate from Y = −30 to −10. The root rolls through a quarter circle of radius u. For boss and bossR add π[(30² + 2u²/3)u − 15πu² − (30 − u)²u] to the sharp inset volume. Replace the two root strips by the quarter torus of area 2πu(15π − u).

For slope m = 0 or 1/6, move the radius inward by u√(1 + m²) at fixed height. A segment between radii R and r across height h adds πh(R² + Rr + r²)/3 and π(R + r)√(h² + (R − r)²). For a quarter round of radius b at major radius p add π(bp² + πpb²/2 + 2b³/3) and 2πb(πp/2 + b). The bore grows by u. Opening the rounded upper cap where c > t removes a plug of radius 30 − c and height t.

The separate replay formulas in `hand.py` also account for three R5 corners, the boss root R3, the two R3 bores and the lower aperture. With the demo edit one bore disappears, changing V by −110π and S by −122π.

For rev, clip the upper slant where it reaches the bore radius 8 + u. At t = 5 and c = 15 with one opening the inner cap disappears, leaving a 12 mm radial slant leg ending at Y = 24.928932. With two openings the inset does not reach the second opening when the slant meets the bore early. Those requests are refused.
