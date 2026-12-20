p='CHANGELOG.md'
s=open(p).read()
s=s[:s.index('**Thin walls')] + '''**Shell on flat faces** (N-559)

When Shell uses triangles, it can now build the inside directly from
the flat faces of a block, a bevelled block, a straight or drafted
extrusion, or a right-angled part with a narrow arm. Each selected
opening must reach the cavity. Previously the cut could leave solid
stock, lose a wall or tilt the side of a slab. Properties still rounds
approximate measurements, sometimes to a large step.

| Shell | Previous reading (mm³) | Now (mm³) | By hand (mm³) |
|---|---:|---:|---:|
| 100000000 × 120000001 × 60000000 mm block, 0.06 mm wall, +X and both Y ends open | 430000000000000 | 1900000000000000 | 1872000014735999.99 |
| 80 × 60 × 40 mm block, four 1 mm top chamfers, 1 mm wall, bottom open | 192000 | 17000 | 17025.141 |
| 1 km square slab, 10 m high, 0.05 mm wall, top and one side open | 51580000000 | 51500000000 | 51499992450 |

For other shapes, Shell checks the result of the cut. If it detects
missing material or a missing cavity it tells you “The shell did not
leave the requested walls and cavity. Try another thickness.”

- **Still open** — Some Shell refusals suggest a thinner wall even
  where that cannot help, for example with all six faces of a box open
  (`shellsay1`, decision N-493).
''' + s[s.index('- **Still open, as before this version** — An outline'):]
s=s[:s.index('- A Shell built of triangles on a very large block')] + '''- The checks can miss a thin spot on a curved part. On an 800 × 600 ×
  400 mm block with two adjacent top edges rounded to 4 mm and the
  bottom open, the triangle preview has a 1.801 mm wall in one spot
  where 2 mm was requested. The exact final result has 2 mm there
  (`shellcurve1`).
- Shell can refuse an opening with a narrow bevel around it. For
  example, on an 8 × 6 × 4 mm block with a 0.7 mm chamfer around the
  bottom opening, a 1 mm wall would leave 134.615 mm³. The cut gave
  133.867 mm³ and Shell now refuses it. A rounded lip can also fail.
- An exact Shell can give the wrong volume after rounding all four
  top edges of an 800 × 600 × 400 mm block to 6 mm. With a 2 mm wall,
  bottom and front open, Properties shows 2428736 mm³ where the
  volume by hand is 2544886.463 mm³, about 116150 mm³ short
  (`shellmass1`).
''' + s[s.index('- An exact Shell can leave out an inside bevel'):]
open(p,'w').write(s)
