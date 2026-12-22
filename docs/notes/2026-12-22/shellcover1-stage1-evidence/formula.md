### Hand figures

`hand.py` subtracts inner volume and adds both closed skin areas less twice each inner mouth. A prism of section S and perimeter P has volume SL and area 2S + PL. Shorten the inside by t per kept end.

* Box 48 × 56 × 32 on Z, optionally with a coaxial through Hole of radius 4. Inset the rectangle by t, enlarge the bore to 4 + t, subtract its disc and add its circumference. For the plain box side pick exchange X and Z.
* Small 20 × 12 along 24 Y and large 128 × 64 along 96 X. One fillet of radius 2 or 16 removes (1 − π/4)r² and shortens P by (2 − π/2)r. Use max(r − t, 0) inside.
* Revolve R10 × 24 along Y uses R − t inside. Post R12 × 20 along Z has a 1.5 top bevel. At offset u use r = 12 − u, bevel height max(0, 1.5 + (√2 − 1)u − u if the top is kept, omitting that final subtraction if open). Integrate πr² on the straight part and the conical frustum to radius b, clipped at zero. Sloping area is π√2(r² − b²). At t = 8 the open-top inset closes before reaching the top. The sampled straight lip still cuts through. That needs a separate wall check.
* L along Z uses inset leg (20 − 2t) × (40 − 2t), plus arm width max(3 − 2t, 0) extending 20 beyond it, or 20 + t when +X is open. Sum exposed edges for P.
* Lip 2176 is an 8 × 4 section along 6 Y with four 1.2 bevels at −Y. Apply the same bevel rule as the post to both dimensions. Integrate width times depth and the perimeter times slope factor 1 or √2. Stop where depth vanishes. At t = 1 the sealed result is 131.061229 mm³ and 271.886626 mm².

## 5. Other triangle features

At X = 10⁷ the small filleted stock and all four descendants were triangles. Final and forced mesh agreed. All eight intervals include the hand values (`other.log`).

| Feature | Hand V | V ± doubt | Hand A | A ± doubt |
|---|---:|---:|---:|---:|
| Through Hole Ø4 | 5588.602 | 5588.663 ± 20.948 | 2119.345 | 2119.386 ± 97.937 |
| Chamfer 1 | 5727.398 | 5727.420 ± 32.796 | 1978.623 | 1978.628 ± 146.786 |
| Rib 6 × 4 × 2 | 5787.398 | 5787.420 ± 20.796 | 2057.681 | 2057.686 ± 97.786 |
| Pattern, two 40 apart | 11478.796 | 11478.841 ± 41.591 | 3987.363 | 3987.373 ± 195.572 |

From stock 5739.398224 and 1993.681409, the Hole changes V and A by −48π and +40π, Chamfer by −12 and 24(√2 − 2) − 1, Rib by +48 and +64, Pattern doubles both. Hole and Chamfer already localize the Boolean (`mesh_engine.rs:995,1114`, `finish.rs:606`). Rib and Pattern can use the same underlying union machinery (`mesh_engine.rs:816,1090`). The disjoint copies bypass intersection. None uses the sampled opening prism.
