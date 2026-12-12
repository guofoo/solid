# port1: changelog piece (for the architect to place)

## Under v0.34.2's corrections (N-196 ruling 2 (iv))

- v0.34.2 as tagged accepts Coincident of a line's own two ends where the line's start lies on a
  circle (the four LineCircle PointOn ZeroLine cells of opens_as_main). It leaves the ends
  4.1e-10 mm apart, changes the circle's radius from 10 to 12.76 mm, and then refuses the next
  Fix as redundant. The port refuses that Coincident: "Line 2 needs two different endpoints."

## Known problems / limits (port1)

- A refusal's list of relations is read from the solve's misses with a relative cut (N-196, a
  stopgap until `conflict1`). A failing row that misses by no more than 1e-8 of the largest
  miss is not named. Measured margins: knob's origin tie, which plays no part, is at 4.6e-9 of
  the largest miss, 2.2 times below the cut. Clevis 6+'s "Horizontal: Line 2", which plays a
  part, is at 2.3e-7, 23 times above. A relation nearer the cut than these could be named or
  left out wrongly.
- In the tracked files, 30 of 312 vertical relations, 17 of 388 horizontal relations and 14 of
  62 typed arc sizes are stored as two numbers that differ by less than the tolerance. On
  v0.34.2's platform, its last bits made nine of those verticals and four of those arc sizes
  one: 21, 17 and 10 are left. The engine does not yet make them one (ruling 6 (ii)).
- Shelled curved bodies are meshed worse on makepad 57c69fb07 (csg_sdf's new cell vertex
  placement, f748b1293, surface_mesh.rs, solve_cell_qef; rows 8 and 9, to the owner). Until the
  exact body arrives, the window writes for a cone r 10 h 20 shelled 1 "about 900 mm3" on
  v0.34.2's platform and "about 900 mm3" on 57c69fb07 (truth 861.017); shelled 2, "about 1500
  mm3" and "about 1000 mm3" (truth 1446.274). The bound behind them grew from 9.4 to 33.0 and from
  36.2 to 159.9 mm3; both stay true. Once exact, both platforms write "volume 861.017 mm3" and
  "volume 1446.274 mm3". The two cells are kept faults in facet_table and in the window's test.
  An STL taken before the exact body carries 862.18 / 864.77 mm3 (shelled 1) and 1450.17 /
  1464.11 mm3 (shelled 2), old / new; the exact body's STL is refused on both platforms ("A
  feature is too fine for STL to keep the surface closed.").
- A sketch that reaches the floor settles twice an edit (N-119), so the channel's close costs 4
  settles where it cost 2 on v0.34.2's platform, against 6 the way before N-156 (row 14).
- The solver is faster on makepad 57c69fb07: settle_cost takes 9.40 s of CPU against 61.05 s
  (four threads); the channel close's test 1.48 s against 39.59 s.
