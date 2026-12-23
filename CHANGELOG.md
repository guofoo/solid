# Changelog

One entry per version: what a user can now do, and what is known not to work yet.

## v0.34.6 (in work, untagged)

**Known problems found on 2026-12-23 and not yet repaired** (all as before this version)

- A Chamfer or a Fillet that is large enough to reach past the two faces of its edge, into a
  pocket, a plain or tapped Hole, a Shell's cavity, a Rib or a joined body, can be built with
  faces that pass through each other. Properties then writes a wrong volume, area and centre,
  and without "about": in the measured part, where a 2 mm Chamfer just touches a pocket, a
  6 mm Chamfer reads 3804 mm³ where the part is 3852. A Chamfer or Fillet that stops short of
  the pocket is right (`chamferpocket1`, decision N-747).
- A part that is turned and then copied 20 m or more away, by a Linear Pattern of the whole
  body or by a Union with a duplicate, can come out of the exact build as one copy. In the
  measured part (a chamfered stock sketched on the YZ plane and turned 37° about Z, its copy
  20 m along X) the exact body has half its vertices and 2340 mm³ where the two copies are
  4680. At 2 m both copies stand (decision N-744; it goes to the far-frames work).
- A Shell of a Loft between similar hexagons, where one section is not straight above the
  other, can be hollowed with walls that are too thin at the open end, and the volume is
  then written to three decimals and wrong: in the measured part (three hexagons of radius
  20, 26 and 16 mm, each 4 mm further along X, a 2 mm wall, the top open) it reads 8664.016 mm³ where
  the part is 8678.818 (review DF, decision N-748; `lofthex1`).

**Volume of a bent Sweep**

A bent Sweep now shows volume, area and centre within one step of the
last digit shown in the bends we checked, including short arcs and chains
of tangent arcs. The figures can show fewer digits where the tangent legs
matter. A quarter bend made of fifteen 6° arcs with a 5 mm bend radius
and a 2.5 mm round bar now reads “about 38.6” for 38.553 mm³, previously
“about 38.57”. The volume after a Hole also held one step in the drilled
bend we checked.

A 20 mm square swept around
a quarter circle of radius 30 mm has a volume of 18,849.556 mm³. It used
to read “about 18,870”, off by more than two steps of 10. It now reads
“about 18,900”, to the nearest 100. The sections follow the arc except
for the tangent legs at each end (ii-a), so an end stays square to the
wall for a Fillet or Chamfer.

Still open, also present before this change

- A drafted round Extrude from radius 5 to 2.5 mm over 10 mm reads
  “about 457.9” in triangles for 458.149 mm³. At four times the size
  it reads “about 29,310” for 29,321.531 mm³. The exact readings are
  right (`draftdoubt1`).
- Shell can split a bent Sweep into too many selectable faces and
  edges. A hollowed round bar on a 5 mm quarter bend offers 25 faces
  and 7 edges (previously 26 and 5) for 5 faces and 4 edges (`sweepfaces1`).
- A wall Fillet or Chamfer can do the same. On an off-centre rectangular
  section swept round a full circle of radius 30 mm, the Fillet offers
  92 faces and 179 edges (previously 58 and 111), the Chamfer 69 and 196
  (previously 67 and 190). Each should have 5 faces and 5 edges (`sweepfaces1`).
- A Fillet smaller than about 0.05 mm on the end rim of a bent round bar
  or tube is shown as built though it did not run, or ran only a fraction
  of its radius (decisions N-601, N-605).

**Shell on flat faces** (N-559)

When Shell uses triangles, it can now build the inside directly from
the flat faces of a block, a bevelled block, a straight or drafted
extrusion, or a right-angled part with a narrow arm. This also works
on stock that was moved or mirrored before the Shell. Previously the cut
could leave solid stock, lose a wall or tilt the side of a slab. Shell
now allows the extra material where the walls meet inside a sharp notch.
Properties still rounds approximate measurements, sometimes to a large
step. Far from the origin a figure can be about ten times coarser than
before, because the rounding of the place is now counted: on a 200 × 240
× 120 mm part sketched 3 km out with a 0.05 mm wall, Properties read
7677.600 mm³ and now reads “about 7677.6”.

| Shell | Previous reading (mm³) | Now (mm³) | By hand (mm³) |
|---|---:|---:|---:|
| 100000000 × 120000001 × 60000000 mm block, 0.06 mm wall, +X and both Y ends open | 430000000000000 | 1900000000000000 | 1872000014735999.99 |
| 80 × 60 × 40 mm block, four 1 mm top chamfers, 1 mm wall, bottom open | 192000 | 17000 | 17025.141 |
| 1 km square slab, 10 m high, 0.05 mm wall, top and one side open | 51580000000 | 51500000000 | 51499992450 |

If a selected opening cannot reach the cavity, Shell tries the older
cut. It checks the result. If it detects
missing material or a missing cavity it tells you “The shell did not
leave the requested walls and cavity. Try another thickness.”

A Shell inside a part that a Shell has already hollowed could run
without end, or come back solid or with the wrong inside and no word. An
800 × 600 × 400 mm block drafted 25 mm, hollowed to a tube with 120 mm
walls and then shelled again at 58 mm with one end open, was stopped
unfinished after 105 minutes before this version. It now builds in about
a second, and its volume, 103661401.55 mm³, is the figure by hand.

- **Inside bevels in Shell** (`shelldrop1`, decisions N-552, N-567, N-645) — An exact
  Shell on a chamfered part now keeps the inside bevel where it survives the wall
  thickness. Solid also measures the inside walls against the outside faces at sample
  points and withholds an exact result whose wall comes out thinner than asked. Of 94
  parts a reviewer compared by hand (boxes, cylinders and two plates, with none to three
  faces open), 19 that read a wrong exact volume now read the right one, 7 closed ones
  are rebuilt from triangles and marked "about", and none that was right changed. On the
  plate of the version 0.16 demo, Shell 1 now reads 20034.231 mm³ and 20737.472 mm² with a 2 mm wall (where it read
  20030.879 mm³ and 20749.7 mm² with a 1.768 mm wall at the boss bevel), and 19688.656 mm³
  and 20354.197 mm² after moving Union 1 to X = −8; `demos/v0.16.sh` now checks those
  figures.
- **Shallow arcs in Shell** (`shallowarc1`, decisions N-493, N-523, N-587) — Shell now
  keeps the slight curve of a shallow arc instead of falling back to a flattened copy,
  checking that the whole curved surface stays at the requested wall thickness rather
  than testing only isolated points (three kinds of hand-made surface still pass that
  check: see "Still open" below). In a 40 × 20 × 10 mm outline whose upper edge bows
  out by 0.001 mm with a 2 mm wall, Shell now builds exact with one face open
  (3392.06 mm³, matching 3392.056 mm³ by hand) and with both ends open (2240 mm³,
  matching 2240.004 mm³ by hand), keeping the slight curve on the inside wall. **Still
  open:** with three faces open, some parts still fall back to triangles and lose the
  slight curve (showing "about 1920 mm3"); approximate triangle builds can still flatten
  a very slight curve; and an extremely shallow arc (a bow below roughly 1.25 × 10⁻⁷ of
  its chord) can still become straight.
- **An exact Shell's walls are bounded over each whole face** (`shelldrop1`, decisions
  N-645, N-656, N-668, N-671) — The check that an exact Shell's inside faces stand one
  wall from the outside ones is now a bound over the whole of each face, to 0.000001 mm,
  where it was a set of sample points. The three kinds of surface made by hand that
  passed it (a flat floor tilted by 0.0000007 mm over 20 m, a bevel cutter moved sideways
  by 0.00000025 mm, a bevel whose outline doubles back on itself) are refused. The bound
  counts what the numbers themselves can hold where the part stands, so it also decides
  far from the origin: a flat face is certified up to 1,100 km (1.1 × 10⁹ mm) out. A post
  of radius 12 mm and height 20 mm with a 1.5 mm chamfer on its top edge and a 2 mm Shell
  open at the bottom, sketched 262 m, 500 m and 3.5 km out along Y, is exact at
  3314.983 mm³, the figure by hand, where it was rebuilt from triangles. No Shell a
  reviewer compared lost its exact build (124 places, 109 tracked parts).
- **The direction of a bevel's stored face is bounded over the whole face** (`shellnet1`,
  decisions N-671, N-693, N-697) — The surface a bevel on a round part is stored as was
  checked for direction at the middle of the face. The check now bounds its distance and
  its direction over the whole of the face, to 0.000001 mm and 0.0000000001 rad, with one
  spacing of the numbers where the part stands, over the face's own width, allowed on top.
  A stored face tilted by hand 2% over that limit is refused, at the origin and 262 m out,
  and one 2% under it passes. The posts above (262 m, 500 m and 3.5 km out along Y) stay
  exact at 3314.983 mm³. Of 180 Shells a reviewer built on both versions none lost its
  exact build or moved a figure. The check takes at most 1.05 times the CPU it took.
- **Still open** (`shelldrop1`) — The same post sketched 262 m out along X is not
  certified exact where along Y it is: the curve its bevel is turned from is held to
  0.0000000001 rad with no allowance for the spacing of numbers out there. No figure is
  wrong, and it was so before (`shellgen1`, decision N-697). The quick path for a cone,
  a sphere and a torus compares
  the inside face with the outside one at one place: a cavity made by hand 1.6 times the
  distance out passes, and no command of Solid makes one (`lawvarms1`, decision N-658).
  A closed cylinder of radius 30 mm with a 1.5 mm chamfer and a 2 mm wall is rebuilt
  from triangles and reads "about 31000 mm3" where the body by hand is 31518.447 mm³
  (`shellabout1`).
- **Shell across a narrow neck** (`shelldrop1`, decisions N-659, N-660) — On a part with
  a curved face, a Shell whose walls close a neck narrower than two walls now builds
  exact where it was rebuilt from triangles, and the part is written to STEP where it
  was left out. Two 20 × 20 mm chambers joined by a 10 × 2 mm neck, extruded 10 mm, with
  a 2 mm Hole through one chamber and a 2 mm Shell open at the top, now read
  4296.002 mm³, the figure by hand, and read back from STEP as the same body.
- **One rule for a Shell's inside corners** (`shellcorner2`, decisions N-660,
  N-702 and N-722) — The cavity's corner between two flat faces is sharp, also
  when the part has curved faces elsewhere. An L of 40 × 40 × 10 mm with a 2 mm
  Hole away from the corner and a 2 mm Shell open at the top reads 5026.779 mm³;
  it read 5019.911 with the corner rounded. **Still rounded, as before:** a
  corner beside a curved face (a boss's root, a blind hole, a counterbore, two
  crossing cylinders) and any part that has one of those, a neck closed by the
  walls (the two chambers above with the Hole: 4296.002 mm³), a rounded end
  where the sharp body cannot be verified, and a Shell built from triangles. A
  file saved before with a Fillet or a Chamfer on the rounded strip's own edge
  opens with that feature failed ("The edge is no longer at the stored point.
  Pick it again."); picking the edge again repairs it.
- **Repaired** (`shellcover1`, decisions N-589, N-676 and N-714) — A selected
  opening could stay covered, and the part was shown as built. On an L with a
  20 × 40 × 20 mm leg and a 20 × 3 × 20 mm arm, picking the end of the arm and
  asking for 2 mm walls left a sealed cavity in the leg (7984 mm³ and
  7736 mm²). A Shell whose picked face does not open into the cavity is now
  refused: "A picked face is still covered. Try a thinner wall or choose
  another opening." Of 620 Shells measured, 102 kept a picked face covered:
  the 52 where the walls do not fit across the opening are refused, and the 50
  far from the origin on a part with a curved face now open, because a Shell
  from triangles is built where its stock is (`fartriangles1`, decision
  N-668). The post of radius 12 mm and height 20 mm with a 1.5 mm chamfer on
  its top edge, 10 km from the origin, with a 2 mm Shell open at the bottom,
  kept its bottom closed at 3942.54 mm³; its triangles now give 3310.1 mm³
  with an allowance of 252.1, which holds the 3314.98 by hand. The price: far
  from the origin some Shells show one digit fewer (a part with a large fillet
  10 km out reads to 0.01 mm³ where it read to 0.001).
- **Still open** (`wallsclose1`, decision N-714) — Two Shells whose walls fit
  are refused with "The shell walls do not close. Change the thickness or
  choose another opening." when they are rebuilt from triangles: a Loft
  between three sections with walls of 1.1 or 1.6 mm (2952.234 mm³ by hand at
  1.1 mm), and two cylinders 1 km from the origin on a diagonal (4683.212 mm³
  by hand). This was so before this version too.
- **Still open** — About 100 km from the origin a Shell on a Loft between two equal
  L-shaped sketches can be written as the whole Loft. With a 0.5 mm wall it reads
  19999.999996 mm³, to a thousandth, where the shelled body by hand is 1900.232 mm³:
  nothing was hollowed. Near the origin the same part is right. It is repaired with
  the covered opening above: the Shell is built where its stock is (decision N-688).
- **Still open** — Some notches give the wrong inside shape. On a
  60 × 60 mm square with a 20° notch 22 mm deep, extruded 30 mm with
  the top open and 0.5 mm walls, Shell gives 5812.405 mm³. Extending
  the inset faces to their intersection gives 5841.854 mm³.
- **Still open** — Some Shell refusals suggest a thinner wall even
  where that cannot help, such as when no face is left to form a wall.
  So far from the origin that a wall can no longer be told from the
  rounding of the place (about 560,000 km for a 0.05 mm wall), Shell
  says “The body could not be hollowed with 0.05 mm walls. Try a thinner
  wall.” and does not name the distance (`shellsay1`, decision N-493).
- **Still open** (`shellwalls1`, decision N-650) — From about 280,000 km
  from the origin outward, Properties can write the centre of mass of
  such a Shell to 0.001 mm where it is known less finely. A part 5.5
  million km out read Cx 5519117041771.272 mm where the figure by hand
  is 5519117041771.471. Volume, area and sides are right there. A sketch
  cannot be drawn more than 100 km out; the offset of a Mirror or a
  Pattern can reach that far. Before this version these Shells were
  refused.
- **Still open, as before this version** (`shellwalls1`, decision N-650)
  — A Shell that is moved after it is built can read a volume outside
  its step from about 335 km from the origin. A 200 × 240 × 120 mm box
  with 0.05 mm walls and both ends open, moved 334.664 km along each
  axis and combined with a 1 mm box beside it, reads 7678.602 mm³ where
  the figure by hand is 7678.6. At 10 km and at 33 km the figures are
  right.
- **Properties shows a long figure whole** (`propswrap1`, decisions N-650,
  N-676) — A figure or a reason too long for its rows now takes the rows it
  needs, where the line with the volume of the first block of the table above
  was cut off. The panel grows downward by whole rows and keeps that height
  while the same item is selected, so the fields below do not move while you
  work on it; selecting another item, Escape, deleting the item or rolling back
  above it lets it go. On an ordinary part nothing in the panel moves by a
  pixel.
- **What moves the fields when a build settles is held as a table**
  (`propsrows1`, decisions N-676, N-700, N-717) — When a build settles, the
  fields below the figures move at most once, downward, by whole rows, and
  never upward. Of the 82 ends a build can settle on, 58 move nothing on a
  part whose figures fit. The 24 that move the fields: a Shell's reason of
  four rows (a wall thicker than a round beside it, or than the part: one
  row), of five (two rows) and of six (a wall just over a round: three rows);
  the reason of a Chamfer cut in triangles on the body before it (two to six
  rows, by its length); a refusal with a recovered body (two rows; four to
  eight with long names) or with none (up to six); a Fillet's or Chamfer's
  reason of six lines (three rows); a body too large for its figures settling
  from an empty preview (two rows); and the longest reasons beside Rebuild
  (three and four rows). The first Rebuild of a session takes four rows where
  it took five, and the first frame that shows the Rebuild button is the
  settled one. The space beside the Rebuild button is read from the button
  itself, so a text within 2 points of a row's end no longer takes a row it
  does not need, and the table's guard compares every fixed reason's words
  with the engine's (`rebuildsay1`, decision N-731).
- **Repaired** (`rebuildsay1`, decisions N-687 and N-731) — When the exact
  build ends because its worker could not start or stopped, Properties reads
  "approximate: the exact worker could not start" (or the worker's own
  sentence) with "about" figures, and now offers Rebuild beside the reason.
  Pressing it starts the build again and changes nothing in the document. The
  button's width is taken from the button itself, so the panel does not shift
  after its first frame.
- **Still open** (`workersay2`, decision N-731) — When the worker stops before
  a feature has any preview, the feature's row reads "(failed)", Properties
  offers no Rebuild and says "Press Use Pick, then click the new edges", which
  is advice for a lost pick and wrong here; and the status line can keep
  "Rebuilding Part N" after a rebuild that settles approximate again. Rebuild
  in the row's menu, or Ctrl+B, builds it again. No command stops the worker:
  it takes a fault in the worker itself.
- **Repaired** (`ribdraft1`, decisions N-679 and N-691) — A Shell made a wall
  too thin beside a step on a part that also has a leaning flat face. A
  drafted 80 × 60 mm block with a Rib read 8006.971 mm³ and 32167.946 mm²
  with 0.5 mm walls, and the wall at the foot of the Rib was up to 0.015 mm
  thinner than asked. It now reads 8007.189 mm³ and 32168.791 mm², the
  figures worked from the planes alone. One step on such a part is right.
- **Repaired** (`mitrefall2`, decisions N-706 and N-719) — On a part with flat
  faces, a leaning face and more than one step, a Shell could be a few mm³ off
  with no word, or refused though the walls fit. A block 80 × 60 × 40 mm drafted
  inward, with a 20 × 12 × 12 mm Rib and a separate 12 × 12 × 12 mm boss on top,
  shelled 1 mm with the bottom open, read 16306.588 mm³ and now reads 16307.988,
  the body by hand; at 2 mm it now builds. Where the corners of such a Shell
  cannot be verified it is refused and no figure is written: "The shell's inner
  corners could not be verified. Try a thinner wall or change the shape near the
  corners." (the block with a narrow second boss and a wall of 2.5 mm read
  37973.150 mm³ for 37977.170).
- **Still open** (`mitretopo2`, decisions N-719 and N-727) — That refusal also
  takes Shells that were right: a part with a bevel or a draft whose wall fills
  an arm or a boss. An L with a 16 mm arm, 30 mm high, with a 2 mm Chamfer on a
  top edge and a wall of 8.5 mm, bottom open, was built from triangles and read
  about 54000 mm³ for 53960.5 by hand; it is now refused. So are a T and a U of
  that kind, a block drafted along one axis with a boss that a wall of 4.5 mm
  fills, and three wedge-shaped Lofts at walls of 4 and 4.05 mm. A thinner wall
  builds.
- **Still open, as before this version** — A second Shell on a round
  part still uses the earlier method, which took 40 to 140 times longer
  on smaller copies of the drafted tube above. Whether it can run
  without end on a round part has not been measured (`shellend1`).

**Measurements on approximate bodies** (N-412)

After a Fillet or Chamfer, Properties allows for how much material the
finish changed. A copy or a later cut keeps that allowance. The sizes
also say only as much as the triangles can tell us. If the volume is
unavailable, you can still read the area when it is known. A Shell whose
walls do not close asks you to change the thickness or the opening.
Shell accepts walls from 0.05 to 100000 mm. Thinner walls used to build
approximately, sometimes with missing or extra material. Even a thinner
wall that came out right now fails, and so does a wall over 100000 mm,
which built before. The saved feature stays in the file.
Select a failed feature and the bar names the body measured in Properties,
even when several features failed, and whether you select it before or
after its failure arrives.

If rounding would turn a positive measurement into zero, Solid leaves
it out or says it is unavailable. This includes an edge length and the
total length of selected edges. A dash (—) marks a missing size or centre
coordinate. Turning a thin part can change which centre coordinates
are useful. An exact centre keeps all three.

**Approximate Fillets and Chamfers must close as a solid body** (N-526, N-602)

When a Fillet or Chamfer falls back to triangles, Solid now fails the
feature with a sentence whenever the result does not close without gaps,
a cutter does not form a solid, the cut lands outside what the stock and
the cutters allow, or a picked edge stays unchanged. A part away from
the origin gets the answer the same part gets at the origin: a Fillet or
Chamfer of 0.005 or 0.01 mm on a 20 mm box 50 to 100 m from the origin
builds as it does at the origin. An open mesh with uncut corners is no
longer shown (for example, a 2 mm Chamfer on a 20 mm cube with a 2 mm
corner Fillet, which previously showed an open body with an uncut corner
and “about 8000 mm3” where the part by hand is 7906.643 mm³).

**Still open**

- An approximate Shell is checked for gaps. We compared measurements
  with hand calculations on nine kinds of test part. Other shapes still
  depend on the platform cutting the cavity correctly. For example,
  a 0.06 mm wall on a cone 20 mm across at the base, 12 mm at the top
  and 24 mm high, open at the top, is refused with “The shell walls do
  not close” even though a cavity fits.
- The gap check can miss a notch shallower than five billionths of the
  longest side. In tests with artificial meshes it can also accept a
  reversed inner solid or coincident opposite faces inside a larger body.
- When a different part is selected, the failure summary can still say
  which body survived in the failed part.

- The checks can miss a thin spot on a curved part. On an 800 × 600 ×
  400 mm block with two adjacent top edges rounded to 4 mm and the
  bottom open, the triangle preview has a 1.801 mm wall in one spot
  where 2 mm was requested. The exact final result has 2 mm there
  (`shellcurve1`).
- Shell can refuse an opening with a narrow bevel around it. For
  example, on an 8 × 6 × 4 mm block with a 0.7 mm chamfer around the
  bottom opening, a 1 mm wall would leave 134.615 mm³. The cut gave
  133.867 mm³ and Shell now refuses it. An 800 × 600 × 400 mm block
  with a 0.75 mm round around the bottom opening and a 0.5 mm wall
  is also refused. Its volume by hand is 878842.455 mm³.
- An exact Shell can give the wrong volume after rounding all four
  top edges of an 800 × 600 × 400 mm block to 6 mm. With a 2 mm wall,
  bottom and front open, Properties shows 2428736 mm³ where the
  volume by hand is 2544886.463 mm³, about 116150 mm³ short
  (`shellmass1`).
- **Repaired** (`exactdoubt1` with `centretiny1`, decisions N-543, N-673
  and N-677) — An exact body on a part 20 m across or more, or a smaller
  one far from the origin, could show a volume whose last digits were
  wrong: a 20000 mm cube with a 0.1 mm wall, open on three sides, read
  119999600.003 mm³ where the body by hand is 119999600. An exact body's
  volume now counts the rounding of doubles at its furthest coordinate
  over its whole surface, and that cube reads 119999600. The price is a
  true figure with fewer digits on very large or very distant parts: a
  plate 28000.4 × 0.5 × 24000.6 mm reads 336013200.1 mm³ where it read
  336013200.12, and the Shell of a circular Pattern 100 m out goes from
  thousandths to hundredths. A centre coordinate smaller than its own
  doubt is written as 0, not as −0.000002. Ordinary parts and approximate
  bodies read as before.

- After a Fillet or Chamfer on an approximate body, Solid allows for
  the whole change the finish made. That can cost useful digits. An area
  of 6996.076 mm² can read “about 10000 mm2” and a volume of 5750 mm³
  can read “about 5800 mm3”. A face uses the whole body's allowance
  and often has no area figure left.
- A Fillet or Chamfer on an approximate body can stop short where the
  body widens at the end of the edge, leaving a corner uncut.
- A Shell on a round approximate body can be thicker at the open rim.
- A Fillet built of triangles on a curved face (such as a cut cylinder,
  sphere or torus) can be shallower than a rolling-ball round and show
  an “about” volume outside its stated allowance (for example, a 4 mm
  Fillet on a halved torus reads “about 10000 mm3” where the true
  volume is 8670.573 mm³). Tracked as `filletcurve1`.
- A Fillet built of triangles on a curved face whose radius exceeds the
  local wall thickness (for example, a 4 mm Fillet on a 5 mm thick slice
  of a cylinder of radius 20 mm) can still build as a closed flat-sided
  cut instead of failing. Tracked as `filletcurve1`.
- A bent Sweep built of triangles can show an “about” volume outside
  its written step: a 20 × 20 mm square swept 90° around a 30 mm radius
  reads “about 18870 mm3” (step 10) where the true volume is
  18849.556 mm³. Tracked as `sweepdoubt1`.
- A Fillet or Chamfer built of triangles that is smaller than about a
  hundred-millionth of a millimetre on a 20 mm part is shown as built
  whether or not it changed the body: at that size triangles cannot tell
  the two apart. As before this version.
- Where the exact kernel gives up on a Fillet and triangles take over,
  the same part can be refused in one place and built in another. A 4 mm
  Fillet on a 60 × 30 × 20 mm plate with a centred R4 slot, built of
  triangles, is refused at the origin (“could not be closed as a solid
  body”) and builds 100 m away. In the app this plate builds exactly, at
  31551.773 mm³, in both places, and no wrong body is shown either way
  (`oneframe1`).
- A Fillet of about a ten-millionth of a millimetre on a part some 100 m
  from the origin is refused (“did not change one of the selected
  edges”) where the same part at the origin builds. Before this version
  that part was shown unchanged with no word.
- Far from the origin, Properties can write the volume of a Fillet or
  Chamfer built of triangles with fewer digits than the body would bear.
  The figure shown is true to the digits written. No part within 100 m
  of the origin is known on which a person sees the difference
  (`spreadplace1`).

**Chamfer cuts Size along each face where both faces stay straight across the bevel** (`chamfersize1`, decisions N-412, N-445, N-465, N-477, N-497, N-501, N-511, N-522, N-529, N-609, N-628)

A Chamfer's Size is the distance from the edge along each adjacent face on both
the exact and triangle builds. Previously the exact build used the rolling-ball
radius Size without checking the built rails, so on a non-right-angle edge it
cut more than Size on an acute edge and less on an obtuse one, and on a face
curving across the bevel it moved both rails away from Size even at a right
angle. Now the exact Chamfer scales the rolling-ball radius to `Size * tan(a/2)`
after an early dihedral-angle check (refusing edges whose sampled angle varies
by more than 0.001°, flips between outside and inside, or does not separate two
measurable faces with surfaces), and then measures the built rails against the
pre-chamfer edge and faces: 33 samples per knot span plus the original edge's
interior knots on each built rail edge, the vertex distance where a rail shrinks
to a vertex (such as a Chamfer at a neighbouring Fillet's radius), and merged
bevels built from smooth-connected picks (such as an edge split by a vertex).
Any measured rail sample more than 1e-6 mm off Size, or whose midpoint between
rail and edge stands more than 1e-6 mm off the pre-chamfer face, refuses the
exact Chamfer in plain words. Where a rail cannot be found or measured (such as
a face completely consumed when Size equals its width, a sample that cannot be
dropped onto the edge or face, or a rail overhanging the end of a non-line,
non-circular carrier), the measure does not refuse and the exact Chamfer stands
as it does on `main`. Flat or planar faces meeting at any constant angle (convex
or concave), cylinder rims, and cone rims build exact where the chamfer fits
and the kernel builds them (a 60° edge whose face is 3 mm wide now takes a 2 mm
Chamfer exact instead of failing for lack of room). Right-angle edges between
flat faces and on cylinder rims keep the same cut and volume to the last digit.

A saved part with an exact Chamfer on a non-right-angle edge between straight
faces — such as the rim of a tapered Loft or a Cone — now builds to the new
equal-distance size when it is opened (cutting less than before on an acute
edge or rim, and more on an obtuse one); no tracked part has one. The window
gives no word of the change on opening (the title gets no star, and Properties
shows the new exact figures with no "about"), and Save rewrites the same bytes
once the file is in the writer's own form (a hand-authored file may still be
normalised on its first save), so an older build opens the same file as the old
shape. A saved part whose Chamfer bordered a face curving across the bevel (such as a
flat cut along a cylinder) or ran on round a Fillet on a leaning wall (where the
angle between the faces changes along the Fillet's arc, such as a Chamfer on the
side edge of a Loft that widens, after a Fillet on its bottom edge) now opens as
"about", with the reason in Properties. Where the exact kernel builds the body
before the Chamfer, the Chamfer is cut in triangles on that body's own triangles,
at Size along each face, where that cut closes and cuts every edge of the run round
the Fillet's arc (decision N-630). Where the faces meet at more than a right angle
that removes more than the build before this version, which set back less than Size
there, and where they meet at less it removes less. Where that cut does not close,
as near the size that just fits (on the Loft below, a Chamfer from about 1.95 mm to
just under the Fillet's 2 mm), the exact kernel builds the Chamfer as it did before
this version, by its rolling ball, and Properties says that it is set back by less
than its size where its faces meet at more than a right angle and by more where they
meet at less (decision N-640). Either way the pick runs on round the Fillet's arc as
it did before this version and every edge the build before this version cut is cut;
on the Lofts measured (16 × 8 to 30 × 15, leaning, tapered, steep; Sizes 1 to 1.999,
four scales, three places, every pick) the Chamfer fails only where the build before
this version failed. For example, a Loft from 16 × 8 mm to 30 × 15 mm
over 40 mm with a 2 mm Fillet on its bottom +Z edge and a 1 mm Chamfer picked on its
side edge, the Fillet's arc or its bottom +X edge was built exact at 10873.374 mm³
before this version and reads "about 10900 mm3" here, where the run cut at Size is
10871.676 mm³ by hand; with a 5 mm hole through it as well
(`docs/notes/2026-12-15/review-bq-evidence/parts/m-rect-top-together.solid.unchecked`)
it read "volume 10126.35 mm3" and reads "about 10100 mm3", where the run cut at
Size is 10124.649 mm³.

**Still open**

- A Chamfer on an edge where either face curves across the bevel (such as a
  flat cut along a cylinder, a cut sphere or torus, a bent Sweep's cap, or a
  one-sided bumped Loft) or where the bevel cannot stay at Size along its whole
  length (such as an edge whose angle varies along its length — including a
  side-edge Chamfer that runs on round a Fillet on a leaning Loft wall — turns
  from an outside to an inside corner, or has a hidden single-span bump) has no
  exact equal-distance cut yet. The exact kernel refuses it in plain words and
  Solid builds it, "about", by the first of these that can be made. Where the
  kernel builds the body before the Chamfer: in triangles on that body's own
  triangles, where that cut closes and cuts the whole run round a Fillet's arc,
  at Size along each face, wherever it was picked, with the kernel's sentence;
  else by the kernel as before this version, by its rolling ball, with a sentence
  that says it is set back by less or more than its size where the faces do not
  meet at a right angle. Else by the triangle route alone. The allowance of a cut
  at Size is the whole of what the Chamfer removed: the Loft of the saved-part
  passage above reads "about 10900 mm3", to the hundred, where the exact build
  before this version read 10873.374. That of a Chamfer built as before is what it
  removed, times one and a half of the most the angles along its edges let the cut
  at Size remove, less one, and never less than what it removed: past about 109.5
  degrees the cut at Size removes more than twice what the rolling ball does.
  Where the kernel makes the Chamfer at Size but its body is not taken (its
  triangles, its volume or its finish fail their check: a drafted circle's rim
  at (237, −145, 119) mm bevelled at 5.9994 of the 6 mm that fit leaves a top
  disc 0.0012 mm across, too small for the window's triangles that far from the
  origin), the same chain builds it, with words that say why the exact body was
  not taken and how it was built instead (decision N-663): the rim is cut at
  Size in triangles, and its figure holds the cut at Size, 1640.752 mm3. Of the
  ends the chain would take, an exact build that runs out of time is left to
  Rebuild, which may finish it, as on `main`, and one whose worker could not start
  or stopped keeps `main`'s words; a Chamfer refused for its own size, a build
  that is stopped and a part with no exact body before the Chamfer are not the
  chain's. The chain is entered whatever feature of the part ended the exact
  build: on the shaft of by-hand session 13, whose Linear Pattern of holes is set
  to a spacing of 5 mm where the holes touch, the kernel cannot verify the Pattern
  and Properties reads "about 60 x 28 x 28 mm, about 28000 mm3" and, below it,
  "approximate: The exact body was not taken (the exact kernel could not verify
  this shape), so the Chamfer is cut at its size in triangles on the exact body
  before it."; its figure, 28279.143 ± 50.291 mm3, holds the 28279.782 by hand. The sentence names the Chamfer where
  it was the Pattern that the kernel could not verify (`propsrows1`). The kernel's
  build as before this version is taken only where its triangles, in the window's
  single precision, close and agree with its volume where the Chamfer is cut, as
  `main` held it; where they do not, the triangle route alone builds the Chamfer
  if it can. A placement far from the origin after the Chamfer is not covered by
  that check (`farpicture1`, below).
  Where the chamfer does not fit, or neither the cut on the kernel's triangles nor
  the kernel's build as before this version can be made, the build is the triangle
  route's alone, as on `main` where its exact build fails: where it
  makes a closed body the Chamfer changed, that body is shown "about" with the
  kernel's sentence, and on a run round a Fillet it can leave edges of the run
  uncut (a 3 mm Chamfer picked on the side edge of that Loft cuts the side edge,
  part of the Fillet's arc and not the bottom edge); where it does not, the
  Chamfer fails with the kernel's sentence (a 1.5 mm Chamfer on the top edge of
  a 20 mm cube after a 1 mm Fillet on the edge beside it). On a Loft the kernel does not build (one of three sections, for
  example), the triangle route's own Fillet on a leaning wall ends in the plane
  of the bottom edge, so there is no run round its arc to follow: a Chamfer
  picked on the side edge cuts that edge and part of the arc and leaves the
  bottom edge sharp, and one picked on the arc is refused ("could not verify"),
  as on `main`. (A twisted Loft is already built approximately upstream before
  Chamfer runs.)
- **A Chamfer wider than the face it runs onto is refused** (decision N-670) —
  The Chamfer fails with the face's width and the size it needs ("The face of
  Extrude 1 is 1.5 mm wide beside this edge. A 1.6 mm chamfer needs 1.6 mm."),
  the body before it stays exact and later features are built on it. Before this
  version an exact Chamfer on an edge of more than a right angle was set back by
  less than its Size (0.924 mm for a Size of 1.6 at 120°), so it fitted on a face
  where the cut at Size does not: a saved part with one opens with that Chamfer
  failed. Carrying the cut across the narrow face is tracked as `chamferwide1`.
- **A Chamfer a hair short of its face's width** (`chamferweld1`, decisions N-674,
  N-694 and N-713) — An exact Chamfer whose Size is within about 0.00005 mm under
  the width of the face it runs onto has its rail welded to the next corner, and
  the sliver between them goes. The figures now say so: on a 200 mm edge beside a
  face 1.5 mm wide, Size 1.49999 reads 36375 mm³, to the nearest 1, where it read
  36374.999 to a thousandth for a body of 36375.003 by hand. The price is digits:
  of 285 Chamfers that fit near a width, 102 show a coarser volume, the coarsest
  to the nearest 100 mm³. Up to 0.0001 mm over the width the Chamfer is exact
  with a larger allowance, "about" or failed, by the angle of its edge; from
  there on it is refused.
- **Still open** (`chamferweld2`, decision N-713) — The weld is seen at the end
  of a face only. Where the rail comes that close to a corner along its run (a
  V-notch or a square notch in the face, a bore across it, a neighbour at 15°)
  the sliver still goes with no word: with a V-notch 2 mm from the edge, a
  Chamfer of 1.999955 reads 2339.996 mm³ to a thousandth where the body by hand
  is 2340.003. This was so before this version too.
- **A Chamfer in triangles beside faces that flare** (`chamferflare1`, decision
  N-673) — After a Hole, a Chamfer built in triangles on a short edge between
  faces that flare apart can carry an allowance that misses the cut at Size
  (6552.291 mm³ with an allowance of 19.714 where the cut at Size is 6531.870
  by hand). As before this version (6553.239 with 16.156).
- **The picture far from the origin** (`farpicture1`, decision N-674) — A body
  built from triangles, placed about 100 m from the origin and patterned, can
  show collapsed triangles where a feature is smaller than the window's single
  precision resolves there (a step of 0.0075 mm). Its figures hold. As before
  this version.
- **Triangle route limits (`chamferabout1`, decision N-511)** — On a curved
  face, an approximate Chamfer built by the triangle route can miss its own
  written doubt and step (for example a cut cylinder of radius 20 at `h = 5`,
  Size 8 shows about `31890` mm³ against `31694.236` mm³ by hand), and on a
  tangent chain the triangle route does not follow tangent edges and can leave
  an unchamfered corner.
- **Midpoint aliasing across the bevel (`chamfermid1`, decision N-511)** —
  Straightness across the bevel is checked at the midpoint between each rail
  sample and its dropped point on the edge (and at 33 samples per rail span,
  so variation strictly between samples at the 1e-6 mm boundary is bounded by
  the sampling density). An imported curved wall that bumps between the edge
  and the rail and returns to the tangent plane at both the midpoint and the
  rail passes as exact (for example `ac0.05`, written exact at `19960` mm³
  against `19960.215` mm³ by hand), as on `main`.

**The December 10 platform update**

Solid now builds on the platform updated on 2026-12-10. The sketch solver used by
earlier versions is included in the source tree, so sketches open, follow their
parts and save as before.

The updated platform can show one fewer digit in the “about” volume of a
shelled cone or, at large sizes, a shelled ball or torus. For one small shelled
cone of 0.29 mm³, Properties changed from “about 0.3 mm3” to “volume
unavailable”. Its 0.03 mm wall now falls below the Shell range. Every figure shown is true to its last digit. Exact bodies
keep the same volumes to the last digit.

**Fillet and Chamfer say how far they run before Return** (decisions N-339, N-340)

A Fillet or a Chamfer runs on from the edges you pick round every edge tangent to
them. Solid now says so before the build: in the panel of the tool, of Edges and of
Use Pick, and in the receipt when the feature is made at once. On the lug, one
vertical edge clicked reads "Picked: 1 edge, 8 mm. Fillet 2 runs on from it round
the edges tangent to it: 7 edges, 141.115 mm in all", and Return answers "Created
Fillet 2, which runs on round the edges tangent to the pick: 7 edges, 141.115
mm in all" (17344.726 mm³, as by hand). The feature's row says the run as soon as
the build answers, with no second click. Where the run is only the picks, as on a
box edge, the words are unchanged on an exact body. If the exact build cannot make
the run and Solid shows a body of triangles, or the feature fails, the row says
that how far it runs on is not known (on that body, or while the feature fails),
with no count and no length, also where the run would be only the picks; the bar
says the same where its receipt of the creation had given a run. A radius edited
afterwards that makes the feature fail gets the failure's own words on the bar
(the width there and the radius it would need), and no run.

**Where to read the rest of the status** (decisions N-355, N-450)

When the status bar runs out of room, it tells you which notices you can read
in Properties and when to select another marked row in the tree. A Union of
bodies that do not touch and a Mirror that adds nothing now carry a notice
mark too.

Finish Sketch shows how much of the sketch is still free to move. You get the
same reading when you leave by clicking another row. It stays while Solid
checks the part, until your next action. A sketch on a face keeps the other
rows’ notices when Solid finds the face.

A new Fillet or Chamfer gives its name once. At 760 points wide, the Chamfer
on the part with three failed Fillets now leaves room to say what happened
to all three.

Sketch on Face now tells you what you picked. For example, if you click
the wall of a cylinder, the bar says it is curved and asks for a flat face
or a plane. You get the same explanation if you select the wall first.
If a part changes while Solid rebuilds it, the bar asks you to pick again.
If you need to show the part or roll forward, the bar tells you to
press Sketch on Face again afterward.
If a plane has lost its reference, the bar points you to Use Pick.
A failed build still leaves the next pick on the bar. Long names give
way in the middle so you can read the whole instruction.

When a notice won’t fit and its row belongs to a hidden part, the bar names
the part to show before you select the row. It also tells you when to leave
a tool or read a notice already in Properties.

Loft asks for the first section until you have picked one. Plane says two
faces are not parallel when you first pick them.

Fields show up to six decimal places. Type the displayed number over
itself and press Return, Tab or click away to replace the more precise
value with the number you typed. If you undo the typing in the field
or erase what you added to get back to the original text, the stored
value stays as it was, as long as you have not left the field in
between. Backspace at the start and Delete at the end with nothing
selected leave it alone too. Escape cancels the edit.
A Hole on a cylinder stores From end and Angle to six decimal places.

The bar gives the same spacing as the Linear Pattern field, even at
0.000001 mm. Point coordinates and circle diameters in Properties agree
with their fields. Measurements use three decimal places, or up to six
when three would hide a small difference. Values smaller than 0.000001
in either direction appear as zero.

When a Circular Pattern reads 360 degrees, its creation and angle
messages, tree caption and Properties say whether the copies run
around a full circle or the sweep stops short with the last copy at
its end. The bar shortens long names to make room for those words.
The fields’ answers also distinguish full and partial turns, small
drafts and cone shapes when rounding hides the difference.

**A field that comes up for typing takes the keys at once** (`focusheld1`, N-633)

Double-click Box 1 and click its “Width 60 mm” label in the view. The
bar shows the width for you to type over. The field used to come up
without the keys: typing 7 and 5 changed nothing, and Backspace deleted
the box. Now the 60 is selected and takes what you type: 7, 5, Return
makes the width 75, and the saved file holds 75.

The name asked for a copy when the file changed on disk did the same,
the first time it came up and every time after. Clicking into that name
let letters in, but Backspace still deleted the body. Now a field that
comes up for you to type in has the keys before anything you type can
reach the part. Keys typed before it is drawn wait and then go into it.

Clicking a choice field opened its list but left the keys with the part.
Among them are a Sketch Row’s Direction, the section’s Plane, an
Extrude’s End, a pattern’s Axis and a Hole’s Depth, Kind and Size. A
letter could switch the tool, and Backspace or Cmd+Z could change the
part. Now the click gives the field the keys. While its list is open no
key reaches the part, and Escape closes the list. Return or Tab in the
field closes the list as the field’s turn ends, and so do Tab and
Shift+Tab on its ▾, a click elsewhere and the end of the command. A
click on another field used to close the list and leave the keys
nowhere, so Backspace deleted the box; now that click closes the list
and goes on to the field, which takes the keys.

The Mirror’s “Plane ▾” and a Circular Pattern’s “Axis ▾” were the same:
with the list open, Backspace deleted the body. Now a key on either does
nothing to the part; Escape closes the list and cancels the Mirror or
the Circular Pattern, as before. Revolve and Revolve Cut
open their list of axes by themselves, the keys left on the view: while
it is open a key does nothing there, and Escape cancels the Revolve as
before. Wherever the keys are while a list is open, only the list’s
field or button takes them; Cmd+S still saves.

A field that refuses what you typed keeps the keys. Return on an empty
name for the copy said “Enter a new filename or a full path” and left
the keys nowhere, so Backspace deleted Box 1. Typing “abc” or −5 for
Box 1’s Width in Properties said so and gave the keys to the view, and
Backspace deleted the box; so did a Count of 1 for a Circular Pattern,
“abc” for the Width label’s value and for the section’s Offset. Now
every field that can refuse what you type keeps the keys when Return
or its form’s button is refused: the copy’s name (also a name the disk
refuses), Size, a command’s value and count, a Sketch Row’s fields, the
fields of Properties (the name, sizes, counts, position, rotation,
density), a dimension’s value and the section’s Plane and Offset. Where
the field goes back to what it read, that text is selected, so what you
type next replaces it. Tab or a click away from a refused field takes
the keys where you sent them, as it does from any field.

**Still open** (`focusheld1`)

- Tab stops on a choice field’s ▾ button as well as on the field (in a
  feature’s panel the button comes first). A key there no longer reaches
  the part: a letter, Backspace or Cmd+Z does nothing.
- Shift+Tab from Properties goes on through the tree’s rows to the
  toolbar’s buttons, as before, and a key there still reaches the part:
  with the keys on Intersect, Backspace deleted Box 1.
- Tab from a form’s last field onto a control that is no text field (a
  colour, Flip, Suppressed, Roll back) is the same, as before: Backspace
  there acts on the part, and Undo brings it back.
- A second click on the same choice field closes its list and opens it
  again.
- With a choice field’s list open, a click on a button (Apply Row, for
  one) only closes the list; a second click presses it.
- An existing Sketch Row’s Direction takes typing that Apply does not
  read: Apply answers “The sketch pattern already has these settings.”
- With Revolve’s list of axes replaced by the view’s menu, pressing
  Revolve again opens the list, and the bar adds “Revolve cancelled”.

**A field’s Cmd+Z reaches only what you typed in it this time** (`fieldundo1`)

Cmd+Z and Cmd+Shift+Z in a field undo and redo what you typed during
this visit. An older entry could come back and the next Return would
write it into the part. For example, a Circular Pattern’s Angle of
359.9999996 showed as 360. After you changed it to 11 and came back,
Cmd+Z and Return could save 360, taking the part from 48000 to 72000 mm³.

When a field’s entry is taken, its Undo history ends, even if the cursor
stays there. Apply counts even when it says “The sketch pattern already
has these settings”. Changing rows or changing what a field means also
starts a new visit. Simply leaving a field ends the visit too. For
example, if you type in Size and then Tab away, press Fit or Undo on
the toolbar, or select a row in the tree, you still see your entry
when you come back, but Cmd+Z won’t bring back the previous one.

If the drawing or form asks for your entry and leaves it waiting, you
can go back to that field and undo the typing. This works for Size, a
command’s value and count, the fields of a new Sketch Row and the name
for a copy when a file has changed on disk. Try a Radius of −1, a Count
of 1 or “oops” for Spacing. The refusal gives the field the keys back,
and Cmd+Z there brings back the entry before it. This also works when a click can’t use
a length, a command still needs a pick or the sketch is checking support
edges. A drawing click that leaves Size unused, like placing a free
corner of a Path, keeps that entry’s history too. Selecting a line with
Select or making the first pick for Dimension leaves Size as it is, and
Cmd+Z in Size no longer goes back past that click.

Save or Cmd+S leaves an open form out of the file. For example, type 3
for Fillet’s Radius and save without pressing Apply. The field still
shows 3 and the bar says “Radius 3 mm” and tells you the Fillet is
still open. Now type −1 and save again. The bar says “Entry not applied.
Kept 3 mm” and the field shows 3 again. Before the first such save the
fallback is the value the form opened with.

**Still open** (a field’s Cmd+Z)

- Cmd+Z in a field with nothing to undo does nothing. The document’s Undo is
  the toolbar’s, or Cmd+Z outside a field.
- A new dimension’s value that its ask refuses (0 typed over Length 1’s 10:
  “Length 1 stays 10 mm”) stays in Value and in Size, selected, but Cmd+Z there
  does not bring back the text before it: the 0 stays. Escape keeps 10, and
  nothing refused is written.

**Still open**

- Directions shorten long names in the middle. Two hidden parts with
  names alike at both ends can read alike there. Widen the tree to
  read the full names before showing a part.
- A Revolve Cut’s creation message can say “Cut 1 cuts 360 degrees
  about Horizontal axis” without saying whether the turn is full.
  A refused value can say “it stays 10” without saying which shape
  that rounded number represents.
- Bore spacings of 0.0001496 and 0.0001504 mm both read 0.00015 mm.
  Check the count and notice to see how many holes were cut.
- At the minimum width of 483 points, with two parts hidden and a
  56-character part name, the last line can cut off the directions for
  reading the remaining notices.
- Hiding a part can make its notice disappear from the bar.
- The bar can say “That face of Cone 1 is curved” until the exact
  face name arrives.
- If you select a failed Chamfer while Solid is rebuilding its inputs,
  the bar can keep saying “Checking the input to Chamfer 1” after Properties
  shows the failure. Select the row again to update the bar.
- When you leave a sketch by starting a feature such as Extrude, the bar
  gives the feature’s instructions. Select the sketch to read its remaining
  degrees of freedom in Properties.
- If you press Return for a 5.5 mm Fillet beside a 5 mm face, Solid refuses
  the Fillet, puts the tool down and drops the edge. Pick the edge again
  to try a smaller radius. Other refused features can also lose their picks.
- Extrude on overlapping outlines and Hole at a sketch point off the part
  can add a row that immediately fails. This happens whether you pick the
  sketch point before or after pressing Hole. Undo removes the new row.
- The edges of the run are not lit in the view before Return; only the picks are.
- A feature put in earlier in the tree can make a later Fillet or Chamfer run
  further when the part is built again, and nothing says that it changed. Under
  Roll Back, a Fillet put in before Fillet 1 made Fillet 1 run on from 1 edge to 5
  at Roll Forward (17352.74 mm³): its row gave the new run, and the bar said only
  "Rolled forward to the whole part".
- In a narrow window, long receipts can still shorten or hide the hint
  for turning the view.
- On a body that stays a body of triangles (a circle revolved about a line), Edges
  still says that the exact body is being built and to click again. v0.34.5 does
  the same.
- Messages about creating a feature shorten names to their first 14 and
  last 6 characters even when the whole name would fit, and the cut can
  fall inside an emoji.

**Later**

- Choose how many decimal places Solid displays.

**Typing a size in a sketch keeps its constraints** (`rectsize1`, decisions N-352, N-358)

On a 40 × 20 mm rectangle drawn from the origin, type 60 in Width. The
free side moves to 60 on the first Return. The bar says the centre moved
to (30, 10) mm and names the origin coincidence. With a fixed point on
the rim of a 20 mm circle, typing Diameter 30 can move the centre 5 mm
to keep the rim on that point. Undo restores the whole edit in one step.

A Centre edit moves the outline without resizing it. On that original
rectangle, typing Centre u 60 leaves the corner at the origin and all
dimensions in place. The bar says “Centre u stays 20 mm” and lists the
constraints. A point coordinate or a list of Corners that cannot be
reached also leaves the sketch unchanged.

If you remove a rectangle’s ties, typing a corner coordinate can move it
just as dragging does. When the outline is no longer rectangular, the bar
gives the point’s new position and says Width and Height are gone from
Properties. Select a side to edit Corners. Undo restores the rectangle.

**Editing Corners on linked outlines** (`slotcorners1`, decisions N-364, N-371 and N-379)

Edit Corners on the original or on a copy made with Offset, Sketch
Mirror, Row or a two-instance Ring. The other outline follows. Move
a 50 mm wide copy with a 5 mm outward Offset by 30 mm and the original
moves 30 mm too, still 40 mm wide. Narrow the copy to 38 mm and the
original becomes 28 mm wide. A 5 mm Sketch Fillet keeps its radius
and its hidden corner follows the sides.

The whole list of Corners has to fit. At 8 mm wide the copy would leave
no room for the original. The bar gives the unchanged Corners and names
the Offset. Adding or removing a corner that would break the link also
leaves the sketch unchanged. Undo restores a successful edit in one step.

**Still open**

- Typing Corners on an outline with copies or a Sketch Fillet is refused,
  and nothing changes, wherever something else in the drawing that nothing
  holds would have to move for it: a mirror's centreline, a Ring's centre, a
  Row's direction line, a line tied to the outline by a Length, an Equal or
  a Midpoint, a line drawn from one of its corners, a tangent circle whose
  radius is free, an outline riding on it that has no sizes of its own. To
  widen a mirrored outline, for example, type the corner's U or V
  coordinate or place a Length dimension on the side. You can also fix the
  centreline first.
- One such refusal (a tangent circle held by a diameter, lowered) says "The
  edit requires other points to move." where the others say the sketch
  cannot take that shape. A refusal lists the outline's Symmetric or
  Tangent relations, not the relation that stands in the way.
- Some slanted copies need more than the six decimal places shown in
  Corners. For example, a copy in a three-instance Ring can refuse the
  very corners reached by placing a Length dimension on its side.
- A size typed and not ended with Return is applied when Finish Sketch is
  pressed, and the bar then gives the sketch's summary without saying what
  became of the outline ("The centre moved to …"). The file holds the new
  size (review BL, decision N-369).
- “Related constraints” can omit the constraint that prevents the edit
  and name one that does not. The bar lists Horizontal and Vertical ties
  only when it has no other constraint to name.
- When a sketch outline follows a part edge, a refusal gives the shape
  drawn on screen while Properties shows the stored points. The bar can
  say a corner stays at 115 mm while Properties reads 100 mm.
- Equal partners and sizes edited through an existing dimension can
  still move linked geometry without naming every move.

**Every toolbar button stays on a narrow window** (decision N-357, by-hand 16 finding 8)

In a window narrower than about 1300 points the toolbars ran off its right edge: at
760 points Fit and Union were cut at the edge, and Front and the view buttons after
it, Perspective, Section, the display buttons, Cut, Intersect and Plane were off the
window; in a sketch Point, the sketch's Extrude to Hole and the last relation buttons
as well. Now a toolbar that does not
fit takes another row, with its buttons in the same order, and the view below gives
up the height. At 760 points the part's toolbars take five rows and a sketch's
seven; every button is whole and does what it does at full width. Where one row
holds them the buttons keep their places: at 1320 points the seven states checked
against the window as it was are drawn as before, but for three points in a sketch
on a face (below).
The longer sentences about the part's edges are not among those seven: with "Part
references need an exact support body" or "Fixed sketch: no snaps or dimensions to
the part" the sentence now takes two lines and the sketch's Extrude to Hole stand
further left, with Hole, which was off the window, on it. From 483 points wide,
where the view begins to be shown (the two side panels and their lines take 482),
in the window as it opens (820 points high, its title bar counted) and with the
Recent list closed, every button, check box and field of the sets of bars that were
checked is whole and can be pressed: a part's, a sketch's and a sketch on a face's
toolbars, each with Section on or off; in a part the Plane and Mirror questions and
two Delete questions (Box 1 with its Mirror: two answers; Cut 1 of the by-hand
bushing: three answers under 153 characters); and the recovery offer above any of
them, for a document named machined-cover-plate-revision-two.solid. A longer Delete
question is not covered: it can push all its answers off the window (below). The
Recent list, at its ten rows, is whole and can be pressed there too, but above some
of those sets it pushes the view, and under the recovery offer some buttons, off the
window (below) (decisions N-376, N-383, N-390).

Within a part, a sketch or a sketch on a part, the toolbars keep their rows and
every button its place whatever tool is in hand, whatever is selected and wherever
a shape being drawn stands (decision N-370). The caption beside the sketch's size
field stays "Size": what the field takes is in its grey hint, "diameter: 12.5" with
Circle, "radius: 3" while Sketch Fillet picks its corner, "20 or 20 45deg" between a
line's corners. While a Sketch Row or Ring asks for its own fields the size field
gives way to them as before, and "in the panel" stands in its place beside "Size",
where its leaving had moved Finish Sketch and the rest of the row. In a
sketch on a part, the words about the part's edges ("Checking support edges", "Pick
a support edge or face" and the others) keep a place of their own beside the tools,
and a longer sentence takes two lines there. From the first press of a mouse button
to the release of the last one down the rows do not change, so the view does not
shift under the pointer; a row that a toolbar needs meanwhile (the reference buttons
that a lost curve brings) comes at that release. A button still down holds them
whatever another button does.

**Still open**

- The window can still be made narrower than 483 points (the platform's least is
  200 by 120, which the app cannot set). Below 483 the two side panels take the
  whole width, the view is not shown, and nothing is promised: between 300 and 483
  points a question's answers or Section's plane chooser can be off the window where
  the single row had them. At 820 points high, title bar counted, every button is
  whole from 315 points in a part with Section and the bushing's three-answer Delete
  question (304 without Section), 291 in a sketch on a face with Section on, 244 in
  a part with Section and the two-answer Delete question, 228 in a sketch with
  Section or in a sketch on a face, 226 in a part with Section and the Plane or
  Mirror question, 215 with the two-answer Delete question, 207 with Section, 205 in
  a sketch or with the Plane or Mirror question, and at every width in a part alone;
  with the recovery offer above them, from 346 at most. Below those the last rows run
  past the bottom of the window: Section's Flip and On Face, a question's last
  buttons, the sketch's last relation buttons; in a sketch with Section on at 200
  points the plane chooser cannot be reached.
- The Recent list at its ten rows keeps its own rows whole from 483 points, but it
  pushes other things off the window. Alone, it takes the whole view in a part with
  Section and a Delete question, up to 514 points wide (two answers) and 555 (the
  bushing's three). Under the recovery offer it takes the view in most sets of bars,
  up to 579 points, and also the Delete question's answers (up to 501), Cancel
  Mirror (491), and in a sketch on a face with Section, Flip (497) and On Face
  (515). Closing Recent (pressing Recent again, or opening a document) brings them
  back. Of these, the single row had drawn the view in every case, shown the Delete
  question's answers whole, and shown Flip whole from 490 points; Cancel Mirror and
  On Face were already cut at the side at these widths.
- A Delete question longer than the bushing's can lose its answers. With Cut 1,
  Cut 2, Fillet 1 and Chamfer 1 of the by-hand bushing selected (207 characters),
  Section on and the recovery offer up, all three answers are off the window from
  483 to 489 points wide and whole from 491, where the single row showed them at
  483; without the offer, or with Section off, they fit at 483. With Circular
  Pattern 1 selected as well (227 characters) they are off the window at 483 before
  this change too. The answers stand at the middle of the question's height, so a
  taller question pushes them down.
- In a sketch, choosing a plane in Section's list leaves the field at Front (in a
  part it changes), and Escape that closes that list also cancels a Mirror
  question. Both as before this change.
- After a mouse button's release that the window never sees, the toolbars keep their
  rows until that button is clicked again in the window or the window loses the
  focus; if the window is made narrower meanwhile, buttons can be cut.
- A separator can begin a wrapped row: at 760 points Union stands 19 points from
  the window's left edge, behind the separator that had stood before it, where
  the other rows begin at 8.
- In a sketch on a face whose bar reads "Pick a support edge or face", at 1320
  points Extrude to Hole stand 3 points further left than before; they had run 3
  points into the bar's right margin.
- The Delete question keeps its answers in one row beside its words, which take
  more lines as the window narrows; the recovery offer keeps its two buttons beside
  its words the same way. The bars under the view (the save conflict, the copy's
  destination, the close question) and the status bar keep one row, as before, and
  are not in the table.
- The hint that says what the size field takes shows only while the field is
  empty: once a number is typed, nothing beside it says whether Circle's number
  is a diameter (the bar's sentence for Circle does not say it either).
- Section, and the Mirror, Plane and Delete questions, still bring a bar of their
  own under the toolbars and move the view down by its rows, as before.

**Edit Sketch waits for the part's edges** (`editwait1`, `gatefew1`, N-323, N-343, N-348, N-360, N-382, N-403, N-414, N-429, N-452)

Press Edit Sketch as soon as you open a file or change a part. If the sketch needs its
edges checked, you stay in the part and the bar names the sketch. You can still turn the
part, zoom or save. Pressing Edit Sketch again asks just once. Escape cancels. Selecting
something else, changing the part, switching tools or opening another file ends the
request. Edit points on a Hole waits the same way.

The bar says which sketch is waiting until the wait ends. Start another tool and
the bar tells you what to do with it and why Edit Sketch was cancelled. Escape
closes a menu first, then puts back any text you were changing. Each takes one
press. With neither in the way, Escape cancels Edit Sketch. If you're saving,
the save goes ahead. The bar says “Edit Sketch cancelled” beside the save result
or a message about the build, until your next action. In a narrow window a long
path shortens in the middle so you can still read the file name and the cancellation.

The sketch opens when its answer is ready and you've finished what you were doing.
If a feature failed and the part was rebuilt without it, the sketch checks the
edges of that rebuilt part, even if you cancelled Edit Sketch and asked again
after the rebuild. A click you started in the part belongs to the part.
The first click after entering or leaving a sketch always starts fresh. If the
rows move under the pointer, a second click on another row selects it once.
Double-click the same row or name to edit it. On the reviewers' part the first distance is 22.5 mm, the diameter across the
centreline is 75 mm and releasing the reference leaves a solid of 3600 mm³.

Inside a sketch an Undo or Redo can still start another check. While that check runs,
the toolbar says “Checking support edges” and Properties says “updating...” in place of
figures. An input that would change the sketch is refused with “Checking support edges:
the sketch can be changed when they are checked”. The following checks cover that wait.

- A pick that a relation is waiting for. Horizontal waiting, Line 7 clicked during the check
  and Line 10 after it makes Line 10 alone horizontal, as waiting does (an earlier build of
  this check made both lines horizontal and moved the triangle; Fix likewise fixed both
  points).
- A value typed in Properties, at every input that takes it. Length 1 typed 14 over 12 during
  the check stays in its field with the focus when you press Return, a relation's or a copy's
  button, Save, the window's Close or Quit, or Return while the window still works through
  earlier input, and when Save As's dialog answers (an earlier build let the dialog's answer
  mark the 14 as taken, and after the check the field showed 12 again); a feature's result
  arriving waits for the field. After the check Return gives 14 mm and
  4200 mm³, as waiting does. The window's Close during the check no longer opens the “Save
  changes” prompt or closes the window: on a clean document an earlier build closed it and the
  14 went with it, and with unsaved work its prompt took the focus and the 14 was written over
  (16 and 4800 mm³ saved where waiting saves 14 and 4200). Escape in the field puts the old
  value back.
- The double click. A click refused during the check is not counted: the click that closes a
  triangle, refused and clicked again at once after the check, closes it (nine curves and
  3675 mm³; an earlier build took it as a double click, eight curves and 3600 mm³), and after
  one, two, three or four refused clicks the second of two quick clicks is the double click,
  as when nothing was refused (an earlier build took two refused clicks and two quick ones as
  a single click and closed the line, nine curves and 3675 mm³ for eight and 3600, and opened
  a dimension's value one click late).

While it waits, no number of the old pose is shown as a number: a reference dimension's label
reads “(updating...)” and a point's or a rectangle's fields are not shown. Then everything is
redrawn from the checked sketch: the reference reads 100 mm and Release Reference keeps the
100 mm line (3600 mm³). Editing the sketch alone does not make it wait.

A sketch that follows the part's edges and is rolled back is not checked until it is built,
so Edit Sketch on it changes nothing and says “Roll forward to change Sketch 3: its support
edges are checked when it is built”. On v0.34.5 a distance added there took the file's place
for the point, 5 mm where the part gives 22.5, and Cut 2 built 76023.806 mm³ for 75269.425.

**Still open in Edit Sketch while the part's edges are being checked**

- If a feature anywhere in the file has failed and was left out, the first Edit Sketch
  on a sketch that follows edges checks those edges once more than it needs to, also
  when the failed feature is on another body. The bar says “Checking support edges”
  for a moment and the sketch then opens as usual. It happens once per sketch after
  opening the file, and once more after a later failure. What is saved is right.
- In a narrow window, when a save to another path fails while Edit Sketch is being
  cancelled, the bar says that it could not save and where, but the reason can be cut
  short (“Permission…”). A failed Save of the open file keeps its reason at every
  width. (Seen with a made reply; Save As itself was not pressed.)
- In a narrow window, when a sketch's own notice is all the bar has to say beside
  “Edit Sketch cancelled”, the notice is cut short and the bar does not add “The rest
  is in Properties”. The whole notice is in Properties.
- A long name or path shortened in its middle can be cut inside an emoji or an
  accented letter.
- After a Fillet on one named edge or a Shell fails and the part is rebuilt
  without it, Release Reference can say “The edit changed more than this sketch,
  and was not made”. Nothing changes and the reference stays. Changing the part's
  size first lets you release the reference.

- If the worker checking the edges stops, Edit Sketch can keep waiting in the part.
  Escape cancels the request. There is no Retry button.
- Once inside, Undo and Redo still make a sketch that follows edges wait, even if you
  changed only the sketch. While it waits, inputs that would change it are still refused.
- A click or a key that is refused during the check can change which later click counts as
  a double click. With Dimension in hand, a dimension's Value box can open on a single click
  after the check, or need one click more than usual. Nothing is written until you type into
  the box you see, so look at whether a Value box is open before you type.
- Text put into a field by an accessibility "set value" (or the remote control's `ui type`)
  just after Undo, while Undo still has the focus, can be replaced by the old value when the
  check answers. Typing at the keyboard keeps it; read the field back before you press Return.
- A text written into a second field by the remote control's `ui type` while a value is in
  hand shows until the panel is refreshed; the value in hand stays and is taken after the
  check. A click or Tab into that field does not do it.
- With a drawing tool in hand, the pointer's cue while the part's edges are being checked can
  still name a place on the drawing as it stands (“The point goes on Line 1, at (−24, −6)”);
  the click there is refused.
- On a sketch rolled back that follows the part's edges, a drawing tool's cue names a place
  of the drawing as stored (“Line 2 at (−5, 3)”); the click there is refused.
- After the check, the cue under a pointer that has not moved since can still name the old
  place until the pointer moves; a click there takes what is there now.
- After a build above it has failed, a sketch that follows the part's edges is edited on the
  geometry stored in the file (allowed for its repair, N-331).
- A sketch's dimension changed outside Edit Sketch (from the part's own labels) while the
  part's edges are being checked is not held back. Review BH found it writes the driver
  typed (12 to 14) and the built body right (4200 mm³), with the points stored where the file
  had them.
- Edit Sketch also waits after a change that comes later in the tree than the sketch (a Hole
  added after it, a depth changed on the Extrude made from it). The wait ends with that
  check; nothing is lost or refused for good.

**Loft between sketches on different grids** (`loftflip1`, decision N-363)

Two parallel sketches can now make the same exact Loft when one grid is turned, faces
the other way or starts off to one side. This includes a sketch on Top and a Plane
above Top, and a Plane made from the back of a part. Two circles of diameter 16 and
30 mm, 40 mm apart, give 17132.152 mm³. A Plane or a new sketch can use either cap.
A sketch saved as fixed stays fixed.

- An exact Loft can join two circles, two rectangles with parallel sides, or identical
  outlines directly in line. A new pair starts at the lower coordinate along the main
  axis perpendicular to the sketches. A saved Loft keeps its section order.
- Three or more sections, a circle to a rectangle, rectangles whose sides are not
  parallel (a quarter turn is exact; 45 degrees is not), and slots or D shapes of
  different sizes or shifted out of line still give approximate bodies. Properties
  says why.

**Still open** (Loft between sketches)

- When two sketches are picked for a new Loft before the app has checked what each of
  them stands on (right after a file opens, or right after a change upstream), the
  order of the two sections can come out the other way round than for the same picks
  a moment later. The body and its volume are the same; which cap is the first
  section's, and so the names of the sides, follow the order (`loftorder1`, N-398).

**A Loft's sides have names** (`loftnames1`, decisions N-315, N-319, N-349)

A side of a Loft is now called by the line of the first section it rises from: "the side of
Loft 1 along Line 2", as an Extrude's side is. You meet it where a face's words are shown: a
side selected, a side in Measure, and a notice about an edge that ends at a side. A Loft's
two flat end faces are its section caps, as before.

- A Fillet, a Chamfer, or a sketch's line on an edge that ends at a Loft's side now says so
  when the Loft moves and the edge gets longer: "The edge Extrude 1 edge (Line 1 / end) no
  longer ends at the side of Loft 1 along Line 2 where it was picked; it is rounded from end
  to end, 100 mm", with the door to put it right. Before, it followed in silence (a block
  100 × 40 × 20 with a 10 × 10 Loft notch moved 12 mm inward: the Fillet's round 9.657 to
  21.460 mm³, the Chamfer's bevel 22.5 to 50, a sketch line's 3 mm extrusion 1620 to 3600).
  The same on a tapered Loft (10 × 12 to 10 × 8) and on a conical one (along Circle 1).
- A flat side of a Loft carries a sketch: Sketch on Face on the sloping side of a Loft from
  a 20 × 20 square to a 10 × 10 one, 20 high, takes it, and a 4 × 4 square there extruded 3
  is 48 mm³.
- An edge between a Loft's sides or at its end is a named edge: a Hole placed 3 and 2 from
  two edges of the Loft's top lands at (−3, −2); a Linear Pattern takes its direction from
  one; a Fillet or Chamfer of 1 on the edge between two sides of a Loft of equal 10 × 10
  squares takes 4.292 and 10 mm³, and the pick is saved with its names.
- A Fillet on a piece of a Loft's edge between a side and an end face follows the whole edge
  when the cut that split it moves off, and says so (a 10 × 10 Loft, a slot cut across its
  top front edge, the left piece filleted 1: 1969.142 mm³; the slot moved back: 1937.854, the
  whole edge rounded), as it does on an Extrude.
- A side is named only where one of its edges lies on that line of the first section. A
  long thin rectangle lofted to a small square, either way round, has each side on its own
  line.
- A side keeps its line however the section's rectangle was drawn (from any corner, either
  way round) and when another line of it is deleted and drawn again: a Fillet and a Sketch
  on Face on the side along Line 2 of a Loft from 20 × 14 to 10 × 8 stay on that side, the
  Fillet at 3399.051 mm³ and the sketch's extrusion at 48. Deleting Line 2 itself, or drawing
  the whole rectangle again, says the side is gone; it never lands on another side. Two equal
  sections made unequal keep each reference on its side.
- A reference to a Loft's side (a Fillet, a Chamfer, a Shell's open face, a Hole on the face
  or from its edges, a pattern's direction or axis, a Sketch on Face, a sketch line taken from
  its edge) is saved with the side's name and opens on the same side, even after the Loft
  has moved. The same holds on a copy of a Loft, its sides and its end faces: a Linear or
  Circular Pattern's copy, a Mirror's image, copies apart or joined, a copy of a copy, a Loft
  joined to a block and repeated as a feature. In v0.34.4 a Fillet or Chamfer on a Loft's
  side was held by its point alone, so a move could put it on another edge at once (a
  10 × 10 × 20 Loft moved 10 mm: the filleted body's centre from y 9.961 to 10.039), and a
  pick on a copy's end face opened at its stored point, saying that its old loft name did
  not identify a section.
- A copy in a Linear Pattern of two directions is called by its row and column, in the
  words of the pattern's own panel: "Selected the side of Loft 1, the copy in row 2, column 2
  of Linear Pattern 1 along Line 2". So for every feature's faces and edges in a grid, in
  the selection, in a finish's Properties and in the words saved with a pick. Before, the
  same copy was "copy 202" (its place in the file, row times 200 plus column, counted from
  1); one direction, a circular pattern and a Mirror keep their words ("copy 3 of Linear
  Pattern 1", "the copy of Mirror 1").
- A copy in a row that is taken away keeps its place in its words (N-359). A 2 × 2 grid with
  a Chamfer on the copy in row 2, column 2, then Second direction turned off: the notice,
  Properties and the reopened file say "Loft 1, the copy in row 2, column 2 of Linear
  Pattern 1 edge (section cap / Line 2) is gone", and the same after Undo and Redo. Before,
  it was "copy 202 of Linear Pattern 1", a copy the pattern never had. A copy of the first
  row is "copy 2" while the pattern has one direction and "the copy in row 1, column 2"
  with two; so after a count is lowered below the copy's place, and through a Mirror of the
  grid.
- A bore of a Hole at a sketch's points is called by its point, by the name Edit Sketch gives
  that point (N-367): two bores on a Loft's side, the second's rim selected, read "Selected
  edge at Loft 1 Line 2 / Hole 1 at Point 4 wall", and so in a Chamfer's Properties, in the
  words saved with the pick and in its notice when the point is deleted ("… / Hole 1 at
  Point 1 wall is gone"). Before, the same rim was "Hole 1, copy 5 of Hole 1" (the point's
  number plus one, a copy that was never made), and the first bore's "copy 2". A point keeps
  its number when another is deleted or added. A Hole's bore in a pattern or a mirror says
  both: "Hole 1 at Point 4, copy 2 of Circular Pattern 1"; on a Box drilled at the points
  of a 202-point sketch, the three bores that cut are "Hole 1 at Point 1", "at Point 2" and
  "at Point 201" (before: copy 2, copy 3 and copy 202). Where the program has no number
  for a copy that the window shows, it says none. What kind of repeat a feature is is read
  in one place, for the words, the committed body and the preview alike.
- A sketch's free point is called by the same name in every sentence: the Delete message
  and a Hole's refusal ("Point 9 of Sketch 1 is not over the part") now give the number
  Edit Sketch gives the point. Before, they counted the free points still there, so the
  same point had two numbers: in the v0.31 demo, the fifth point on the plate's top is
  "Point 13 at (0, 0)" in Properties and was "Deleted Point 5" when deleted; it is now
  "Deleted Point 13". On a sketch whose lines were taken from the face's edges, the first
  point added is Point 9 in both.
- A pick on a bore saved by the build before this one keeps "copy 5 of Hole 1" in the words
  saved with it; the file opens with nothing said, the selection and Properties say "Hole 1
  at Point 4", and a Save writes the stored words again as they were until the edge is
  picked again.

**Still open** (Loft and Sweep names)

- A body the program builds as triangles has no face names: a Sweep along a bent path, a
  Loft of three sections, a Loft between different outlines (a square to a circle or a
  triangle), a drafted rectangle. A Fillet or Chamfer whose edge ends at one follows a move
  in silence: the Fillet's round 9.697 to 21.550 mm³, the Chamfer's bevel 22.5 to 50.
- A file saved before this version stays silent until the edge is picked again: in review
  AL's `loft-start.solid`, Chamfer 1 goes from 78228.771 to 76450 mm³ without a word;
  once its edge is picked again, the same move says "no longer ends at the side of Loft 1
  along Line 4".
- Changing a stored Loft's first section changes the side names. A reference to a side
  of the old first section is then said to be gone.
- A pick on a Loft's side saved by v0.34.4 or before was kept as a point, and it stays a
  point until picked again: when the Loft moves, a Fillet held by its point can land on
  another edge (in a 10 × 10 × 20 Loft moved 10 mm, the filleted body's centre goes from
  y 9.961 to 10.039).
- A pick on a grid's copy saved by v0.34.4 or before keeps "copy 202" in the words saved
  with it, and a Save writes them again as they are until the face is picked again. The
  window makes its words from the document and says the row and column where it shows a
  pick's words; a Hole on such a copy's end face, saved by v0.34.4, shows none.
- A pattern or a mirror deleted alone, when a Fillet or Chamfer had its edge on one of its
  copies: the notice that the pick is gone says the edge without the pattern ("edge at
  Extrude 1 end / Hole 1 at Point 4 wall is gone"), as if it had been on the original.
- The block cut by a conical Loft (100 × 40 × 20, the Loft from radius 6 to 4.5 across it)
  reads a little above the value calculated by hand, as one part in two places: before the
  Chamfer, as made, 79131.481101 mm³ against 79131.480531 (0.0006 over); with the Loft moved
  12 mm inward, 78262.9622 against 78262.9611.

**Hole notices name copies as the selection does** (`copysay1`)

- A Hole row's notices name each copy as the selection names it: a copy along a row or
  around a circle by its number ("Copy 2"), a copy in two directions by its row and column, a
  Mirror's copy as "the mirrored copy", a bore of a Hole at a sketch's points by its point.
  The copy it is too close to, or whose cut it lands in, is named the same way. A Hole of 2
  on a plate, in a Linear Pattern of 2 × 2 whose columns are 0.0001 apart: "The copy in row
  2, column 2, is 0.0001 mm from the copy in row 2, column 1, closer than two bores can be
  told apart: it is left out" (before: "from copy 201"; in 3 × 3, "from copy 401"). Holes at
  sketch points 1, 4 and 5 with Point 5 0.0001 from Point 4: "The hole at Point 5 is 0.0001
  mm from the hole at Point 4" (before: "from point 5"). Holes on two sketch points in that
  grid: "At the copy in row 2, column 2, Hole 1 at Point 1 is 0.0001 mm from Hole 1 at
  Point 1 in the copy in row 2, column 1" (before: "the hole at point 1 is 0.0001 mm from
  point 1 of copy 201"). The copy nearest the original is "from Hole 1" (before: "from copy
  1"). A copy of a Circular Pattern is its number, as the panel counts it: in a pattern of
  six about the Hole's own axis, "Copy 3 lands where Hole 1 has already cut" (before: "The
  copy turned 120°"). A drill inside a nested
  repeat is named by each repeat it lies in ("At the mirrored copy, Hole 1 in the copy of
  Mirror 1 lands in the opening …"; before: "the hole at point 2 of its seed row").
- **Still open, as before this version** — A copy of a Hole that lands beside a round part
  but inside the square around it is said to land "in Cylinder 1, an opening already there"
  where it is off the part: on a cylinder of radius 40 with a copy at (30, 30), 42.43 mm from
  the axis. The count ("3 of 4 holes cut") and the body are right (`offround1`, decision
  N-561).
- **Still open, as before this version** — Finishing Edges with an edge kept from before
  writes that edge's stored description again: "… Hole 1 at Point 4, copy 3 of Linear
  Pattern 1 wall" becomes "… Hole 1 at Point 4 wall", and on a mirrored Box edge
  "(top / right)" becomes "(bottom / right)". The pick, the body and the numbers do not
  change, and Undo restores the sentence (`edgesrewrite1`, decision N-520).

**Features on the original survive removing or switching off a pattern or mirror** (`removealone1`, decisions N-397, N-448)

Removing or suppressing a Linear Pattern, a Circular Pattern or a Mirror no longer breaks a
feature built on the original (rather than on a copy): a Chamfer, a Fillet, a sketch on a
face and its projected edges, a Hole (flat, positioned from two edges, or on a cylinder),
a Shell, an Extrude Up to Face, a reference Plane, or a second pattern or mirror on the
original stays on the same face or edge and builds to the original's volume. Removing the
outer repeat of a chained repeat (such as a Mirror of a Pattern) keeps features on the
inner repeat's original and copies intact.

Delete no longer asks whether to remove rows whose only picks are on the original; it takes
the pattern or mirror directly, and still asks when a later row depends on a copy, naming
only what is on copies. A part saved broken by an earlier build after removing a repeat
alone builds again when opened, and Undo and Redo restore both states cleanly.

**Inserting or toggling a pattern or mirror keeps existing features on the original** (`repeatin1`, `repeattoggle1`, decisions N-464, N-466, N-472, N-500, N-502, N-504, N-525)

Adding a Linear Pattern, a Circular Pattern or a Mirror (with Keep original on or off) in
front of features already built on a boss, pocket, hole, rib or body records in the same
Undo step that each existing pick on the repeated geometry belongs to the original. A
Fillet, Chamfer, Hole, sketch on a face or projected edge, Shell, Extrude Up to Face, or
reference Plane stays on the original face or edge and builds to the right volume —
including on one piece of a split edge or face, and when every instance of the pattern or
mirror merges into one face or one overlapping blind-hole floor. Undo puts every feature
and pick back to where it was before the insert, Redo brings the repeat back, and removing
the pattern or mirror alone leaves the earlier features standing on the original.

Toggling Whole body on a pattern or mirror that is already in the tree now updates later
picks for the newly repeated or unrepeated geometry in one Undo step without touching any
pick on a copy: features on the rest of the body and along edges between the feature and
the body keep standing across Whole body on-to-off and off-to-on, including when the
repeated feature, an inner repeat in its chain, or the repeat itself is suppressed or
rolled back when the change is made (Suppress and Resume add no mark and strip none).
Unticking Keep original on a Mirror keeps the original marks in place, so features on the
original fail while the original is absent and build again when Keep original is ticked
back on. A Mirror added with Keep original off likewise marks earlier features as
belonging to the original, so they fail while the original is absent and build again if
Keep original is ticked on later.

In a chain of two repeats (such as a Mirror of a Pattern or a Pattern of a Mirror),
switching off the inner repeat no longer breaks a feature built on the original either:
Solid checks whether the built body actually carries marks from each repeat before keeping
its instance tag.

**Still open** (features on the original)

- A file already saved with rows broken by an earlier build's pattern or mirror insert —
  including a Mirror inserted with Keep original off by an earlier build — keeps its
  unmarked picks and failed rows when opened or when Keep original is ticked on later: Solid
  does not guess whether an unmarked pick in an older file was made on the original or on a
  copy.
- On a Mirror, switching Keep original on or off can move a sketch or Hole made on the
  mirrored copy because the mirrored body's local frame flips between the reflected copy and
  the original (queued).
- Toggling Whole body on an inner repeat while an outer feature-mode repeat depends on it
  causes the outer repeat to fail because a whole-body repeat cannot be repeated as a
  feature (queued).
- Where a pattern merges only a subset of its copies into one face (for example 2 of 4 in a
  grid) or parallel blind holes overlap without merging into one loop, a pick placed on that
  face before the pattern is still refused rather than landing on a copy.
- A pick on a copy of a pattern or mirror is still gone when that repeat is removed or
  switched off, with its saved-pick notice.

**A tapered straight-sided Loft's flat walls are exact planes** (`shellexact1`, decision N-446)

A Shell on a tapered straight-sided Loft wrote its volume one to four units low in the
third decimal place and its area high: the double-size flat Loft shelled to 4 mm with the
top open wrote 40096.756 mm³ and 20765.723 mm² against 40096.758 and 20765.723 by hand
(40096.7575 and 20765.7228), because the Loft kept its flat side walls as bilinear splines
whose inner Shell corner trims bowed up to 3.1 × 10⁻⁶ mm off the straight edges. A Cut,
Chamfer or Fillet across such a wall had the same drift. The Loft now puts every flat face
onto its exact plane (on a copy, keeping the Loft intact if any face does not go), so the
double-size Shell writes 40096.758 mm³ and 20765.723 mm², its Cut across a wall writes
82053.333 mm³ and 14212.99 mm², and the Shell draws with 28 triangles instead of 7,264
(12 instead of 5,236 for the Loft alone). The displayed-digits check also no longer treats
a flat face as exact unless the kernel holds it as a plane: any non-plane flat face still
seen by a later operation counts its area and the measured gap between its UV trim curves
and its edges (or the assumed fit tolerance where unmeasured) in the allowance.

**Still open** (`shellexact1`)

- A Shell of a tapered rectangular Loft with only the bottom face open, or both top and
  bottom open, is still refused by the exact offsetter ("the exact kernel could not offset
  the shell walls inward by 4 mm") and falls back to triangles.
- A flat face kept as a non-plane surface by some other operation (not a Loft) is held
  honest by coarsening its displayed digits rather than promoted onto a plane.
- The gap between such a face's trim curves and its edges is measured at samples along
  the edge. A trim that strays between two samples can be counted smaller than it is:
  three trims built by hand in review were counted at 5 × 10⁻⁶ mm where the gap is
  9.96 × 10⁻⁶ mm. No saved part and no written figure shows it (`trimgap1`, decision
  N-491).

**A new dimension asks for its value** (`dimvalue1`, decisions N-357, N-381, N-385, N-391, N-393, N-405, N-408, N-422, N-423, N-434, N-450, N-519)

Place a dimension and type its value: click a line of 10 mm with Dimension in hand, click
where its label goes, then type 12 and press Return. The line is 12 mm and the bar says
“Length 1 = 12 mm”. As soon as the dimension is placed the bar says so: “Length 1 = 10 mm.
Type its value and press Return, or Escape to keep 10.”, then how free the sketch still is,
and the value in Properties is selected, ready for the keys. This is the same when you pick
first and press Dimension, and when you double-click a dimension's label. (The bar used to say
only “Dimension added”, and with picks first the keys went nowhere.)

- Keys typed straight after the click are kept for the value, even before the field has the
  focus (two runs in thirteen lost them before).
- If Size already contains 18 when you place a 10 mm length, both fields show 18.
  The bar tells you the length is still 10 mm. Press Return to use 18 or Escape
  to keep 10. A reference dimension leaves Size alone. Changing tools still
  clears Size, so take Dimension before typing.
- With the dimension asking and the canvas in focus, typing -3 shows the minus
  in both fields. A length keeps its old value and the bar tells you why.
  You can also start with a plus, a decimal point or comma, or a parenthesis.
- While Solid works out the value you just entered for a dimension, it takes
  no clicks, keystrokes or changes from assistive tools. This applies however
  you sent the value, including with Save. The bar tells you what Solid missed.
  Wait for the answer and try again. If you pressed Cmd-S while the sketch
  was already solving, press it again to save.
- You can still move the pointer, scroll and finish a drag you started before
  pressing Return. Two quick clicks in the same place still count as a double
  click. If you close the window, Solid waits for the answer before asking
  about unsaved changes. If the sketch never answers, Close waits too.
- While a dimension asks there is one text for it: what you type in the bar's size field shows
  in the value in Properties as you type, and what you type in Properties or on the canvas
  shows in the size field. Return or Tab in either takes it. When the dimension stops asking,
  for any reason, both fields let go of it: the size field is empty and Properties shows the
  stored value, so a later Return in the size field cannot carry it to another dimension.
- A dimension asks until one thing ends it: its value taken (Return or Tab), Escape, a click,
  Save or a command taking what you typed, the dimension no longer selected, deleted or
  undone, the sketch left, or another dimension asking. After that a digit on the canvas does
  what it did before, also on a large sketch whose values are solved apart, and also after a
  Save or a click.
- The label, Value field and bar show up to six decimal places. For example,
  12.3456789 appears as 12.345679. Leaving it alone keeps every stored digit.
  Backspace at the start or Delete at the end of either field keeps those
  digits too. So does typing a digit and taking it out, or undoing a change.
  Typing 12.345679 over the selection in either field writes 12.345679.
- If the bar offers a number you already typed in Size, Return, Tab, clicking
  away, Save and a command that takes the value use that number, even when
  its digits match the rounded display. Escape keeps the original. If Size
  already gives the exact stored number, there is nothing to solve.
- Tab takes the value as Return does. A value the sketch cannot take changes nothing: the bar
  says the value the dimension stays at and the constraints around it (“Length 1 stays 10 mm.
  Related constraints: …”). Both fields keep your entry. It stays selected in
  the field where you pressed Return or Tab, ready to correct, on large sketches too.
- Escape keeps the value as placed and leaves the tool in hand; a second Escape puts the tool
  down (or clears the picks).
- A click elsewhere first takes what you typed, and the bar starts with what became of it
  (“Length 1 = 12 mm.” or “Length 1 stays 10 mm. …”), then does what that click does with
  nothing asking: on empty space, a toolbar button or a row of the tree. A click with Dimension
  in hand that places the next dimension says both: “Length 1 = 12 mm. Diameter 1 = 20 mm. Type
  its value …”; so does a double click on another dimension's label. A single click on
  another label takes the text and selects that dimension. Save takes it the same way.
- A reference dimension measures the part and asks nothing. On a part edge
  the bar can say “Added Length 1 = 120 mm (reference)” or “Added Diameter 1
  = 60 mm (reference)”. Digits or Return explain that it measures the part.
- Two parallel lines picked first and then Dimension measure the gap between them, as the
  tool does (they were taken for an angle and refused).
- While the part's edges are being checked, a placement is refused as before and nothing
  asks. If the check starts while a dimension asks, Return, Tab, a click elsewhere and Save
  are refused with the check's sentence and your text stays; when the check answers, the
  dimension still asks with your text.
- The demo scripts that read the bar after a dimension is placed now read the new sentence,
  and v0.30 reads "Distance 1 kept at" after its first Escape (N-385).

**Still open with a new dimension**

- If a hand-edited file contains a positive length below 0.000001 mm,
  the bar says “Escape to keep 0” even though typing 0 is refused.
- If you press a key while Solid is solving and keep it down, Solid
  misses the first press. Once the answer arrives, the key starts typing
  into the focused field. For example, holding 5 can replace a selected
  12 with 5 and then 55. Save writes 55.
- If Solid turns down a Save shortcut while solving, the bar says your
  typing was missed. It does not name Save.
- Asking Fit to do something it cannot do through an assistive tool can
  clear the message about a missed click or keystroke.

- Double-clicking the same label twice in quick succession and then typing
  digits can leave the value unchanged.
- Turning the wheel while a value is being refused can leave either
  “Zoomed view” or the refusal in the bar.
- Click Size, select all, type a value and press Tab. Repeating those
  steps quickly can leave the first value pending. The bar says “Finish
  the sketch first” and the file is unchanged.
- The sentence for a value the sketch cannot take lists the constraints near the dimension,
  not the one that holds it (as for other sizes typed in a sketch).
- A distance to a round edge of the part asks as the others do; the test table does not hold
  it, because its part has no round edge (it was tried once in the window).
- Listed with the decision and not changed here: a placing click that lands on an axis can
  place a distance to the axis instead of a length; a semicircle with both ends fixed can
  answer its radius as redundant; nine drawing tools answer a number typed after their last
  click with “Click the first point…”.
- During an ordinary sketch edit outside a dimension prompt, choosing Line
  and clicking three times while the sketch solves can add no segments.
- A size typed in a sketch and not ended with Return is still applied by Finish Sketch with
  the sketch's summary and no word of what became of the outline (N-369).
- With no dimension asking, Size can still be pending after Save or a click.
  Other receipts outside the prompt can still round to three decimals.
- After a refusal, clearing Size with Backspace leaves it empty and shows
  the stored number in Value. Clearing Value instead empties both fields.
- If you click at the end of the restored 10 in Value and type 9, the fields
  show 109 and Save writes 109. Select the whole number to replace it.
- A diameter across a centreline is made with the Dimension tool, its label placed across the
  line (N-391); a dimension across a centreline made from picks is a radius.

**Sketches, Holes and Planes on copies** (decision N-510)

Put a sketch, Hole or Plane on a mirrored copy and it stays there when you
tick or untick Keep original. Move the mirror plane or edit a pattern and
the new row travels with the copy you picked. A file with one of these new
references needs a version of Solid that reads file version 46.

**Still open**

- A row placed on a copy in an earlier version still opens where that version
  drew it. It can jump when you change Keep original or stay behind when you
  edit the repeat. Pick its face again in this version before changing the
  repeat to make the row follow its copy. This also applies when Solid converts
  an older Hole entry saved as an offset, an anchor or the face centre.
- When you mirror across a face and the two halves fuse, Solid can merge
  their flat faces and name a pick on the copy after the original. Untick
  Keep original and a later sketch can say “the end of Extrude 2 is gone”
  even though the copy’s face is still there (`mirrorfuse1`).

**Sketches following a body with a failed feature** (decisions N-459, N-496, N-524, N-533, N-534)

A sketch that follows an edge no longer says the edge is gone when the feature
that failed after it is left out, whether or not a feature uses the sketch, nor
do the features built on that sketch fail. A sketch no feature uses reads as one
a feature uses: when an earlier built feature removed the edge under a failing
finish that is left out, it says the edge is gone with the Delete advice; when a
failing feature cannot pass its body on, it waits for that feature rather than
saying its edge is gone or naming an omitted feature below it.

**Still open**

- A sketch that follows a stock which is rolled back can read at rest what it
  does not read in Edit Sketch, and a feature in another part reads that stock
  as if nothing were rolled back, so it can name a rolled-back row as what it
  waits for (`rollwalk1`).

**A late answer keeps its own reason, and a finished exact body is not thrown away** (`timeoutmask1`, decision N-475)

When an exact build finishes after its processor-time allowance has run out, Solid now keeps
the finished exact body instead of throwing it away and reporting a timeout (at both the
first five-second allowance and the display's two-minute final allowance). A refusal with a
reason in plain words, or an input error that the exact attempt returns after the allowance,
is now reported in its own words instead of "Exact geometry timed out", and a finishing or
radial-hole pattern command whose refusal comes back late is refused instead of inserting a
broken row. A build cancelled by a newer edit stays cancelled even when its exact attempt
had already timed out.

**Still open** (`timeoutmask1`)

- If the exact attempt genuinely stops at a checkpoint for time (or defers while an earlier
  timed-out worker is still retiring) before reaching validation, and the triangle preview
  also returns an error, Solid still reports the timeout's words (2 of 6 timeout cases in
  the `timeoutmask1` table: early-stopped refusals/input errors where preview fails, and
  early-stopped exact-only refusals where preview succeeds; the display's two-minute final
  pass normally reaches the refusal).
- If writing a part's exact body into a STEP file takes more than five seconds, the export
  stops with "Could not export <part>: exact worker timed out" and no file is written.
  Exporting again may succeed (as before this version; decisions N-505, N-535).
- If the exact worker's thread ever ended by itself, every later part in that window would
  be shown approximate, with no Rebuild offered, until Solid is restarted. No case is known
  that causes it (as before this version; decisions N-505, N-535).
- After a late answer Solid asks the exact kernel once. A test holds that against a second
  attempt that would do the kernel's work again. A second attempt that the kernel answers
  from what it has kept, which costs nothing and gives the same body, is not yet held by a
  test (`doorbudget1`, decision N-593).

## v0.34.5: repairs (2026-12-14)

What v0.34.4 left open at its close and what the fifteenth by-hand session found. No new
command. Each piece below was read and run on its branch by an engineer who did not write
it before it merged (decision N-101). The release was cut on the day of its tag to what
was on `main` (decision N-344): three repairs written for it are not in it, because no
review of them was clean in time, and the grade at the end of this entry names them. The
build was used by hand before its tag (the sixteenth by-hand session, decision N-346):
what that found is the last list of this entry, each finding tried on v0.34.4 as well,
and one of them is new on this build (a sentence of the status bar).

The checks on `7bdec225`, on 2026-12-14 from 12:30 to 19:10, at four threads beside the
other work and not alone on the machine (decisions N-290, N-345): 2,846 tests passed and
none failed (8 ignored; 4 h 32 min); the kernel's facade by its package (38 passed, 10
ignored); 34 demo scripts, each judged by its exit status and its last line; the table of
volumes (39 bodies as recorded); the solver comparison (889 passed, 4 ignored). The tag is
on a later commit that differs from the checked one in documents only (this entry, the
README, the roadmap, the decisions and the notes). **The release is built on Makepad
`15cf31c3a`, the platform as it was before the owner's update of 2026-12-10: the tree
does not build against the platform as it is today** (decision N-187). The port has been
read clean against this tree (decision N-350) and merges after this tag.

**Release Reference keeps the size you see**

Once the support check finishes, releasing a converted edge keeps its position
and the dimension shown on it. A line that grew from 45 to 100 mm stays
100 mm long. Properties shows the rebuilt extrusion’s volume and area.
If the volume cannot be measured to a meaningful digit, it says “volume unavailable”.
Replace Reference on the same edge keeps them too. On v0.34.4 the release made the
dimension drive the line at 45 mm, the replacement left it reading 45 mm, and after
either Properties could read “volume 0 mm3” for a body that had been built (1620 mm³
after the release, 3600 mm³ after the replacement): the zero came from rounding it.

**Still open**

- A body smaller than 0.0005 mm³ (a cube of 0.05 mm) reads “volume unavailable”,
  although its volume is known. Before, it read “volume 0 mm3”.
- Releasing or replacing before the support check has finished is unchanged: see
  “Still open in Edit Sketch while the part's edges are being checked” below.

**Chamfer reaches the curved wall** (decision N-319)

When an edge ends at a wall made by a Loft between two circles or by revolving an
arc, Chamfer now shows the exact body with the bevel following the wall. Previously
the bevel could end flat at the wall. Solid showed an approximate body and said
that the exact surface had failed its triangle check.

**Still open**

- Revolving a full circle gives a body made of triangles. Chamfer and Fillet on
  that body are faceted and their measurements are approximate.
- In the block cut by a conical Loft, the volume before the Chamfer reads
  0.0006 mm³ above the value calculated by hand.

**Which edge a failed Fillet or Chamfer names** (decision N-324)

When the face is too narrow beside two of the picked edges by the same amount, the
failure now names the one picked first. Before, which of the two it named could change
from one build of the same part to another.

**The status bar uses the room it has**

A long file path after Save or a long name after a rename can use all three lines
straight away. You no longer have to widen the window and narrow it again to see
which pattern copies missed the part. The tool hint takes the space left on a
single line. In Edges, moving the pointer off the part brings back the same row
notices, with “There is more” if a notice had to be left out.

After Finish Sketch, the bar shows what you drew first. The readout about
constraints sits beside the last line if it fits, or below it if a line is free.
If the message fills all three lines, the readout uses the space left on the
third. A shortened readout ends after a whole word or number with “…” and stays
out of the way if even the first word and “…” won't fit. On v0.34.4 the bar
could hide the whole message and show just the first digit of a number, ending
in “has 1” when the sketch had 14 degrees of freedom.

A receipt longer than three lines (a Measure result, a very long name) still
ends in an ellipsis on the third line.

**Still open**

- In a narrow window, draw a rectangle from the origin, dimension the bottom
  edge and drag the opposite corner up and sideways. As the point reaches the
  limit of its constraints, the bar can switch between one and two lines.
  The view stays in place under the pointer.
- When a file with a long name is already open elsewhere, the message and
  buttons can run past the edge of a narrow window.

**Saving with a tool in hand**

You can save partway through a Linear Pattern or a change to a Fillet's edges and
carry on where you left off. The status bar tells you what the file holds.

1. When the document already has a path, Save keeps the tool, its picks, the form, open panels, the selection and the sketch.
2. Save enters a typed value and reports it first. For invalid text it restores and names the previous value.
3. Cmd-S and the Save button work alike, even with the caret in a field.
4. Save writes to the current file. If you are dragging, release the mouse button and press Save again.
5. Save names work still being made. When it finishes, the document shows a change and needs saving again.
6. After “Saved”, the bar names any unfinished work left out of the file.
7. A Line chain stays open. Save keeps a finished stretch of Path and reports “Path added” before “Saved”.

**Still open**

The sides of an unfinished Line chain stay out of the file. A Path with a complete
segment ends on Save. Keeping a chain open with its sides in the file waits for the
sketch changes after the platform update. A size typed before the first drawing click
and a single Dimension pick still get no warning.

The first Save of a new document and Save As put down the tool in hand before
asking for a filename. Keeping the tool through that choice is still open.

After drilling a hole and selecting its row, the Hole button does not show that
the tool is still active. Escape closes the tool and says “Click a part or sketch
to select it” even though the hole is already selected. A second Escape clears
the selection.

**Sketch on Face takes the face or plane clicked after its press** (decisions N-290, N-292,
N-300, branch `facefirst1`)

Press **Sketch on Face** and click a flat face or a reference plane to start drawing.
You can still pick the face or plane first. If a click misses, try again or press Escape
to keep your original selection.

A fillet or chamfer typed too large for its face now shows the same answer whether you type
it or open the saved file (`approx1`, decision N-303). Before, typing a radius just over the
face's width (for example 5.5 mm on a 5 mm face) could show a rough body with "about" in
its size and no error, while opening the saved file showed the fillet failed with its
reason. Now both show the feature failed and left out, the rest of the part at its exact
size (a feature after it still builds), and the sentence that says how wide the face is. The rule: once the exact build has given its final
answer for a feature, a rough preview of that same feature is never shown in its place.
What you see when building has stopped is the final answer for the document you have,
however you got to it.

What the check does not cover yet. It checks 16 ways of reaching a document (Open, typing,
Undo, Redo, Roll Back, Suppress, Rebuild and Rebuild from the row's menu, Hide and Show,
editing an earlier row, Recover, Reload after the file changed on disk, Delete then Undo, and
typing while the last edit is still being built) on four versions of one part, one of them
inside a Union, where the inner part's row and size are checked too. Four of those ways are
checked on three more parts: a fillet far wider than its face, a shell thicker than its
wall and a pattern whose copies meet. Eight more fillets and chamfers, each typed just
over the width its failure names, were checked by Open and by typing only: none shows a
rough preview of a refused feature. Three fillets and chamfers whose failure does not say
how wide the face is (on the shaft and the cap) are not checked. Not checked at all: New,
Recent files, Import STEP, adding a shape, a combine, a feature, a pattern, a sketch or a
plane, Duplicate, Delete Part, Remove Feature, Edges and Take Away Lost, Use Pick, Select
All and picking a part or a heading, dragging a value in the view, and editing a sketch or
a hole. While an exact build is still running, the preview still reads "(approximate)"
without saying why.

**Known problems**

These commands still need the selection first. If you see one of these messages,
make the selection and press the command again.

| Command | Message |
| --- | --- |
| Extrude | Select an unused sketch with a closed outline |
| Edit Sketch | Select a sketch in the tree to edit it |
| Union, Cut, Intersect | Select two or more bodies: the first one selected is the base |
| Duplicate | Select something to duplicate |
| Delete, Shift+Delete | Select something to delete |
| Roll Back | Select one feature in the tree to roll back |
| Remove Feature | Select one finishing feature |
| Use Pick | Select a feature to repair |
| Edges | Select one Fillet or Chamfer, then press Edges |

Found by its review and not repaired (review AW, decision N-300): a click made while a
part is still being rebuilt after an edit is refused with "The displayed part changed while
solving the sketch. Pick it again", though no sketch was being solved; v0.34.4 says the
same.

**Sentences on the window that are cut off, and sentences that say the wrong thing**
(decisions N-188, N-192, N-193, N-204, N-239, branch `smalls2`)

- With a part's last row selected (Hole 1), Fillet's and Chamfer's panel says "Picked: Part 1",
  the part Return rounds, not "Picked: Hole 1" (review AN of `smalls1`). Held by
  `fillet_and_chamfer_act_at_once_only_on_picked_edges`, whose part cells fail without it.
- A rename's receipt is the rename alone: "Renamed to Corner holes", without the row's full
  count (N-175 (2)), by every exit of the Name field: Return (which still added "4 of 4 holes
  cut"; review AS, 4), Tab and a click on another row, for a Hole, a Linear and a Circular
  Pattern. Ended by a click on another row, the rename is made and its receipt written, and the
  click's own "Selected ..." follows at once: the bar shows only that (listed below). Held by
  `rename_exits` and a cell of the status table's notices (`rename_hole`).
- A repeat's receipt counts copies: "Linear Pattern 1: 2 copies of Hole 1. ... 3 of 3 holes cut"
  with Count 3, and "5 copies" for a Circular Pattern of 6, in place of "repeated 2 times" (and
  "1 copy of" in place of "repeated once"). The changed expectations: `patterns::tests` (eight
  lines), `source_timing`, and `demos/v0.11.sh` (two lines).
- A typed circle's receipt says the diameter it made, in one form wherever it is drawn:
  "Outline added: 1 coincident with the origin, 1 diameter dimension" at the origin, "Outline
  added: 1 diameter dimension" on a face (was "Added closed outline"); a typed slot's width is
  said the same way. A circle drawn by two clicks makes no dimension: it says "Added closed
  outline", or, where a click snapped, the relation it made ("Outline added: 1 coincident with
  the origin"). Changed expectations: `demo_tests` (the typed hole), `square_tests` (the typed
  slot), and `demos/v0.3.sh` and `demos/v0.5.sh` (a typed circle).
- Delete of a plane says "That is all of Part 1, and what other parts build on it" only where
  another part the deletion takes builds on Part 1 (a sketch on its face, a plane on its face);
  two parts sketched on one plane, each on its own, are each "all of" with no such clause
  (review AS, 5: by-hand 13's twins). Held by cells for each route, with and without the
  dependence, and the twins.
- The first hover's Select Other tip is its own sentence after a prompt with no full stop
  ("... or choose X, Y or Z. The right button offers ...").
- A projected edge clicked in a sketch is named as the sketch names it ("Selected Line 5. Press
  Delete to remove it"), not "Selected centreline".
- Every sentence about a field's value, accepted or refused, says the number as the field
  shows it, by the field's own function: "Depth 19.9996 mm", not "Depth 20 mm", and "Radius
  cannot be "-1"; it stays 12.34567", not "12.346" (review AS, 6). The same for planes,
  patterns, finishes, a hole's place, the section offset and Revolve's and a Cut's notes; the
  Density field shows its number so too. Held by a cell generated from the panel's own list of
  number fields, for a row of every kind and a shape of every kind (`field_numbers`). Changed
  expectation: `demos/v0.1.1-checks.sh` ("Radius 12.34567 mm"). Measurements, which no field
  shows, keep three decimals.
- A row's panel shows its sentences whole: the note under the selection grows with its lines
  (it showed two). A tree caption longer than its row ends with an ellipsis on its one line
  ("Linear Pattern 1 (3 of..."), where it was cut inside a word with no sign; the row's panel
  carries the whole name and its notice. Known, listed and not repaired: a name longer than the
  tree is wide hides its row's mark ("(failed)", "(4 of 9 holes cut)") behind its own "…", so
  the bar's closing words can point at a mark that cannot be seen; the panel says both.
  The status bar takes three lines at most, of everything it says (N-283). It says the receipt
  first; then rows' notices, each whole or not at all, as many as fit in the three lines; then
  the closing words, "There is more: select a marked row in the tree to read it", if a notice
  was left out. The closing words are counted within the three lines. A row's notice is a
  notice like the others when its row is the one selected: "Selected Sketch 4" is the receipt,
  and Sketch 4's notice comes after it, whole or not at all. Where even the receipt (or a
  prompt, a tip, a refusal) takes more than three lines, its beginning is kept and it is cut at
  the end of the last word that fits, ending in "…": a rename of 300 words shows the first three
  lines of "Renamed to ..." ending in "…" on the bar, and the name's field holds all of it; so
  can a prompt in a narrow window (Fillet's tip over an edge of a body with a hundred-letter name, at
  640 wide). The cut between notices is made between the pieces before they are joined, never at
  a full stop of the joined text ("West wing. Inner holes beyond mounting slots" is one name;
  review AS, 1). The fit is computed from the bar's own font: every status a test writes is
  read at the bar's width in a window 1320 x 900 and in one 640 wide, so the status tables'
  cells hold it; and a table (`every_kind_of_status_takes_at_most_three_lines_at_every_width`)
  gives a receipt, a prompt, a hover's tip, a selected row with its notice, a receipt with
  rows' notices and a worker's report, each longer than three lines, at 640, 900 and 1320.
  The hint at the bar's right takes what the status leaves of the bar's line and is cut there
  with "…", or is not shown where less than a word's room is left; it never takes width from
  the status, at one line or at three (at 900 x 700 a receipt naming a long body went off the
  window behind a long hint; review AS's second read, 2). Cells in `bar_fit` (the reviewer's
  637 characters at 900 wide; Sketch 4 of the reversed bracket and the Linear Pattern after
  Count 9, at 900 wide by the selection's own path; the hint at three widths; a caption of
  forty letters ending with the drawn ellipsis; the panel sentence `seed1` brings). Nothing
  else moves: for a status of one line the bar is as tall as the tag's, whether or not the hint
  shows (v0.9's Measure hides it), its ink is on the tag's rows (795 to 804 at 1320 x 820, 675
  to 684 at 900 x 700; it had moved 3 points up), and the status starts where it did; the
  panel's note keeps at least its two lines' height and grows for a
  third (Count had moved up 17 points). The panel's readouts keep their fixed height and scroll
  (review E, S6): a long failure there is read by scrolling. A notice's last sentence in the
  panel ends with its stop ("... count or plane."). The demo scripts read the status by what
  it is (`status_text` in `demos/lib/gate.sh`, the label named `status`), not at a fixed point.
- The view does not move when a sentence arrives (N-272). The bar keeps the height of one line
  whatever the status says, and the view keeps its rectangle, its camera and its picks. A
  status of two or three lines grows upward from the bar: its lines above the bar's own line
  cover the bottom edge of the view, on the bar's opaque ground, until the next status. They
  are paint only, and the view under them still answers: a pointer move there names what is
  under it, and a click there picks it. Before this, a hover tip of two lines made the view 17
  points shorter and fitted it again, so v0.20's click took the side face for the rim edge,
  and v0.24's closing click snapped to the part. The step `v034-status-over-view` of v0.34's
  demo holds it: one, two and three lines give the same view and the same two picks; three
  moves under a tip give the same words; a click under it picks the edge.
- Known, listed and not repaired: no least size of window is set. The platform offers none on
  this machine (its macOS backend has no least size; the platform is not edited): the app
  takes 1 x 1, where the bar is off the window.
- After Return in Edges, a fillet that fails with a pick lost says its failure once: "Fillet 1
  now has 2 edges, and it failed: Fillet 1: Extrude 1 edge (Line 1 / top) has changed its
  ends. The saved pick needs a replacement. Undo takes the edit back". It said it twice, the
  row's own failure added after the receipt that had said it (by-hand 15, N-290; part
  `s9-lostplus4`: Edges on Fillet 1, the piece taken away, Return, added back, Return). Held by
  `a_failed_edges_receipt_says_the_rows_failure_once`, on the whole bar. Only what the receipt
  said is left out (N-301): the rest of the part's sentence stays, once, as on the tag: "...
  Undo takes the edit back. Showing Mirror 1" at both Returns; with a row added after the
  Fillet, "Every other feature of Part 1 is built" (a Mirror of its whole body) or "Fillet 1 and
  Chamfer 1 failed. Showing Mirror 1" (a Chamfer that fails on its own), in
  `a_failed_edges_receipt_keeps_the_rest_of_its_parts_sentence`. No row added to that part
  waits behind the failure, so the count of what waits ("1 feature waits for Fillet 1", the
  row named where the receipt said its failure) has no cell, except one: Edges refused on a
  Fillet whose input did not build (Box 1 intersected with a Cylinder 1000 mm away) ends with
  what waits: "Intersect 1 did not build, so Fillet 1 has no body to stand on ... Escape keeps
  Fillet 1 as it was. 1 feature waits for Intersect 1", as the window says it (changed
  expectation in `edges_stands_on_the_body_the_build_gives_the_feature`, whose part is now
  built by the window's round of builds; review AS's fourth look, 3).
- Known, not repaired (review AS's third read, N-301):
  - At 640, Box 1 renamed to 300 words: the bar's three lines are painted over Roll Back and
    part of the Y field, and a click there goes through the words to the field (accepted,
    N-277).
  - A part reopened (`near.solid`) and its failed Fillet 1 selected at once: the bar keeps
    "beside an edge" after the panel names Line 2, until the row is selected again.
  - A rename ended by a click on another row is made, and the bar says only "Selected Box 2"
    (Box 1 renamed, Box 2 clicked in the tree); v0.34.4's build says the same, word for word.
  - No smallest size is set for the window (below).
- A fillet or chamfer that fails names the edge the narrow face is beside, as the Edges panel
  names it, from the body the finish is made on: "... is 5 mm wide beside this edge, Extrude 1
  edge (Line 2 / top)" where that edge was picked, and "... beside Extrude 1 edge (Line 2 /
  top), which this fillet runs on to from the edge picked" where the fillet reached it by
  running on round the tangent loop (the link picked on its near edge, r5.5 and r11; finding
  6; the second failing part of `s7-threefail` the same). The engine's build error carries
  the edge's lasting name; nothing under `vendor/` changed. The panel's "1 edge" has a line
  under it: "1 edge picked: Extrude 1 edge (Line 1 / top). Fillet 1 runs on from it round the
  edges tangent to it: 4 edges in all". The count comes with the build's answer for the row,
  as "4 of 6 holes cut" does (the exact build reports the edges picked and the edges the
  finish takes, `Mesh::finish_runs`), so the line is the same whether the part builds (r4) or
  fails (r11); Chamfer the same. Held by `fillet_runs_on` (r4 builds, 19598.262 as by hand,
  and its run of 4; r5.5 and r11 on each edge, word for word, built from a saved part) and a
  cell in `bar_fit` on the label the window shows. "This edge" is said also where the narrow
  face is beside another piece of the picked edge's curve, and in a finish of every edge; in
  both the edge named and the width are the strip's own edge's, so only that phrase can differ.
- Repaired in this version by `approx1` (above): the link at r5.5 showed two things by two
  paths (typed in the panel from r4, an approximate body of about 19000 mm3 and no failure;
  saved and reopened, a failed fillet over 20318.584 mm3). Both paths now show the failed
  fillet over 20318.584 mm3.
- Left: a typed angle shown as its supplement. From the second side on, the Line tool stores the
  corner angle to the side before (89°) where 91 was typed from the horizontal (part
  `s3-typed-angle`; also 33.69 as 213.69°, -60 as 300°). Dimension numbers that do not follow
  line numbers: listed, not asked.
- Left: rolled back between a Hole and its pattern, Sketch on Face on the Hole's body is not
  refused early, because a later refusal is not certain there: the face sketch's Separate body
  makes an Extrude that is accepted (a separate extrusion takes no stock). Extrude Cut from that
  sketch is still refused only when it is pressed, and the sketch stays to be deleted by hand.

**A sketch says when the edge its line stands on has changed** (`refsay1`, stage 2, decision
N-294)

- A sketch on a free plane that projects the part now says when a projected edge no longer
  ends where it was picked, in the words a sketch on a face uses, on its row (“ends
  elsewhere”), in its panel and in the bar. In review AL's `driven-0.solid`, Sketch 2's
  opening moved from (20, −20) to (20, 0): Sketch 5's row says “The edge Extrude 1 edge
  (start / Line 1) no longer ends at the side of Extrude 2 along Circle 1 where it was
  picked; the edge is 100 mm now. Edit Sketch, click its line, press Replace Reference and
  click the same edge to keep it as it is now”, where Extrude 5 goes from 11700 to 18000
  mm³. Before, nothing was said.
- A sketch's line on an edge picked whole that has split now says so, on a face or on a free
  plane, where the line follows the piece nearer where it was (as before) because nothing
  else tells the pieces apart. The row's caption is “edge split” and its words are “The edge …
  has split; the line follows the piece nearer where it was, 55 mm now. Edit Sketch, click
  its line, press Replace Reference and click the piece it should follow”. On a 100 mm edge
  split by a circle moved onto it at x 10, the line follows the 55 mm piece and the 3 mm
  extrusion on it goes from 3600 to 1980 mm³. Before, nothing was said. Where another
  reference of the sketch holds the other piece by its ends, the line takes the piece left
  and nothing is said (below).
- A sketch with one line whose edge got longer and another whose edge split says both, each
  sentence followed by its own door: “… the edge is 100 mm now. Edit Sketch, click its line,
  press Replace Reference and click the same edge to keep it as it is now. The edge … has
  split; the line follows the piece nearer where it was, 55 mm now. Edit Sketch, click its
  line, press Replace Reference and click the piece it should follow” (review AL's eleventh
  read: before, only “click the same edge” was said, though the split edge no longer exists
  whole).
- A Hole whose edge is gone says “… is gone. Pick two edges again.”, as every other row says
  it, no longer “is missing from the part”.
- The copy a Mirror makes is “the copy of Mirror 1”, with no number, in a face's words, a
  notice and a measurement: a Mirror makes one copy. A pattern's copies keep their numbers.
- Nothing that is built changed: every volume and length of the reference table
  (`crates/model/tests/refsay/cells.txt`), of `refgone/cells.txt` and of the volume table
  is the same to the digit.
- When a sketch follows an edge of the part, Properties says “updating...” until the sketch
  has been checked. It then gives the area Extrude uses (1200 mm² for 100 × 12, 660 mm² for
  55 × 12) or the failure. A fixed sketch still shows its area at once (`areawait1`, N-322).

**Still open in Edit Sketch while the part's edges are being checked** (`areawait1`)

- A reference dimension can read 45 mm on the drawing until the 100 mm edge arrives.
- Its row in Properties and the selected label in the bar can keep saying 45 mm after the drawing changes.
- A selected line can still say 45 mm until picked again, and the rectangle's Width can stay at 45 even then.
- A selected point and its fields can still show (−5, −6) until picked again at (22.5, −6).
- Adding a distance from that point to the vertical axis can set it to 5 mm instead of 22.5 mm.
- A diameter placed across a centreline can likewise be set to 20 mm instead of 75 mm.
- Releasing the reference early can keep 45 mm of line and give 1620 mm³ where waiting gives 3600 mm³.

**Still silent**

- An edge that ends at a Loft's side face: a Loft's side faces have no names, so the stored
  end has nothing to be found at, and four kinds follow the edge without a word (a block
  100 × 40 × 20 with a 10 × 10 Loft notch moved 12 mm inward, the edge from 45 to 100 mm): a
  Fillet's round, 9.657 to 21.460 mm³; a Chamfer's bevel, 22.5 to 50 mm³; a sketch's line on
  a face and on a free plane, their 3 mm extrusion 1620 to 3600 mm³. In review AL's
  `loft-start.solid`, Chamfer 1 goes from 78228.771 to 76450 mm³. It waits for names for a
  Loft's side faces (`loftnames1`).
- A Hole placed by two edge distances, and a pattern's direction or axis taken from an edge,
  say nothing when the edge gets longer, on purpose: they read the edge's line, not its
  ends, and no number they drive moves (the bores and the copy stand where they stood). The
  table asserts where they stand, so the day one moves it fails.
- A whole edge that split, whose other piece another reference of the same sketch holds by
  its ends, says nothing when the pieces move (review AL's eleventh read, `pp-true-1`): the
  whole edge picked and split at x 30 says “has split …, 75 mm now”; a dimension on the other
  15 mm piece clears the notice; the cut moved to x −30, the line takes the only piece left,
  and Extrude 3 goes from 2700 to 540 mm³ (75 to 15 mm of line) without a word. The same on
  a face and on a free plane with the 35 mm piece dimensioned and the circle moved to x −10,
  1980 to 1260 mm³. The geometry is as before; what it should say changes the one rule's
  answer, which is stage 3. Three lines of `refsay/cells.txt` hold it.
- Still to come (stage 3): a piece cut in two again says “has changed its ends”, not that it
  has split; a click on a piece of it adds where it should take the lost pick's place; and
  two pieces of one edge read alike in a receipt.

**Still open** (each as review AL's eleventh and twelfth reads found it, and the same on v0.34.4)

- A Hole whose edge is gone says both “Pick two edges again” and “Press Use Pick, then click
  the new flat face”; Use Pick there, and a click on the same top face, replaces both
  distances with a fixed centre (X and Y): the centre and the volume are right (78963.274
  mm³), but the edges' ties are gone, the 20 mm one that still held as well. Undo brings both
  back. To keep two edge distances, choose From two edges and pick both edges again: the
  controls alone keep no tie.
- A sketch whose two notices do not fit the bar's three lines, selected as the only marked
  row, has "There is more: select a marked row in the tree to read it" on the bar while that
  row is the one selected. Properties has both notices whole.
- Twenty panels say a repair's instruction twice: a failed Fillet, Chamfer, Hole or Circular
  Pattern in each of shorter, split whole, a piece cut again, merged again and gone says
  “Press Use Pick …” under its name and again in the failure (the Fillet's and the
  Chamfer's “Shift-click …” too). The failure's reason is said once.
- “Click the same edge” where two edges project onto one line takes the one on top: in
  `driven-0.solid` the line stored on the bottom front edge (“start / Line 1”) is stored on
  the top one after the door (“Line 1 / end”), as the receipt says. The line, and Extrude 5
  at 18000 mm³, stay as they are.

**Found by hand on this build and not repaired** (the sixteenth by-hand session, decision
N-346; each is the same on v0.34.4 unless it says otherwise)

- A typed Width or Height of a rectangle that has a corner tied to the origin is half taken
  back, and nothing says so. Draw a rectangle from the origin to (40, 20), Edit Sketch, pick
  the bottom line and type Width 60: the width becomes 50 and the bar says "Updated outline";
  typing 60 again gives 55, then 57.5. A rectangle that nothing holds takes 60, and a
  Dimension of 60 on the line holds. Until it is repaired, set such a size with Dimension.
- After Finish Sketch the readout about constraints is not shown while a row's notice is on
  the bar (a pattern whose copies land off the part), though lines are free. Select the
  sketch, or finish it again, to read it.
- "There is more: select a marked row in the tree to read it" (listed above for a sketch) is
  also how a pattern's long notice ends in a narrow window while that pattern's row is the
  one selected. Properties has the notice whole. This one is new: on v0.34.4 the notice ran
  off the window's edge.
- A Fillet typed too large for its face on its first Return makes no row: the bar gives the
  reason, the tool ends and the picked edge is dropped. Pick the edge again.
- Sketch on Face on a round face, or on a face of a part that is still being rebuilt, is
  refused with "To sketch on a face, pick a flat face of a part of its own". Only "flat" is
  the reason.
- A Loft between two circles is approximate ("the exact loft needs aligned sections with one
  outline") when the plane of its second circle was made from the part's back face. Made as
  an offset from a base plane it is exact. Nothing on the window says why.
- Dimension places the value the sketch has and offers no box for the value wanted; a number
  typed straight after it is refused with "Click the first point before entering a size".
- In a window 760 points wide the right end of the toolbar (the view buttons, Union, Cut,
  Intersect, Plane) is off the window.

**Architect's grade, given on 2026-12-14 at 19:12 on this release: 84 of 100** (90
passes; decision N-046). The grades before it: 88 on v0.34.4, 84 on v0.34.3, 81 on v0.34.2,
75 on v0.34.1, 76 on v0.34, 83 on v0.33.5, 85 on v0.33.1, 78 on v0.32, 72 on v0.30.6, 66 on
v0.30.5.

| For | Points | What it lost them |
| --- | --- | --- |
| It does what it says | 23 of 25 (the tester's mark, on `main` before the tag) | Every piece of this entry that the sixteenth by-hand session tried held on the window: Release and Replace Reference keep the size shown, Chamfer reaches the curved wall, a failed finish names the first edge picked, the bar uses its three lines, Save with a tool in hand says what it kept, Sketch on Face takes the face clicked after its press. All 34 demo scripts pass. But the readout is not shown beside a row's notice, and a Fillet too large drops its pick on the first Return. |
| It tells the truth | 21 of 25 (the tester's mark, on `main` before the tag) | About forty volumes, each the hand figure to every digit shown, and no work lost. But a Width typed as 60 on a rectangle held at the origin gives 50 and the bar says "Updated outline" (the same on v0.34.4, found now); and three faults that write or say a wrong thing were repaired on their branches and are not in this release, because no review of them was clean in time: an edit in Edit Sketch taken before the part's edges are checked, the side of a Loft lost when a file is read, and a Fillet's pick that says "1 edge, 8 mm" where the tangent chain rounds 141 mm. |
| A SolidWorks user needs no guide | 16 of 20 (the tester's mark, on `main` before the tag) | As at the fifteenth session. Sketch on Face no longer wants its button twice. What now trips first: Dimension places a size and asks for no value; at 760 points wide the toolbar runs off the window; a finish's run is not shown before the click. |
| The code can be kept | 16 of 20 | One fewer than on v0.34.4. The bar's fit is one law held by a table, a failed finish's edge is named by a rule with a test for each clause, and a volume too small to say is said as that instead of as zero. But `main` was red twice, for a day, on two merges I let through on a list of filters in place of a whole run of the app's crate (decision N-342: no such merge again without that run); the gate of Edit Sketch was built at nine doors of different depths and is being moved to one (decision N-348); the bar's fit took three pieces; and the tree is still tied to a platform that has moved: the port is clean in its review (decision N-350) and merges after this tag. |
| The record is honest | 8 of 10 | The build was used by hand before its tag, and what that found is in this entry, each finding tried on v0.34.4 as well and said as old or new. The cut of three pieces from this release is recorded with its reason (decision N-344). But this entry runs past four hundred lines; the roadmap promised those three pieces for this release until the day of the tag; and one sentence the session found on the window ("There is more: select a marked row", said of the row that is selected) is new on this build. |

The grade fell by four, two of them in what a designer found: a typed size that is not
reached and not said, which is as old as the field. It is six short. The cheapest points
are the three pieces already repaired and in their reviews, then the typed size
(`rectsize1`), the words where a notice is cut (`barfit4`) and a value asked for at
Dimension (`dimvalue1`); the code's points come back with the port merged and the gate at
one door.

## v0.34.4: repairs (2026-12-13)

What the thirteenth and the fourteenth by-hand sessions found, and the close of a sketch
chain taken off the window's thread. No new command. Each piece below was read and run on
its branch by an engineer who did not write it before it merged (decision N-101). From the
close's piece on, a read was judged for the merge on the owner's own line, no loss of work,
no wrong part or number and no red test, and what else it found was ruled one by one as
repaired or listed (decision N-284). The build was used by hand before its tag (the
fifteenth by-hand session, decision N-290): what that found is the last list of the pieces
below, and nothing in it is a step back from v0.34.3.

The checks on `d236c6bb`, on 2026-12-13 from 08:32 to 12:52, at four threads beside the
other work and not alone on the machine (decision N-290: a green run under load is a green
run, and a red one is run again alone before it is believed): 2,752 tests passed and none
failed (8 ignored; the three status modules, 72 tests, in 1 h 40 min and the rest in 1 h
51 min; 7.5 hours of CPU where v0.34.3's suite took 13.6); 34 demo scripts, each judged by
its exit status and its last line; the table of volumes (39 bodies as recorded); the
solver comparison (870 passed, 4 ignored). The tag is on a later commit that differs from the
checked one in documents only (this entry, the README, the roadmap, the decisions and the
notes). **The release is built on Makepad `15cf31c3a`, the platform as it was before the
owner's update of 2026-12-10: the tree does not build against the platform as it is
today** (decision N-187). The port has had three rounds and its third review is running
(decision N-292).

**Closing a chain in a busy sketch**

- Closing a Line chain can take time even in a sketch of middling size. Solid
  now estimates the work before it starts. For a costly close the window stays
  responsive and shows “Solving sketch”. Input waits for the answer. You see
  what the close did, including any typed length that gave way, followed by
  the result of the tool, row or key you pressed while waiting.
- The same check applies when you end a chain with Finish Sketch, select
  another row, start a feature or save a Path in progress. Solid keeps the
  press and carries it out when the path has been solved. The bar keeps
  the path's receipt ahead of the answers to later presses, in order.
  A shortcut you press while waiting still runs. If Solid can no longer
  use a value you typed, it tells you once, after the receipt. A press
  on a button that has since disappeared does nothing.
- Press Save with a Path in progress, then F while Solid is solving the
  sketch. The bar tells you what the Path added and which file was saved
  before it describes the point under the pointer in the fitted view. Move
  the pointer and the new cue replaces the message as usual (`heldcue1`,
  decisions N-284 and N-287: the fourth review of this work found the
  receipt missing there, and a fresh engineer repaired it).
- For a costly typed join, the cue says “Will try to join …” until Solid
  checks the joint. This always applies from 64 curves or 64 constraints.
  Below that it depends on the drawing. For example, joining a free point
  beside 25 separate arcs still gives a definite answer. At 26 arcs the
  check waits for Return or a click.
- The threshold was set on one machine. The tests count solver calls and
  cannot detect a solver that takes longer per call. A solve still cannot be cancelled.
  When the check would need more than 32 connected free points, Solid still
  keeps the typed length and says the closing side was not squared.

**Arc in a Line chain** (arc1, by-hand session 13, decision N-188)

- After a line or an arc, press Arc and click the end once. The arc starts at the last
  corner and shares that point with the preceding side. Solid adds a Tangent there.
  The next click draws a line, or press Arc again for another tangent arc. Undo takes
  the finished chain and its relations together.
- Draw from (0, 0) to (30, 0) and press Arc. The cue reads “Arc tangent to Line 1: click
  its end”. Click (30, 20) for “Arc radius 10 mm, joined and tangent to Line 1”.
  An end directly ahead or behind on the tangent line makes no arc. The cue explains
  why and you can choose another end.
- A clicked line leaving the arc within 5° of its tangent gets a Tangent too, including
  at the closing corner. Click the two 60 mm sides of the link and the two 15 mm
  caps for four Tangents and two degrees of freedom. Add a length dimension to
  Line 1 and a radius dimension to Arc 1, then set Length 1 to 70 mm and Radius 1
  to 12 mm. All four joints stay smooth and a 10 mm Extrude measures
  21323.893 mm³.
- An end too close to the tangent line can cost the preceding side its direction.
  Solid now refuses it before placement. The cue and the click both say “No tangent
  arc here. Choose an end farther from the tangent line”. The limit depends on the
  side and its dimensions. After a clicked 30 mm horizontal line, 20 mm farther
  along, 0.000210 mm off the line is refused and 0.000211 mm keeps Horizontal.
- The link with two typed 60 mm sides and two 15 mm caps closes when the last arc
  ends on the first corner. It keeps both lengths and both Tangents. Extruded 10 mm,
  it measures 25068.583 mm³.
- Without a preceding side, Arc still takes three points. The start cue now says
  “(three-point arc)” and in Line the end cue says it too.
  The Path tool also keeps three-point arcs. On v0.34.1 and v0.34.2 the Line chain used three points too.
  The earlier link happened to meet the 5° rule for inferring tangency.

**Still open**

- Solid can briefly show “Solving sketch” and hold input even for a quick
  close, for example with one arc among 40 lines or a rectangle started
  on a vertex of a free 63-point polyline.
- A tangent arc has no preview before you click its end.
- The typed link gets only two Tangents, one at each arc’s start, so changing
  Length 1 to 70 mm can leave two kinks. To smooth them, remove the Length 2
  dimension and add Tangent between Arc 1 and Line 2 and between Arc 2 and
  Line 1 at the close.
- Near the tangent line, the cue and click use a prediction from the preceding
  side without asking the solver. After a 30 mm line typed at 37° from a free
  start, Solid refuses an end 20 mm ahead and 0.005 mm off the line even
  though the sketch can hold that arc of about 40 m radius.
  The smallest radius refused in our tests was 7.99 m after a typed 0.3 mm
  side, with the end 20 mm ahead and 0.02503 mm off the tangent line.
- After a 30 mm line typed at 37° and a tangent arc of radius 2 m or more
  (200 mm ahead, 10 mm off), changing the length to 30.5 or 40 mm fails
  with “the constraints cannot all hold”, even with Tangent added by hand
  to a three-point arc.

**A Mirror or a Pattern whose seed is switched off says why it makes nothing** (decisions N-188 (2), N-203, branch `seed1`)

The thirteenth by-hand session ticked Suppressed on Cut 1 of its link plate, Hole 1 of its
shaft and Hole 1 of its flange: each time the repeat standing on it stayed an unmarked row
whose panel said nothing ("Silently does nothing"). The part was right (21323.893 mm3 on
the link, both holes gone) and stays as it was: a repeat that stands on a row that makes
nothing makes nothing (`seedoff`, N-127, N-129). What was wrong is that nothing said so.

- The row says why, naming the nearest row of its chain below it that is switched off:
  "Mirror 1 (Cut 1 is suppressed)". In a Mirror of a Pattern of a Hole with the Hole off,
  both repeats name the Hole; with the Pattern off, the Pattern reads "(suppressed)" and the
  Mirror names the Pattern. The mark is there at every take while it is true and is gone in
  the take the row is enabled. A row that is itself suppressed, rolled back, failed, waiting
  or being checked keeps the mark it had.
- Its panel says: "The repeated feature, Cut 1, is suppressed: Mirror 1 makes nothing until
  Cut 1 is enabled".
- The receipt of the suppression names the repeats it leaves with nothing to repeat: "Cut 1
  suppressed. Mirror 1 repeats nothing while it is"; two or three are named ("Hole 1
  suppressed. Mirror 1 and Mirror 2 repeat nothing while it is"), more are counted ("4 rows
  repeat nothing while it is"). A suppression that leaves no repeat newly idle (the top row
  of a chain, or a row below one already off) says what it said before. An enabling that
  restores work says what it said before. Wherever an edit leaves a repeat idle that was not idle, or not there,
  before it, the same words follow what the edit itself said, naming the row (one rule,
  wherever the document is refreshed after an edit, N-242): Undo of an enabling and Redo of
  a suppression ("Undo edit to Hole 1. Selected Hole 1. Mirror 1 and Mirror 2 repeat nothing
  while Hole 1 is suppressed"), Undo of the deletion of an idle repeat ("Undo deletion of
  Mirror 2. Selected Mirror 2. Mirror 2 repeats nothing while Hole 2 is suppressed"; Redo of
  the deletion says nothing of the row that is gone), an enabling that leaves the row idle
  ("Linear Pattern 1 enabled. Linear Pattern 1 repeats nothing while Hole 1 is suppressed"),
  a Mirror or Pattern made on a row that is off ("Created Mirror 1. Mirror 1 repeats nothing
  while Hole 1 is suppressed": no copies claimed, no advice on the plane or offset), Roll Forward past idle repeats
  ("Rolled forward to the whole part. Mirror 1 and Mirror 2 repeat nothing while Hole 2 is
  suppressed") and Whole body unticked on a repeat of a row that is off ("Repeating the
  feature on its body. Mirror 2 repeats nothing while Hole 2 is suppressed").
- It is not health (N-203): the designer switched the seed off, as "(suppressed)" is their
  choice, so the bar does not say it at every take and it is not one of the bar's three
  notices. Selecting the row says "Selected Mirror 1" alone.
- Nothing else changes: no volume, no saved file, no count of a row that still repeats
  something. A whole-body Mirror or Pattern repeats the body as it stands and is not this
  case.
- *Corrected* (from v0.34.2's entry): "a repeat or a combination that adds or removes
  nothing ... is part of the health: it is said ... at every take" was too wide. A repeat
  that makes nothing because a row of its chain is switched off has no notice and is not
  said at every take: it is a state the designer chose, shown on its row and in its panel,
  and said on the bar only in the receipt of the edit that made it.
- Held by: the app's `seed_off` table (the reviewer's enclosure, and a block with a Hole, a
  Cut and a boss as seed, by Mirrors and by Linear Patterns, the seed or the middle row
  off): every row's caption at every take, the panel, the receipt, the bar at a rename and
  its Undo, and enabled again the captions and the saved bytes as before; a receipt table
  (one, two, three, four counted, a chain, none, Undo and Redo; Undo and Redo of a deletion;
  Roll Forward; Whole body unticked); a part whose failed row is left out beside an idle
  repeat, whose sentence is `main`'s; the session's three parts
  through the panel's Suppressed box (link 20318.584 and 21323.893; shaft 28279.782 and
  29374.939; flange 103329.314 and 113745.579, the session's hand figure without the six
  counterbores); the model's `seed_off` cells, which name the row beside `repeats_nothing`;
  and the status table's oracle, which treats the mark as it treats "(suppressed)", names
  a repeat with nothing to repeat that is not marked so, and takes "idle" from the model, so
  a live row whose caption reads "(X is suppressed)" by a fault is caught.
- The receipt names repeats that became idle in the document. A check or failure
  can temporarily cover the mark on a row. When the mark returns, the bar stays
  silent about it. If only the cause changes, the mark names the new cause and
  the bar stays silent. Roll back before a suppressed Hole 1, then add a Sphere.
  The bar now says "Added Sphere 1. Linear Pattern 1 and
  Mirror 1 repeat nothing while Hole 1 is suppressed". Selecting another part also
  ends the rollback and names the repeats straight away. The next edit gets its own
  receipt.
- The receipt table uses the commands (`Command`), the panel controls in
  `property_actions` and the typed fields (`Field`, left by Return, Blur and Escape).
  It starts with each of the Hole, its Linear Pattern and the Pattern's Mirror off in
  turn, with the whole part shown or rolled back before the Hole or before the Pattern.
  It also tries each entry with the Pattern off while the Mirror reads "(checking)".
  For each entry it drives, the table asks the model which repeats were idle before
  and after the action and checks that the bar names exactly the new ones. It lists the entries
  it cannot drive and why. The inventory checks command and field variants and the
  widget names used directly as `ids!(name)` or `&[id!(name)]` in `property_actions`,
  including calls split by spaces, comments or line breaks.
- Other cells cover a Mirror (Right plane), a Linear Pattern and a Circular Pattern
  (Y axis) made on a Hole that is off
  ("Created Circular Pattern 1. Circular Pattern 1 repeats nothing while Hole 1 is
  suppressed", the part 64000 mm3), a Mirror of an idle Pattern, and a Mirror of the link's
  Cut 1 off, with no advice to change the plane; a file opened, a document from Recent and a
  recovered document with idle repeats say nothing of them, nor does New; an edit that is
  refused says nothing and the suppression after it is named whole; Undo of a suppression
  and the same suppression again names it again.

**The tests cost less** (testtime1, decisions N-206, N-260, N-273)

- Nothing a designer sees changes: the program built for use is the same code, and differs
  from the one before only in the line numbers of its panic messages.
- The app's tests have no event loop, and each one polled for its workers' answers on a
  spinning thread. A test now waits for a worker's notice, up to the number of seconds in
  `tools/gate/hang-seconds`, and names what it waited for if that runs out. The three
  tables of the status bar take about 13,300 seconds of CPU where they took 32,987, with
  the same 70 tests; the faults of the record put back fail the same cells with the same
  counts both ways.
- Known: the instrument that measured this (`--features testtime`) is built by nothing and
  needs an unstable hook of the standard library; three of the status tables' rule-out
  switches and the notices oracle's two have not been run since the change; no cell of
  the table of orders holds the answer taken out of turn that v0.34.2 repaired; one
  record of the long-build cells depends on the machine's load (Hole 29 runs out of CPU
  time on a busy machine and gives its real reason on a quiet one; the test passes both
  ways).

**A click on a piece of an edge that has split** (decisions N-238, N-243, N-259, N-263, N-267, N-275, branch `refgone2`)

- *What was wrong, in v0.34.3 too.* After a Cut splits an edge that a Fillet or a Chamfer was
  picked on, the row fails with "has split", and Edges said the saved pick "stays as saved
  until Take Away Lost takes it out", where Take Away Lost refuses the last edge. A click on
  one of the two pieces added it beside the saved pick ("2 edges"), and Return rounded both:
  on the session's `d-edit` part 36105.889 mm3 where the piece clicked gives 36132.843. An
  edge that was the only one between its two faces is saved without its ends, and the rule for
  picks a row holds side by side (an edge another pick of the row is found as by its own ends
  is that pick's, N-135) then found the saved pick as the other piece.
- *Now.* A click in Edges on a piece of a pick that has split takes that pick's place, in its
  own words: "Picked: ... It takes the place of the edge that had split in Fillet 1. Fillet 1:
  1 edge". The other piece stays unlit, one more click away. The one exception: a piece taken
  away in this edit whose stored name finds it by itself is put back as it was stored ("Put
  back in Fillet 1 as it was stored"), where the click's rule would have it replace the pick
  that has split (held by
  `a_piece_taken_away_and_clicked_again_is_put_back_before_it_takes_a_split_picks_place`:
  Fillet and Chamfer, the piece again or the other piece; the receipt also names the other
  piece, lit again by the whole pick). A piece the set lit through the
  whole name beside its siblings is not put back: taken away and clicked again it is picked
  anew by its own ends, as on the tag, and the body is the same but the saved names are not
  (on `tag42`'s kind, the whole and the lower piece become the lower and the upper; held by
  `a_piece_out_and_back_is_saved_by_the_name_that_finds_it`, both kinds, both pieces, through
  Return). A click elsewhere leaves the pick lost; Escape leaves the row as saved; Undo after
  Return brings the saved pick back. On `d-edit`, in the window: the row failed, 36161.814
  mm3; the lower piece alone, 36132.843; both, 36105.889.
- *What Edges says before a click* is asked of what the click will do (N-267). One function
  decides what a click on an edge does (taken out; kept as the last edge; put back, with the
  stored picks that come back; takes the place of a lost pick; added; already in), and one
  what Take Away Lost does next (takes the first lost pick; keeps the last edge; none is
  lost). The click's handler applies the answer and decides nothing itself, and the closing
  clause of Edges' status asks the same function of every piece of every lost pick: a click
  that takes a lost pick's place is promised only of the picks some piece answers so for; a
  piece taken away in this edit that a click puts back is said so; "stays as saved" is said
  only of picks no click answers; Take Away Lost is promised for the presses that will each
  take one, which is all but the last where every pick is lost. Before, a hand table read three
  facts of the first lost pick, and two promises were false (review AL's seventh read): on
  `tag42` with the lower piece taken away, "a click on one of its pieces takes its place",
  where a click on the lower piece puts it back and the whole pick finds the upper again; and
  on `fresh-mixed` (a gone rim, then a split edge) "they stay as saved until Take Away Lost
  takes them out", where a click on a piece takes the second's place and the second press is
  refused. Now, on those two: "The edge ... has split; a click on the piece taken away puts it
  back; a click on another of its pieces takes its place"; "The edge at Extrude 1 end /
  Extrude 2 Circle 1 is gone, and 1 more is lost; a click on one of the pieces of the second
  takes its place; the first stays as saved; Take Away Lost takes out all but the last, one a
  press". A put-back's receipt says "Put back", no longer "Added". Held by
  `every_promise_edges_makes_before_a_click_is_carried_out_*` in
  `app/src/edge_edit/tests/promises.rs` (its size and counts are in the next item).
- *A click is a statement about the edge clicked* (N-275, review AL's eighth read, findings 1,
  2 and 5; both clicks were wrong on v0.34.3 too). The decision was made on names and nobody
  looked at the edge afterwards: on the tag's own `tag-switch` save (Cut 2 enabled, Take Away
  Lost once) a click on the lit 18 mm piece said "Took away" and Return rounded both pieces,
  73237.83 mm3 where the 35 mm piece alone is 73241.69, because the whole pick that had split
  then found the 18 mm piece by elimination; on `tag42` (the left edge added, the upper and the
  lower piece taken away) a click on the upper said "Put back" and left it dark, the whole pick
  back alone and split, Return failing. Now `click_answer` decides on the set the click would
  leave, resolved whole by the resolver the drawing uses: a lit edge is taken out with every
  pick found as it and then with each pick the set left would find as it, until none does
  ("Took away ..., and with it the lost edge ..., which would have been found as that edge");
  a stored pick is put back only where the set it makes lights the edge clicked, otherwise the
  edge is added by its own name; and every other edge whose light changed is named in the
  receipt with its length, read from the edges lit before and after the click ("Lit now as
  well: ..., 35 mm."; "No longer lit: ..."). The status says of a lost pick that a lit piece's
  click takes with it "a click on a lit piece takes it out with that piece", no longer "it
  stays as saved". On the window: `tag-switch` 73241.69 (the 18 mm piece clicked) and 73245.34
  (the 35), each saved byte for byte as the tag saves two clicks on the same piece; review AL's
  `coverboth` 78421.69 and 78417.4 and `coverall` 77630.49 and 77632.43, the clicked piece
  dark; `tag42`'s `zulu` and `zltu` "Added", the upper lit, 36136.92 (the tag's `zltuu`, the
  same two edges; the Chamfer downstream fails there as on the tag); `fresh-cham`'s `datcb`
  76794.891, the 27 mm piece lit beside the 100 mm edge (76808.407 less 27 x 0.5 and two wall
  ends of 0.008367). Held by the
  promises table: review AL's block (a 100 mm front edge cut into 18, 27 and 35 mm; the whole
  name without ends, each piece by its ends, a rim whose hole is deleted; the bottom front edge
  cut by the same circles, its whole name and its left piece), stored sets of one, two and
  three in every order with nothing, each one and each two (in either order) taken away, or the
  first split pick answered by a click; `tag42`'s kind in both orders; the whole beside both of
  its pieces and beside all three in every order; an edge that has nothing to do with the loss
  added, then removals; a fourth piece; six losses with the split one at each place; a Fillet
  and a Chamfer. In each state every lit edge, every piece and that other edge is clicked on a
  copy and checked on the drawing (the edge clicked dark if it was lit and lit if it was not,
  unless the click is refused and says so; every other edge whose light changed named in the
  receipt by that edge's own words and its length by hand, and each lost pick that went with a
  lit edge by its stored words; the panel's count, and its total the lit lengths by hand; the
  hint), and Edges' status is asserted whole against a sentence the table builds from what the
  clicks did (one lost edge or several, "the piece" or "a piece", "it" or "them"). A lost pick
  that is not the first lost is taken away, where it has split and is the first that has, by
  two clicks on its first piece (it takes the place, then goes; review AL's ninth read made
  `[Rim, Whole]` and `[Rim, Bottom]` so). 10,282 states, of which 8,160 one act or two from
  entry make (524 of them by those two clicks); the other 2,122 are not made by one act or two
  from entry (some of them a third act makes: add another edge, then take two away, review
  AL's tenth read) and are printed with why (1,136 a lost pick that is not the first lost and that
  no two clicks on a piece take away, 356 no split pick to answer, 352 the last edge kept, 208
  a pick gone with an earlier click, 70 the first piece lit, not a place to take); 113,652
  promises and clicks carried out, no fault. With every name after "and with it" written
  "unrelated pick", 208 faults; with every other edge newly lit or gone dark written "a
  different edge", its length kept, 200 (review AL's `unnamed.diff` and `wronglit.diff`, which
  round 9's table passed). Rule-outs on round 9's table (7,636 states made, names not
  compared), each counted over every table of a test: with the takings stopped after the picks found as the edge, 1,176 faults (review AL's
  `covercheck.diff`: 24 on round 8's head, none now); with a put-back not checked on the set
  it makes, 16 (`zulu`, `zltu` in both stored orders); with the other edges' changes unsaid,
  200; with the lit piece's clause left out, 70; review AL's `plural.diff` ("the ONLY piece"),
  216; with round 7's hand table back, 1,418; with "takes its place" answered for a put-back
  piece, 1,168; with one press too many promised in the status, 1,378; with the arm for
  several lost picks worded as the arm for one, 112. The claim is as wide as this table: these
  blocks, these kinds of pick, these two tools. What round 9 changed from round 8's head
  (`13c546de`) is these clicks: a lit edge whose lost pick would find it, and a stored pick
  that would come back lost; of review AL's 118 step prefixes, 9 differ from that head.
  Against the v0.34.3 tag 49 of the 118 differ, 40 of them from this branch's earlier repairs
  (a piece clicked takes the split pick's place among them; review AL's ninth read).
- *The hint after a click in Edges* describes the edge clicked, by the click's hit, where the
  click leaves it lit; after a click that takes an edge away, the edge still lit that came
  last (N-263, N-267). It read the last edge of the set in the set's own order, so a stored
  edge taken out and clicked again was given another edge's length, in v0.34.3 too: on
  `tag42.solid`, with the left edge added and the lower piece taken out and clicked again,
  "Picked: ... (Line 2 / end)" beside "Edge of Extrude 1, 30 mm" for the 15 mm piece. Round
  7's reading by order of arrival was still wrong where one click lights two edges (a piece
  put back and the whole pick finding another piece again): 27 mm for the 18 mm piece on
  `fresh-reverse`, 14 for 15 on `tag42` with its names swapped (review AL's seventh read).
  Held by `after_any_click_in_edges_the_hint_gives_the_length_of_the_edge_it_names` in
  `app/src/edge_edit/tests/split.rs`, 28 cells over every outcome of a click, and by the
  promises table above in every carried-out click that leaves its edge lit (the hint's length
  the piece's by hand: 18, 27, 35; 55, 35), both stored orders. With the order of arrival as
  the source again, 104 faults in round 9's promises table (74 in round 8's), every one a
  click that lights two edges. A click that takes its edge away no longer leaves the hint on it.
- *A whole pick beside a pick on one of its pieces builds as on the tag.* v0.34.2's and
  v0.34.3's window saved such rows (a click on a piece added it beside the whole pick), and
  a sketch's references come to the same when one line is converted from the whole edge and
  another from a piece of it later. A rule tried in this round, that a pick saved without ends
  takes nothing from the row's other picks (N-243), is withdrawn (N-259): the matcher is shared
  with the sketch's references, which break a tie by the nearest middle, so it moved a
  sketch's line onto the piece another line held. No stored part builds differently, as the
  two tables show over the matcher's callers that pass the row's other picks:
  - `a_whole_reference_beside_a_reference_on_one_of_its_pieces_builds_as_the_tag` in
    `crates/model/tests/refgone.rs`, 12 cells: a sketch on the part's face and on a free plane,
    by the states (the held piece the nearer to the whole line's stored middle, the far case,
    the exact tie, the farther, three pieces with one held, three with two held), each built
    by the model as review AL built it, no name edited. Extrude 3, by hand: 35 x 12 x 3 = 1260
    mm3, 15 x 12 x 3 = 540, the tie 45 x 12 x 3 = 1620, the control 55 x 12 x 3 = 1980, and
    5 x 12 x 3 = 180 for the three-piece cells. With the withdrawn rule, 12 faults: 1980,
    2700, "has split" for the tie, 2340 and 2340.
  - `a_whole_pick_beside_a_pick_on_one_of_its_pieces_builds_as_the_tag` in
    `app/src/edge_edit/tests/split.rs`, 10 cells: Fillet and Chamfer, by the states (the
    whole pick's stored point on the held piece, on the other, in the gap between them, three
    pieces with one held, three with two held), each a file written by the test and opened.
    Each asserts nothing lost, nothing failing and the hand-figure volume of every piece
    finished; three pieces with one held has split, as on the tag. With the withdrawn rule,
    8 faults: every row but the split ones fails "has split".
  The click's rule is held by `a_click_on_a_piece_of_a_split_pick_takes_its_place_by_every_exit`
  in `app/src/edge_edit/tests/split.rs`, 100 cells from the lists: Fillet, Chamfer; 2 and 3
  pieces; which piece is clicked; a second click on another piece or none; Return, Escape,
  Undo, Redo, the file reopened. Each asserts the saved picks, the status's words and the
  volume against a hand figure. Without the click's rule, 584 faults on round 8's code:
  the pick stays lost beside the piece. And by `a_click_elsewhere_leaves_a_split_pick_lost_until_take_away_lost`.

**An edge found again: review AL's second, third and fourth reads** (decisions N-214, N-223, N-238, branch `refgone2`)

- *Delete's bar.* The plan takes a rim of one feature split by other rows as whole after the
  answer only when every row at its stored ends certainly makes no face then: it goes with the
  answer, it is no longer in the document, it is itself switched off, or it is a tool (not the
  stock) of a switched-off row at any depth. Only then does the question leave out the Chamfer
  on the rim. This is the plan's test, not a statement about the part: a rim can be whole
  without it (the twelve overcalls below), and both ends gone with another notch left does
  not make it whole (the third divider, below).
  On a rim split by two notches with a Chamfer between them, with Cut 1 deleted alone or
  switched off, Delete on Cut 2 asks "Delete Cut 2 together with Box 2?". The Chamfer is then
  bevelled round the whole rim, 25070.957 mm3. The stock of a switched-off row is live: it
  passes its stock on. In `stock.solid`, three notches with Cut 3 switched off, Delete on Cut 1
  names Chamfer 1 again. Before, it asked "Delete Cut 1 together with Box 1?", and Chamfer 1
  was then left failed at 25080.096 (review AL's third read, finding 1). A rolled-back row is
  live: the document does not know the bar, and the rows after it come back on Roll Forward.
- *Edges and the row's notice.* An edge found from several stored picks, of a Fillet, a
  Chamfer or a sketch's lines, has one merged record of its unheld ends: each face it no
  longer ends at, and each face that is gone, once. One model function says it for the row's
  notice, its panel and Edges, and no caller compares sentences. Before, three picks found as
  one edge (`trikind.solid`) said each sentence twice in Edges, and the row's own notice
  already repeated them on `main`; both are repaired. A sketch's lines carry the edge they are
  found as since review AL's fourth read (finding 3): before, two or three lines on one edge
  (`sk-same`, `sk-gone`) said their sentence two or three times where `main` said it once, and
  `sk-three`'s two sentences were said twice each, on `main` too. The count stays by edge:
  "1 edge, 1 ending elsewhere". Two different edges whose words are the same word for word
  (`outer.solid`: two 45 mm pieces, each ending where a deleted circle was) stay two records
  and two in the count ("2 edges, 2 whose end face is gone"). What is said once is the
  sentence, not the group of edges (review AL's fifth read, N-254): each distinct sentence
  once, and one true of more than one edge says how many inside itself, so no two sentences of
  one notice are the same. Three examples, from the tests:
  - two alike: "The edge Extrude 1 edge (Line 1 / end) and 1 more edge that reads the same
    ended at the side of Extrude 2 along a curve no longer in its sketch where they were
    picked, and that face is gone; each is rounded from end to end, 45 mm now";
  - three alike: "The edge Box 1 edge (top / front) and 2 more edges that read the same no
    longer end at the right of Box 1 where they were picked; each is rounded from end to end,
    45 mm";
  - a sketch's two groups (`groups-sk`): "The edge Extrude 1 edge (Line 1 / end) and 1 more
    edge that reads the same ended at ... and that face is gone; each edge is 45 mm now. The
    edge Extrude 1 edge (Line 3 / end) and 1 more edge that reads the same ended at ...".
  Before, two groups on one row (`groups`, `groups-c`, `groups-sk`) said "The same is true of
  1 more edge that reads the same" twice, and two edges sharing one sentence of two
  (`partial`) said the shared sentence twice; round 5 had compared whole records.
- *Stored words.* What starts a sentence about an edge comes from what the edge is when its
  words can be made now. A row named "the edge" is said as written. Words that cannot be made
  now (an owner gone and recorded nowhere, as in files written before removed owners were
  recorded) are quoted whole: `The edge saved as "the edge between the top of Box 1 and the
  wall of Hole 1 (owner removed)" is gone`. The mark "(owner removed)" always stays inside the
  quotation, as the words held for the pick carry it. One function of the model,
  `Document::saved_pick`, answers two facts for a saved pick: its visible text (every stored
  mark "(owner removed)" taken out wherever it stands and nothing else, only spaces and
  invisible marks closed up, so "− (owner removed) 12 mm" is "− 12 mm" and "45 (owner
  removed) °" keeps its degree sign: review AL's eighth read, finding 3, N-275), and
  whether an owner is removed (from the document, not from the text). Every place builds its
  words from those two. Text with no letter or number (`char::is_alphanumeric`, which counts
  "⅞"; spaces, a zero-width space, a no-break space, punctuation alone), or only the mark, is
  "the edge saved
  with no description (owner removed)", in the failure on open ("Chamfer 1: the edge saved
  with no description (owner removed) is gone"), the panel, the selection's status, Edges and
  Take Away Lost's receipt; the mark is said once. Before, the file's own path quoted only the
  mark (`The edge saved as " (owner removed)"`), and the failure read "Chamfer 1:  (owner
  removed) is gone" (on `main` too: review AL's fourth read, finding 2); spaces left no
  subject ("Chamfer 1:      (owner removed) is gone") and the mark alone was said twice
  ("(owner removed) (owner removed)": review AL's fifth read, on constructed files, on `main`
  too), and so was the mark with a zero-width space after it, which no end of the text held
  ("(owner removed)\u{200B} (owner removed)": review AL's seventh read, `aftermark`). Before, `old-after.solid` (format 13) said "The the edge between ..." in Edges
  (finding 3). A face along a curve that its sketch no longer has is said "along a curve no
  longer in its sketch". This is decided from the face's curve and the sketch, no longer from
  the words. No document the app can make tells that from the old test of the words' suffix
  (review AL's fifth read, `loft5.txt`: a Loft's side faces carry no name, so no stored end is
  at one); the cell that claimed a Loft's side did was of an invented record and is taken out.
- Held by:
  - `a_switched_off_row_on_a_rims_divider_is_named_by_what_it_passes_on` in
    `crates/model/tests/delete_table.rs`. It is generated from five lists: what the divider is
    (a Cut, a Hole in the first tool, a pattern's copy, a mirror's copy); its place under its
    parent (stock, tool); its depth (1, 2); which row on the kept notch's path is switched off
    (none, the divider, its parent, its grandparent); and which notch is deleted. That is 90
    cells of 128. 32 cannot be made, because at depth 1 the divider is the notch's Cut's tool.
    6 more cannot be made, because a Box cannot be switched off. Each case is named in the
    test. The place where the path enters the switched-off row, stock or tool, is read from
    the document, and both occur at both depths. Each cell asserts the
    question's words and each answer's volume against a hand figure. One check over all of
    them requires that no answer leaves a row failed that the question did not name. With the
    walk of `983ba2d7` back, that check fails: 22 cells (16 of them a stock under a
    switched-off row, 6 a switched-off Hole's box) leave the Chamfer failed unnamed.
  - `a_rolled_back_divider_is_live_and_delete_names_the_chamfer_it_splits` in
    `app/src/delete_question/tests.rs`.
  - `a_rims_end_made_by_a_row_itself_switched_off_holds_nothing` in
    `crates/model/tests/delete_table.rs` (review AL's `self-off.solid`): a switched-off Hole
    that cuts the rim makes one of its ends, and Delete on Cut 1 asks "Delete Cut 1 together
    with Box 1?", 25070.957 mm3 after. The table's lists cannot carry it (their Hole drills the
    tool). Without the clause for a row itself switched off, it names the Chamfer.
  - `an_edge_found_from_several_picks_says_each_end_once_by_every_count_kind_order_and_row`
    in `app/src/edge_edit/tests.rs`. It has 22 cells: 1, 2 or 3 picks; each kind of end; both
    orders; a Fillet and a Chamfer. Each cell checks every sentence once in the notice, the
    panel and Edges, the count, and the volume by hand, then goes through Return, the saved
    file and its reopening. Beside it, `the_reviewers_held_opposite_and_tricap_say_each_end_once`
    and the model's `the_records_of_picks_found_as_one_edge_are_one_record_said_once`. With
    repeats removed by comparing whole messages again, both app tests fail: the app's guard
    against a repeated sentence fires on Return in the first three-pick cell, and in tricap.
  - `a_sketchs_lines_found_as_one_edge_say_each_sentence_once_in_every_place` in
    `app/src/edge_edit/tests/unheld.rs`: lines on one edge (1, 2, 3) by what happened to their
    ends (ends elsewhere, its face gone, both), each in the row's notice, its panel and the
    status on selecting the sketch, whole, with the volume by hand; and `sk-same`. With the
    sketch's records carrying no edge again, 24 faults: the eight cells of two or three lines
    (`sk-same` and the later-sketch cell among them), in all three places, each now saying "1
    more edge" of one edge.
  - `two_edges_that_read_alike_are_said_once_with_how_many_more` in the same file (two alike,
    and two of different lengths said each once, on a Fillet and a Chamfer, through Return and
    the reopened file), `two_groups_and_a_shared_sentence_say_each_sentence_once` (the
    reviewer's `groups` and `groups-c`, 78390.568 and 78339.170 mm3, `groups-sk`, 78177.876,
    and `partial`, 157078.407 for the bevel), and the model's
    `each_distinct_sentence_is_said_once_with_how_many_edges_it_is_true_of` (1, 2 and 3 alike,
    two groups, a shared sentence either way round, different lengths) in
    `crates/model/tests/finish_edges.rs`. With round 5's fold of whole records back, the first
    has 14 faults, the second stops at the application's guard against a repeated sentence
    ("The same is true of 1 more edge that reads the same"), and the model's has 8.
    `partial` is made with two rows renamed alike through the model: no document with the
    names the window gives holds it, since an edge found with an end elsewhere is found only
    where it is the one edge between its two faces, and the window gives no two rows one name.
  - The guard that no sentence stands twice, over every cell of every table this branch has:
    the row's notice, its panel and the selection's status of Edges' cells, the sketch
    records' cells and the split table's (with Edges' status and each click's), the stored
    texts' places, and in the model the texts the `refgone` tests read by seven spellings (a
    row's reason, a build's message, a sketch's error, a sketch's refusal of a relation, the
    notice's words, Edges' status, a lost edge's sentence), each read by one block of reading
    functions under the guard; a source check,
    `the_failures_and_notices_this_file_reads_are_read_here`, finds those spellings nowhere
    else in the file. It checks spellings, not every text: the refusals of a Delete or a
    Suppress the table's rows record ("not made: ...") are held by the table's exact
    comparison with its recorded lines. With review AL's doubled sentence put into the engine,
    the torus's cell stops at the guard; put into a sketch's refusal (`shadow.diff`), the
    table of everyday edits does. And every question, failure and receipt of Delete's table.
  - `a_picks_stored_text_is_said_with_a_subject_and_the_mark_once_in_every_place` in
    `app/src/edge_edit/tests/unheld.rs`, 52 cells from two lists, for a Fillet and a Chamfer:
    the stored texts (empty; spaces; a tab; the mark; a space and the mark; words; words and
    the mark; words, the mark and a space; words beginning "the edge" and "The edge"; words with
    a quotation mark inside; a zero-width space alone and before the mark; punctuation alone;
    a no-break space; the mark with a zero-width space after it, alone, twice and after words;
    the mark in the middle of words; the mark twice after words; a minus sign, a unit, a degree
    sign, a diameter and a plus-minus sign on each side of the mark), each written into `old-after.solid` by the test and opened; and
    the places (the failure on open, the panel, the selection's status, Edges, the notice, Take
    Away Lost's receipt). Each place whole: a visible subject, every visible character of the
    stored words, the mark once. The notice is the model's function on the opened pick, with
    an end elsewhere: a pick whose words cannot be made now is never found, so no file gives
    it a notice. On round 8's code and its 40 cells: with the stored text taken as it is, 312
    faults; with the mark taken off the end only, 108; without the test for a letter or a
    number, 72. On round 9's 52: with each run between marks kept only where it has a letter or
    a number (round 8's filter), 144, every one in the twelve cells of signs.
  - `stored_words_of_unknown_form_are_quoted_whole_in_the_notice_and_in_edges` in
    `crates/model/tests/refgone.rs`. It covers the reviewer's `old-before.solid` and
    `old-after.solid` (now fixtures in `crates/model/tests/refgone/`) and five stored texts made
    by hand. On the code before, 11 faults; with `"The {description}"` back, the same 11.
  - `edges_says_a_lost_edge_on_a_row_named_the_edge_with_its_own_start` in
    `app/src/edge_edit/tests.rs`, for the window's own caller (finding 4). With the slot's raw
    words passed again, it fails ("1 lost. the edge edge (Line 1 / end) ...").
- Known limits:
  - An enabled row that makes no face still holds the rim split: in `clear-miss.solid` Box 1
    is moved clear of the cylinder, yet Delete on Cut 2 names the Chamfer, which "only" would
    leave whole.
  - So does a switched-off pattern's or mirror's source, which is its stock and makes faces,
    though not the copy's (12 cells of the table, listed there).
  - Both are overcalls: no answer leaves a row failed unnamed.
  - The rim's third divider (both notches at the piece's ends deleted, a third kept) is still
    missed, as in v0.34.3.
  - On a part that stores the same whole edge twice (review AL's `sametwo`, made by the
    model, not by ordinary clicks), Edges says "a click on one of the pieces of the first
    takes its place; the second stays as saved", and a click on a piece of the first finds
    both: the 55 mm piece clicked, the 35 is lit as well (the receipt says so), 90 mm, none
    lost, 78409.89 after Return. Older than round 9; the status asks which pick a click
    replaces and misses the other that becomes found by elimination.
- Older than this branch, the same on the v0.34.3 tag, listed here and not repaired (review AL's
  fifth read; the second, a sketch on a free plane, is repaired in v0.34.5):
  - A Chamfer whose edge ends at a Loft follows it without a word: in `loft-start.solid`,
    Loft 1 moved 12 mm, Chamfer 1's bevel goes from 42.5 mm to 100 mm, 78228.771 to 76450
    mm3, and nothing is said. A Loft's side faces have no names, so the stored end has no face
    to be found at.
  - A sketch on a free plane that projects the part says nothing when a projected edge's end
    changes (v0.34.3 lists the silence), and what is built from it follows: in `driven-0.solid`
    Sketch 2's opening moved inward, Sketch 5's line goes from 65 mm to 100 mm, and Part 3, an
    extrusion of it, from 11700 to 18000 mm3, with nothing said. The projection for a free
    plane (`prepare_plane_projection`) never collects the unheld ends.

**Found by hand on this build, not repaired** (the fifteenth by-hand session, on `main`
before the tag, decision N-290: two new parts built, about 35 volumes read and every one
its hand figure, no work lost, no crash, no wait of more than a second; a reviewer then
tried four of its observations on this build and on v0.34.3, and the files saved by the
two were the same byte for byte)

- **Sketch on Face takes two presses.** Pressed with nothing selected it says “To sketch on
  a face, pick a flat face of a part of its own”, and the face clicked next is only
  selected: the button has to be pressed again. SolidWorks starts the sketch on that
  click. Older than this version; the session's first trip. Its repair is `facefirst1`.
- **A Fillet's pick does not say how far the tangent chain carries it.** The panel counts
  the edge that was clicked (“1 edge, 8 mm in all”) and the receipt says “Created Fillet 2”;
  the feature follows the tangent chain, as documented since v0.2x and as SolidWorks does:
  on the session's lug one 8 mm vertical edge clicked rounded the whole top outline, some
  140 mm, at 17344.726 mm³. Nothing says so before Return (`chainsay1`). A Fillet started
  from an edge already selected is created at once at 2 mm, before its radius can be set.
- **A piece of an edge that is cut in two again** (a Mirror of the Cut, which goes in
  before the Fillet) is said to have “changed its ends”, not to have split, and a click on
  one of its pieces adds it beside the lost pick (“2 edges, 1 lost”) where after a split
  it takes the pick's place: Take Away Lost is needed as well (`refsay1`). After that
  Return the row's failure is in the bar twice: “Fillet 1 now has 2 edges, and it failed:
  Fillet 1: Extrude 1 edge (Line 1 / top) has changed its ends. The saved pick needs a
  replacement. Undo takes the edit back. Fillet 1 failed. Fillet 1: Extrude 1 edge
  (Line 1 / top) has changed its ends. The saved pick needs a replacement.” The same on
  v0.34.3 (`smalls2`).
- Both pieces of a split edge carry the same words in a receipt (“Extrude 1 edge
  (Line 2 / end)”): the receipt cannot say which piece was taken, the panel's length and
  the picture can. An end face's notice speaks of “copy 2 of Mirror 1” for a Mirror that
  makes one copy (`refsay1`; v0.34.5 says “the copy of Mirror 1”).
- **Save with a tool in hand does three things and says none.** With Edges open and an
  edge just added, the pick is dropped and the file is as it was (“Saved …”); with a
  Fillet's radius typed and not entered, the typed radius is saved; with a Hole being
  placed, nothing of it is saved. The same on v0.34.3. A sketch's Path in progress is
  added and said (“Path added … Saved …”); the other tools have no such law yet
  (`savehand1`).
- **A typed outline.** With all four sides of a rectangle typed by length, the outline
  closes on the fourth Return and the receipt says that Line 3's length “follows from the
  close and was not added”; Line 4's typed length is not kept either and is not named (the
  shape is right; the file holds Length 1 and Length 2). With the sides typed as length
  and angle (“40 0”, “30 90”, “40 180”), the cue at the first corner says “A click here
  closes the outline” and the click gives “Kept as an open path”: three lines and no
  outline. Both the same on v0.34.3 (`selfclose1`, `cue1`). The click on the first corner
  that did nothing until the pointer had moved (v0.34.3's list) was met by neither the
  session nor the reviewer, on either build.
- **Keys typed during “Solving sketch” behind a close that leaves the tool live.** The
  close's receipt comes first and once (on v0.34.3 it is never seen: the Return's answer
  takes the bar). Digits typed in the wait get no answer, and a Return with them is
  answered as the drawing's (“A line outline needs at least three corners”) where the same
  keys typed after the answer are the size field's (“Click the first point before entering
  a size”). No test holds this case.
- Not repaired from the fourteenth session: a feature cannot be put between a Hole and the
  Pattern that repeats it, and a second Pattern of one Hole is refused (v0.34.3's list).

**Known problems of the release as a whole** (beside those each piece above lists; v0.34.3's
stand unless a piece above says it repaired one: the step back it listed first, a piece of
a split edge clicked and both rounded, is repaired here)

- **The release does not build against the platform as it was updated on 2026-12-10.** It
  needs Makepad `15cf31c3a`. The port (`port1`) has had three rounds: the two files that
  its second review found refused as damaged now open, and on the updated platform its
  engineer's runs pass the 34 demos, the 39 volumes and the whole suite but for one
  count of its own fixtures, repaired since. Its third review is running (decision
  N-292). It still refuses to build three sketches that v0.34.3 extrudes: two slivers
  0.0000002 mm and 0.000000015 mm wide, and one body of 500 mm³ whose outline passes
  through a spike of 5e-10 mm, which only a hand-made file is known to hold. Not merged.
- **Built or in work, and not in this release** (each is v0.34.5's):
  - *A row's notice is cut* at the end of the status bar and after two lines in its
    panel, and a caption too long for the tree is cut without a mark; a fillet that fails
    on a tangent chain speaks of the edge that was picked; a row's failure is said twice
    after Return in Edges (`smalls2`: built, its second review not clean, its fourth
    round in work; decisions N-283, N-290).
  - *Sketch on Face wants its button pressed again* after the face is clicked
    (`facefirst1`: built, not yet reviewed; decisions N-290, N-292).
  - *A reference to an edge that says nothing when the edge moves.* Seven kinds of
    reference were built on one block and edited seven everyday ways, 49 cells, each
    figure against one worked by hand (decision N-294): 36 say what happened, 6 are
    silent and nothing they read moves (a Hole's edge distances, a pattern's direction or
    axis), and **in 7 a number moves in silence**: a sketch on a free plane whose
    projected edge got longer (1620 to 3600 mm³ in the table; 11700 to 18000 in a
    reviewer's part), either kind of sketch whose edge, picked whole, split (3600 to
    1980, the line following the nearer piece), and a Fillet, a Chamfer and both sketches
    whose edge ends at a Loft's side face, which has no name to stand on (9.657 to
    21.460; 22.5 to 50; 1620 to 3600). All are older than this release. The first two are
    `refsay1`'s second stage, in work; the Loft's waits for names (`loftnames1`).
  - *The third stage of the cheaper tests* was measured and not built: a memory of whole
    builds could save 19 per cent of the status tables' CPU where a third was asked
    (decision N-291).
  - *A curve deleted and drawn again is a new curve* to everything that named the old one
    (`redraw1`, decision N-155): not started.
- **Waiting for the port, since they change what a sketch's close does on the solver the
  port replaces** (decision N-293): the commit of a close makes what its cue announces
  (`cue1`), a last side typed back onto the first corner closes the outline and names
  every length it does not keep (`selfclose1`), two ends made Coincident close their
  outline (`weld1`).
- **Found on v0.34.2 by the review of the port, in code this release does not change**
  (v0.34.3's list: a loose line shorter than the sketch's zero, a Coincident between a
  line's own two ends, a refusal that names a relation whose removal does not help): they
  stand.
- **The thirteenth by-hand session's findings that no piece repairs** stand as v0.34.2's
  and v0.34.3's entries list them ("Hole 1 repeated 2 times" beside a count of 3, an
  angle typed 91 shown as 89, a dimension's number that does not follow its line's, a
  circle's receipt without its diameter, Delete's words on Plane 1, Mirror wanting its
  plane selected first). Its two that this release repairs: a seed switched off, and Arc
  in a Line chain.

**Architect's grade, given on 2026-12-13 at 12:52 on this release: 88 of 100** (90
passes; decision N-046). The grades before it: 84 on v0.34.3, 81 on v0.34.2, 75 on v0.34.1,
76 on v0.34, 83 on v0.33.5, 85 on v0.33.1, 78 on v0.32, 72 on v0.30.6, 66 on v0.30.5.

| For | Points | What it lost them |
| --- | --- | --- |
| It does what it says | 24 of 25 (the tester's mark, on `main` before the tag) | Two new parts were built in 35 minutes, and every claim of this entry that the session tried held: a close in a busy sketch says "Solving sketch" and then answers each press in order, pressed fast or slowly the same file; Arc in a chain by its figures; the seed's sentence on the row, in the panel and in every receipt; one piece clicked, one piece rounded, at the hand volume. All 34 demo scripts pass. But a feature still cannot be put between a Hole and the Pattern that repeats it. |
| It tells the truth | 23 of 25 (the tester's mark, on `main` before the tag) | About 35 volumes, each the hand figure to every digit shown; no work lost; crash recovery gave back the unsaved state. But a Fillet's pick says "1 edge, 8 mm" where the tangent chain rounds 140 mm; a piece cut again "has changed its ends" and its failure is said twice; Save drops a pick in hand without a word; a fourth typed length is dropped unnamed; and a count made the same day found seven cells, all older than this release, where a reference to an edge lets a number move in silence. |
| A SolidWorks user needs no guide | 16 of 20 (the tester's mark, on `main` before the tag) | One more than on v0.34.3, and as in the two sessions before it the designer's answer to "can a SolidWorks user build a part here without a guide" is yes. An arc follows a line in one click, a lost edge is replaced by clicking its piece, and the dead click on a typed outline's first corner was not met. What cost a step: Sketch on Face wants its button twice, a Mirror goes in after its seed and not at the end of the tree, and neither a fillet's chain nor a tangent arc is shown before the click. |
| The code can be kept | 17 of 20 | One more than on v0.34.3. The close's check of a typed length is off the window's thread (rule 4), a click in Edges is one law held by a table of 113,652 promises generated from the states, a run of the whole suite costs 7.5 hours of CPU where it cost 13.6, and the seam held: its guard caught the one read of the mesh that the window tried. But the close took five rounds and a fresh engineer, and it is routed by a forecast with a threshold set on one machine, to be replaced (`meter1`); the click took ten reads; the replay of held presses has a case that no test holds; the tests' third stage was planned on a count taken at the wrong level and stopped on its first measurement; and the tree is still tied to a platform that has moved. |
| The record is honest | 8 of 10 | The build was used by hand before its tag and what that found is in this entry with the piece that takes each; a reviewer tried four of its observations on this build and on v0.34.3 before they were listed; each ruling of the architect's that a review showed wrong is recorded as that (decisions N-280, N-281, N-283, N-284, N-285, N-291, N-292, N-294). But the session's report left out two findings that its own notes held; the edge's piece of this entry runs to three hundred lines again; one commit of the day carries a subject that its content does not match; and v0.34.3's entry promised `smalls2` for this release. |

The grade rose by four, and the marks a designer gives rose in all three lines. It is two
short. The cheapest points are built or in work as v0.34.5: Sketch on Face taking the face
clicked after its press, a notice that can be read whole, and the references to an edge
that are silent. The code's points come back with the port and with the close routed by a
count in place of a forecast.

## v0.34.3: repairs (2026-12-12)

The repairs that missed v0.34.2's cut: first the tenth by-hand session's worst finding, a
sketch that calls an edge of the part "gone". No new command. Each piece below was read and
run on its branch by an engineer who did not write it before it merged (decision N-101).
This time the build was used by hand before its tag and not after it (the fourteenth
by-hand session, decision N-231): what that found is the last list of the pieces below,
and its first line is a step back from v0.34.2.

The release check on `f5743f34`, alone on the machine, on 2026-12-12 from 15:28 to 18:17:
2620 tests passed and none failed (8 ignored; 1 h 41 min, 13.6 hours of CPU); 34 demo
scripts, each judged by its exit status and its last line; the table of volumes (39 bodies
as recorded); the solver comparison (861 passed); v0.34's demo four more times. The
tag is on a later commit that differs from the checked one in documents only (this entry,
the README, the roadmap, the decisions and the notes). **The release is built on Makepad
`15cf31c3a`, the platform as it was before the owner's update of 2026-12-10, and the check
ran on a copy of it: the tree does not build against the platform as it is today**
(decision N-187). The port is built, and its review is not clean (decision N-245).

**An edge that is on the screen is found again** (decisions N-135, N-142, N-146, N-151, N-154, N-158, N-162, N-171, N-176, N-180, branches `refgone`, `refgone2`)

- *What the designer did and saw* (the tenth by-hand session's worst finding; v0.34.1's
  known problem "A sketch calls an edge of the part 'gone' that is on the screen" is
  repaired here for "Delete ... only" and for the web's end made larger than its boss, and
  made smaller for the redrawn line, which was older than v0.34). On the link whose
  bosses and window take their centres from the web's rims: in the web's sketch, one tangent
  line deleted and drawn again with its Tangents (the same outline): on Finish the two
  bosses' sketches and the window's failed, "Extrude 1 edge (Arc 1 / top) is gone", and
  eleven rows failed or waited behind them, though the arcs were not touched. "Delete Union
  1 only": the window's sketch failed with the same words while the rim was there. A web's
  end made larger than its boss did the same. Each was one rule: an edge was found again
  only if the faces at both of its ends were, name for name, the ones it had when it was
  picked. A redrawn neighbour is a new curve with a new name, and the seam where a flush
  boss meets the rim comes and goes.
- *What they see now.* The faces at an edge's ends are evidence, not a condition. A face at
  an end that its feature still makes must stand at an end of the edge found. An end that
  names no face, or only faces no longer made (a line drawn again, a cut deleted), says
  nothing for an edge only when the edge's other end is at a face where one of the edge's
  own faces stops: the next side of the same profile, or a cap and its wall. Beyond such a
  face there is no other piece of the edge to mistake for it. Otherwise the edge is refused,
  "has changed its ends". Another feature's face at the other end (a hole's wall, a cut's, a
  boss's, a round) never vouches for it: both pieces of an edge that a hole splits end on
  the hole (N-151). The rule is in one place (`crates/engine/src/edge_match.rs`) and is
  asked by a sketch's references to the part, by Fillet and Chamfer, by a pattern's
  direction or axis and by every other build that finds an edge by its name, and Delete's
  bar reads it too.
- *A length changed: the whole edge of one feature* (N-158, by-hand session 12). The
  bracket: Sketch 1's Length 1 from 50 to 60. The upright moves 10 mm out; the two gussets,
  fixed where they were drawn, now stand on the base short of it, and the inside corner
  between base and upright is one edge from end to end. The slot's sketch on the upright and
  Fillet 1 hold the piece of that corner between the gussets: on main both failed, "Extrude
  1 edge (Line 4 / Line 5) is gone", and the slot's Extrude and Cut waited. Now, when the two
  faces of an edge are next to each other in one feature (two neighbouring sides of one
  sketch outline, or a side and an end), only one edge stands between them, and it runs from
  that feature's own boundary to its own boundary, it is everything the two faces have in
  common, and it is found whatever stood at the ends of the piece picked. Every row builds,
  the slot stays where it was, 22 mm above the corner, and Fillet 1 rounds the whole corner:
  106177.726 mm3, by hand. The price: a piece picked becomes the whole edge once what cut it
  no longer does. Fillet 1 rounds 100 mm of the corner, not the 68 mm between the gussets,
  as when the feature that cut an edge is deleted. The whole edge can lie where the piece
  that was not picked stood: a block with a hole through its front, Fillet 1 on the piece
  left of the hole, the block's left line dragged past the hole to x 6; the one edge left,
  44 mm, is rounded (review AG, G1; 34662.230 mm3, by hand; `main` said "is gone"). One
  gusset moved off and one left: two pieces stand, and the Fillet says "has changed its
  ends" and rounds nothing.
- *The row says so* (N-162, N-171, N-176, N-180). A Fillet's, a Chamfer's or a sketch's edge found
  with a stored end that no longer stands at it says so on its row, as a notice and not a
  failure, for as long as it is so (a reopened file says it too): the row reads "Fillet 1
  (ends elsewhere)", and its panel "The edge Extrude 1 edge (Line 4 / Line 5) no longer ends at the
  end of Extrude 2 and the end of Extrude 2, copy 2 of Mirror 1 where it was picked; it is
  rounded from end to end, 100 mm. Open Edges and press Return to keep it as it is now". The
  status says it as health (N-165), as it says a count short of its total: after any other
  row's command, once, after that command's receipt and by the row's name ("Renamed to
  Datum. Sketch 4: ... Fillet 1: The edge Extrude 1 edge ..."), at every take for as long as it
  stands; in the receipt of the row's own command, its selection or Edges, once, and not
  again after it (with `main`'s status merged in, entering Edges said it twice). It is one of
  the bar's three notices with every other short one, in the tree's order: a fourth is counted
  ("1 more row has a notice"), whichever kind it is (N-201). The slot's sketch, "... where it was picked; the
  edge is 100 mm now. Edit Sketch, click its line, press Replace Reference and click the same
  edge to keep it as it is now". The same for G1 (44 mm, "no longer ends at the side of
  Extrude 2 along Circle 1") and for a boss's rim on a web made wider than the boss (review
  AG, F2: "The edge at Extrude 1 end / Extrude 2 Circle 1 no longer ends at the side of Extrude
  1 along Line 1 and the side of Extrude 1 along Line 3 where it was picked; it is rounded
  from end to end, 94.248 mm", 21.892 mm before): whose feature the end's face is does not
  matter. A stored end is held only where one of its own faces stands at an end of the edge
  found (N-180). *Two kinds*, told apart by whether a face of that end is still made: where
  none is (its curve deleted, its feature deleted), the row reads "Fillet 1 (end face gone)"
  and its words claim only that. Two r5 circles on the front line of a 100 x 40 x 20 block
  cut its top front edge in three; Fillet 1 is on the left piece, 25 mm, ending at the left
  circle's wall; that circle deleted, the piece runs to the other circle's wall, 65 mm, and
  the Fillet rounds all of it: "The edge Extrude 1 edge (Line 1 / end) ended at the side of Extrude 2
  along a curve no longer in its sketch where it was picked, and that face is gone; it is
  rounded from end to end, 65 mm now" (79200.651 mm3, by hand 80000 - 785.398 - 65 x
  0.2146, the round's end on the circle's curved wall about 0.002 off; review AG's fifth
  read, F1: before, nothing was said). The same of the right piece with the right circle
  deleted. A hole deleted says "ended at Cylinder 1 (removed) where it was picked, and that
  face is gone; ... 100 mm now" (a face whose feature is gone is named by the feature). A
  row with ends of both kinds reads "ends elsewhere" and says each end's own sentence. A
  piece still between the ends it was picked at, and an edge picked whole, say nothing. A
  sentence about an edge starts with "The edge" and gives each row's name as it was written
  (review AL, F2). Before, the sentence's first letter was made a capital: an edge of a row
  named "stock" was said to be an edge of "Stock", another row of the same part, and a name
  whose first letter is outside ASCII began the sentence in lower case. The status of Edges
  for a lost edge did the same ("Stock edge ... is gone"), on `main` and in
  v0.34.2 as tagged; it starts "The edge" now too. The words name the end that is not there and the length now; they do
  not say the edge grew, which a name cannot tell from a divider deleted. A row that has
  not built rounds nothing, and its words say only the edge's length: a Fillet made 30 mm on
  G1's 20 mm block fails, and Edges says "... no longer ends at the side of Extrude 2 along
  Circle 1 where it was picked; the edge is 44 mm now" (review AG, F2). *The doors*: in
  Edges the count says "1 edge, 1 ending elsewhere", or "1 whose end face is gone", counted
  by edge in that order ("2 edges, 1 ending elsewhere, 1 whose end face is gone"), and the
  status each edge's sentence and how Return keeps it as it is now; Return stores each such edge by its own name as it is now, on a Fillet of one edge
  too, and any edge taken away and clicked again is stored so at Return; it does so too
  where the Fillet then cannot be built (the row fails for that reason, with the edge
  kept). The row is plain after it, the volume the same, and one Undo brings the old name
  and the notice back. An answer to Return that the document refuses ("The feature could
  not use those edges") now ends Edges as every other answer does; before, Edges stayed
  open, waiting for an answer that had come (no gesture on the window is known to reach it).
  Edges counts and writes by edge of the body shown (review AL, F1): two stored picks found
  as one edge, the pieces of an edge whose divider is suppressed or deleted, are one edge in
  the panel's count, in the count of ends not held, in Return's receipt and in the guard on
  the last edge, and Return writes one name for it, once (review AL's two pieces of a
  block's top front edge, the cut between them suppressed: "1 edge, 1 whose end face is
  gone", "Fillet 1 now has 1 edge", one name in the saved file, 79414.159 mm3 by hand).
  Before, Edges counted "2 edges, 2 whose end face is gone" beside "Picked: 1 edge", Return
  saved the same name twice, and a click on the one lit edge took both away, leaving none.
  Until Return the stored picks are not touched: Escape, Undo of Return, and the divider
  unsuppressed with no Return between keep both. A sketch's door is in the sketch: Edit Sketch, click the projected
  line, Replace Reference in the sketch's toolbar, click the same edge: "Reference updated
  to ...", the row plain, the volume the same. Release Reference clears it too, and frees
  the line from the edge (the sketch gains degrees of freedom). The row's panel
  offers Use Pick, which asks for the face the sketch lies on, not the edge. Return keeps
  the edge as it is found now, by its own name. Where nothing divides it any more, that is
  the whole edge: on the bracket, a divider brought back afterwards (Length 1 put back to
  50) splits it, and the Fillet fails with "has split" and rounds nothing, as any edge
  picked whole does (95758.39 mm3, the part without the Fillet); Undo of that edit brings it
  back. Where a divider still stands, it is the piece that divider ends: on review AG's
  two-circle block with the left circle deleted, Return keeps 65 mm of the line's 100,
  ended by the profile's boundary and the circle that is left.
- *The designer's line drawn again, now.* "Delete Union 1 only": the window's sketch builds;
  Hole 1 and Chamfer 1 fail, which the bar names, and Fillet 1, which now finds its edges, is
  refused by the kernel ("cannot close the corner at (141.114, -3.000, -11.948)"). Line 2 of
  the link deleted and drawn again: the bosses and the holes build; four rows do not, the
  window's sketch and Fillet 1, "Extrude 1 edge (Arc 1 / top) has changed its ends", and the
  window's Extrude and Cut behind it (60041.867 mm3, the part without the window and
  without Fillet 1). Before, thirteen rows failed with "is gone". Both lines beside Arc 1
  drawn again (curves 4 and 5): the same four rows, at the same volume; under N-151 alone the
  bosses' sketches failed too, and thirteen rows with them. The half rim they hold
  ends at the flush boss's seam, which names no face, and at the line that was drawn again:
  neither end can tell which half it was. A line drawn again keeping its name (`redraw1`,
  next) is to give these four back.
- *A rim that became whole* (N-142). The web's end made larger than its boss (or the boss
  made smaller than the web's end): the boss's rim on the web's top, an arc between the
  web's two sides, becomes a whole circle. A closed edge where a flat face meets a
  cylinder, a cone or a sphere is the whole of the curve the two faces meet in, so it is
  found though the faces that ended the arc stand at no end of it. The window's sketch,
  its Extrude and its Cut build, and the slot is cut where it was (by a hand figure). A
  referenced arc whose edge became a whole circle keeps its extent: its centre and radius
  are the circle's, and its ends keep the angle the sketch last held them at, put onto the
  circle; moved with the web, they follow it; made smaller again, the arc's ends go back to
  the corners. A Fillet on such a rim rounds all of it. Between other kinds of faces (a
  flat face and a fillet's round, two cylinders) a closed edge is still refused in those
  words.
- *The Edges panel* says of a lost edge what its row says (review AG, F3): "Extrude 1 edge
  (Arc 1 / top) has changed its ends", "has split" or "is gone", not "is gone" for all.
- *Delete's bar* (N-142, N-151). Delete names a row as built on what goes when what makes
  one of the two faces of its edge goes, and when what makes the face at one of its ends
  goes and the other end is not at a face where one of the edge's own faces stops: the same
  question the build asks, read from the rows' own profiles. A rim of one feature (a
  cylinder's end, an extrude's cap on a circle's side), split by other rows' faces, is taken
  to be whole again once every row at the stored ends of its piece goes, and then is not
  named (where a third row still splits it elsewhere that is wrong: the limit is below). Where
  one of them stays, the rim stays split and its ends hold as any edge's do (review AL, F3:
  three 6 mm notches, each its own Cut, on the top rim of a cylinder of radius 20, a Chamfer
  on the piece between the first two; Cut 1 deleted now asks "Delete Cut 1 and what is
  built on it: Chamfer 1? Box 1 goes with them". Before, the Chamfer was not named, and the
  answer left it failed, "has changed its ends"; "only" still does, at 25027.450 mm3, the
  cylinder less two notches). Two holes in one edge and a Chamfer on the
  middle piece: deleting the first hole names the Chamfer (review AG, F2); with "only" it
  says "has changed its ends" and nothing is chamfered. Review J's finding 14 (the Chamfer
  named for a cutter's face at its edge's end, the other end at the block's own side) stays
  withdrawn: the cutter deleted, the Chamfer builds on the whole edge, by a hand figure.
  The delete table puts the bar against the build in every cell: of 106 cells, the bar
  names a row that then builds in 8 (a Hole on a round face, below), and a row fails that it did not name in
  2 (below); with the bar's reading of a rim taken out, a Chamfer on a cylinder's end split by a box a Union put on top is named and builds.
- *Held by* `crates/model/tests/refgone.rs`: 96 cells generated from the lists of
  the designer's three parts and their everyday edits, each asserting which rows build,
  the words of each that does not and the volume as the window writes it, and the cells
  N-135 adds (a piece cut away with the face at its end: refused, nothing rounded; an end
  clipped; a telling end redrawn; two picks that find one edge; a save and reopen in the
  middle of five edits); and by `crates/model/tests/silent_ends.rs`, review AG's F1 by both
  routes, F2, and the corner with one gusset moved off and with both, each against its hand
  figure; the bracket's Length 1 to 60 against its hand figure. Of the edge references in
  the 96 cells, 804 are found, 6 are refused while an edge between their faces stands (the
  window's sketch and Fillet 1 in three cells of the line drawn again), 21 are rightly gone
  (798, 6 and 23 under N-151 alone: the one cell that changes is both lines beside Arc 1
  drawn again). With N-151's refusal taken out, the three cells of F1 and F2 fail; with the
  bar's reading of the ends taken out, F2's bar fails; with N-158 taken out, the bracket's
  two cells, the two gussets' cell and the cell of both lines drawn again fail. The table
  records what each cell's rows say of an edge that ends elsewhere (N-162, N-180): four
  cells say it, the window's sketch on the boss's rim that became whole (the web's end made
  larger than its boss, "the edge is 75.398 mm now"; the boss made smaller, 69.115 mm), and
  the notch in the line at the rim's end and that notch taken out, whose end face is gone
  ("The edge at Extrude 1 top / Extrude 3 Circle 1 ended at the side of Extrude 1 along a curve
  no longer in its sketch where it was picked, and that face is gone; the edge is 39.242 mm
  now", and 39.931 mm).
  Ten more cells hold the notice against hand figures: the bracket at 50 (none) and at 60,
  G2's hole at 50 (none) and at 60, G1 and its Box form, the hole deleted and the link's
  line drawn again (H1, the part as saved to the last digit, 39.931 mm) in the second
  kind's words, and saying none: a piece still a piece, an edge picked whole; and one more,
  the edge picked again (none). Review AG's fourth read adds three: the boss's rim on
  a web 20 wide (none) and made 40 wide (said, 94.248 mm), both by hand; the rim cut by a
  pattern's copy of its own boss (F3, recorded: none, the whole rim by hand); an edge ending
  on a Fillet's or a Chamfer's face, that row deleted (none, by hand). Review AG's fifth
  read adds its F1 (the left piece and its mirror, said, 79200.651 mm3 against the hand
  figure, from the saved file; the middle piece refused, 79214.602), H1 through the
  sketch's door (Replace Reference on the same edge: the reference stored as the edge is
  now, nothing said, 58163.4913 mm3), the Fillet's door on F1's part (Return: the row plain,
  the volume the same, one Undo brings the old name back), Edges' count in each of its three
  forms, and a failed Fillet in Edges (F2). The door is held through the panel by review
  AG's steps (H2), by Edges and Return alone, and where the Fillet then cannot be built.
  With the notice taken out, these fail, and the window's tests of the row's suffix and
  words and of the doors; with N-176's "same end under another name" put back, F1's cell,
  H1's cell and the sketch's door, the two notch cells, the engine's own test, the Fillet's
  door for the second kind and the status's two cells of the Chamfer whose end face is gone
  fail; with the second kind's
  words out, F1's cell, H1's and the sketch's door, the hole deleted, the two notch cells,
  the row's words on the hole deleted, Edges' count, the Fillet's door for the second kind
  and the status's four cells of a Fillet's and a Chamfer's end face gone fail; with the
  failed row's words out,
  the failed Fillet's Edges test fails. The status (`status1`'s table,
  `app/src/refresh/tests/health_table.rs`) holds the notice as health in every order of the
  builds' answers: a Fillet, a Chamfer and a sketch, each in both kinds, after another row's
  rename (said once, by the row's name) and, but for the Chamfer that ends elsewhere, after
  the row's own selection (said once, in the receipt), with the row's panel read after each;
  with the notice not classed as health, the Fillet's and the Chamfer's rename cells fail
  (22 faults for each pair); with the notice left out of the row's note, every cell of the
  Fillet and of the Chamfer (88 and 66 faults; the sketch's cells were not run so). Edges' count test holds Edges' receipt: with its hold taken out, the bar says
  the notice twice and the test fails. The refusal is held by a cell of its own, which fails
  with Edges left open; the kept edge's test now reads the stored name as soon as the answer
  is taken, and with `kept()` made to send the names as stored it fails there, at once, the
  bar reading "The feature could not use those edges". Review AL's findings are held:
  in `app/src/edge_edit/tests.rs`, two stored picks found as one edge in five forms (Return,
  Escape, Undo of Return, the divider unsuppressed with no Return between, a click on the
  lit edge), on the saved file, the words and the volume by hand; with Edges counting by
  stored pick again, all five fail (17 faults). In `crates/model/tests/refgone.rs`, a row's
  name said as written ("stock" beside "Stock", "étau", and Edges' status for a lost edge);
  with the capital put back, all three fail. In `crates/model/tests/delete_table.rs`, six
  cells of a rim split by notches, each the question's words, and in five of them what each
  answer builds against a hand figure (the sixth, the third of three notches deleted, holds
  the words only: its volume, 25015.016 mm3 by hand and in the build, is not asserted;
  review AL's second read); with the rim's ends excused whatever stays (the code before), the
  two cells where a notch at an end of the piece stays fail; with the rim's exception taken
  out, the cell where both notches go and the rim is whole fails (and the known limit's
  cell below, whose Chamfer it then names). Two cells hold what review AL found no test of
  its own for: a Chamfer in Edges, built (1 mm, "it is bevelled from end to end, 65 mm now")
  and failed (30 mm across a 20 mm face, "the edge is 65 mm now"), each against its hand
  figure, which fails with the guard on the Chamfer's words alone taken out; and an end that
  two faces made, one no longer made and the other still made but standing elsewhere (a
  diamond groove's two faces, Line 1 drawn again, then the groove moved), of the first kind,
  "no longer ends at ... and the side of Extrude 2 along Line 4", which fails when an end is
  read as gone once any of its faces is ("those faces are gone"). Over the 851 parts that
  the tree tracked on 2026-12-07 (review AG's list), 6 say a notice: five end elsewhere (the
  bracket at 60 twice, G2 at 60, G1 and its Box form) and one has its end face gone (the
  hole deleted); none is a part nobody edited. On 2026-12-11 the tree tracks 1,266, and
  review AL counted 10 with a notice on this branch: 7 of the first kind and 3 of the
  second, the four more all edited examples (review AG's H1, the bracket after Replace, the
  widened web, F1).
- *Left as known*. A reference whose two ends are both silent is refused where two pieces
  stand between its faces: the link's half rim at Arc 1 after Line 2 is drawn again (above).
  Pick the edge again, or wait for `redraw1`. What is built from the end of a projected edge
  whose piece became the whole edge moves with that end: on the bracket, a point on the end
  of the projected corner moves 16 mm, from the gusset to the part's end, and a hole drawn
  from that point moves with it (review AG, G2: 95889.726 mm3 at 50, 105951.531 at 60, the
  same hole 16 mm to the left). The sketch's row says that its line no longer ends where it
  was picked, not that the point or the hole moved. A sketch that no feature uses says
  nothing, since its words come from a body built on it; a sketch on a free plane that
  projects the part says nothing either (v0.34.5 repairs this). A Hole placed by two edge distances, and a
  pattern's direction or axis taken from an edge, find their edges by the same rule and say
  nothing when one ends elsewhere. A boss's rim cut by a pattern's or a Mirror's copy of the same boss
  is stored with no ends, since a copy's faces carry its source's item; when the copy moves
  off, the rim is whole and the Fillet rounds all of it without a word (review AG, F3: 21572.519
  mm3 by hand, the whole rim rounded). It waits for the naming of copies. A curve drawn
  again where one was deleted is a new curve to the part until `redraw1`: a Fillet or a
  sketch line whose edge ended at its wall says its end face is gone although nothing moved
  (the link's line drawn again on its own ends: "Sketch 4 (end face gone)", "the edge is
  39.931 mm now", the part as saved), and one session clears it (Return in Edges; Replace
  Reference on the line, the same edge). Delete's bar reads N-151 from the rows' profiles but not N-158, which needs
  the body (how many edges stand between the two faces, and where the one left ends): it may
  name a row whose edge the build then finds whole. No cell of the delete table does so. An edge whose
  end a feature inserted before it has clipped is refused ("has changed its ends"). A
  closed rim between other kinds of faces (a flat face and a fillet's round, two cylinders)
  is refused as "has changed its ends" when it became whole. A face named by a curve that
  was deleted and drawn again says "is gone" (a circle or an arc deleted and drawn again, a
  notch's line replaced), since the face is named by its curve and the curve is new. The
  Circular Pattern's axis on the window is not this rule. What the bar gets wrong: a Hole
  on a round face whose end is made by the row deleted is named as going with it, though
  "only" leaves it measured from the end that is there then, and it builds; a Cut whose
  tool is a Fillet that fails once the row under it goes is not named; a Chamfer whose edge
  a deleted Intersect made is not named; a row the kernel then refuses for its own reason
  (the link's Fillet 1 after "Delete Union 1 only", "cannot close the corner"). The bar
  reads whether a rim stays split from the rows at the stored ends of its piece, not from
  the body: where those all go but another row still splits the rim, the row on it is not
  named and fails. On review AL's rim, the two notches at the ends of the Chamfer's piece
  deleted together and the third kept, the window asks "Delete Cut 1 and Cut 2 together with
  Box 1 and Box 2?", then says "Chamfer 1 failed. Chamfer 1: Cylinder 1 edge (top / wall) has
  changed its ends", at 25080.096 mm3 (the cylinder less one notch, no bevel). Knowing it
  needs the body before the question, as a Hole's measured end does; it is not done here.
  At 1320 x 900 the window cuts the notice short (the layout is `smalls2`'s, which left v0.34.4 for v0.34.5, decision N-283): on
  H1, Sketch 4's caption ends in an ellipsis, its panel shows two lines and the status stops
  after "Edit Sketch," with part of the next word, so Replace Reference cannot be read; on a Fillet with both kinds
  (review AL's middle piece), the panel stops in the first sentence and the status cuts the
  second, so that the end face is gone cannot be read.
  Left by review AL's second read (decision N-214), none of them a wrong part or number, each
  to be repaired in v0.34.4: (1) on a rim split by two notches with a Chamfer between them,
  one notch deleted or suppressed by itself first, Delete on the other names Chamfer 1 as
  built on it, although "only" leaves the rim whole and the bevel all round it (25070.957 mm3,
  against 25132.741 with the Chamfer deleted too): the bar reads the rows of this deletion
  and does not see that the other divider has already gone. The same on the rim of a through
  Hole, whose faces two features make, which is older than this piece. (2) Two stored picks
  found as one edge, one with an end face gone and one ending elsewhere: Edges counts the
  edge by the kind of whichever pick is first ("1 edge, 1 whose end face is gone" or "1
  ending elsewhere") and leaves the other kind's sentence out; the row and its panel say
  both. (3) A row named "the edge", or whose name begins with those words, is said with a
  capital, which can be another row's name.

**The properties panel, edge picks and sketch feedback** (smalls1, by-hand sessions 11 and 12,
decisions N-157, N-166 and N-178)

- With a part or a feature row selected, Chamfer and Fillet wait for edges. The prompt names the
  part that Return will act on. For example, "Chamfer: click the edges. Return takes every edge
  of Part 1". Escape cancels without an undo step. Already selected edges are used immediately.
  A face selected first still leaves the tool waiting for edges.
- A healthy plane or sketch no longer suggests a repair. Use Pick stays available to move a
  sketch from a base plane onto a face. A failed row with a lost pick keeps its repair advice.
  The engine identifies failures by kind, so a Hole that removes the entire body asks for a
  smaller diameter, and an oversized Chamfer asks for a smaller size. An unclassified failure
  still gets pick advice where the row accepts a new pick. This can suggest a pick even when
  the problem is a size.
- Length and angle fields show up to six decimal places without trailing zeros. Depths of
  20.00002 and 19.9996 now look different. A sketch dimension's Value keeps all its digits.
  The field table exercises the formatters. Additional tests read the inputs for ordinary and
  attached placement, a sketch point, section Offset and Hole coordinates. They check the
  worker's reply and the panel refresh separately. Restoring the old formatting at the sites
  in review AJ's diff fails all nine panel tests. The radius and section demos now expect
  12.34567 and 8.201903 respectively.
- On a round face, the Hole's Angle field and its explanation agree. A pick whose maker is
  unknown is described by its part or cleared once the tool consumes it. The part panel omits
  the last row's hole count. Counts stay on the rows because a repeat can include its seed.
- A sketch reports displaced centrelines and the reference geometry a typed dimension moved.
  This includes the centre of a circle or arc when its radius or diameter changes, the second
  point of a distance and the reference line for an angle or a distance or diameter to a line.
  The advice to Fix appears only when the moved geometry still has a freedom. Corners use the
  length format. A finished sketch counts centrelines separately from paths.
- The status tests compare combination and repeat warnings with the tree and row panels as
  answers arrive (N-175). Selecting a short Hole row gives its count once without repeating
  its name. Four and five Unions whose bodies are apart show the first three warnings and
  count the rest. A Mirror coincident with its seed reports that the copies add no material.
  The enclosure's original D cases have full counts. A new D case checks that New's question
  stays alone while Hole 1 reaches 4 of 5. The sketch cue beside a short count also checks
  that hold.

Known limits remain. A clicked position can show all six decimals. A length edit reports moved
centrelines only. Drawn corners can move silently, even on another side of the profile. A feature Mirror
stays beside its seed so it repeats the intended feature (N-050). The earlier investigation
could not reproduce the extra Undos for a dimension edit. Relation names in sketch receipts
can still differ from the panel. With a part's last row selected, Fillet's panel says
"Picked: Hole 1" where Return then rounds every edge of that part (found by the review of
this piece, 2026-12-11; the part and its volume are right).

**Closing a sketch keeps the corners where you drew them** (close2, N-182 and N-191)

- When Line or Path closes on its first corner, no corner moves by an amount that shows
  at three decimal places in millimetres except the last corner when the tool moves it
  alone and says so. The tool checks every corner and every existing sketch point in
  the solved drawing before keeping the closing direction or giving up a length for it.
- AK-3 is fixed. Even very close to the axis, the tool first tries to move the last
  corner alone. From the origin type 30 to the right and 40 up, then hold Alt and
  type 30 towards (0, 40.007). The cue predicts a 0.007 mm move to (0, 40).
  The circle of radius 30 just touches the vertical there. Squaring the close would
  cost a typed length, so the corner stays where drawn. Click and Return both say
  “The closing side is less than 0.001 mm off vertical and was not squared”.
- A typed length gives way only if the close holds it without adding a degree of
  freedom. A side that swings keeps its typed length. **v0.34.2 as tagged** traded
  a typed length under a false sentence when the Alt pointer was one to four pixels
  off the row. In the Front sketch from (80, −30), type 35 right, 42.135 up and 5
  left. Hold Alt, point at (300, 409) or (300, 406) in the original window (one or
  four pixels above row 410), type 30, then close by Return. The receipt said
  “The length of Line 4, 30 mm, follows from the close and was not added”.
  Set Length 2 to 50 and the saved Line 4 measured 30.257 mm, leaning 7.5 degrees
  from horizontal. It now keeps its 30 mm. The side still leans after that edit (7.4
  degrees, the first corner 3.9 mm from where it was drawn, by the fourteenth by-hand
  session's figures): a side drawn with Alt has no direction and nothing holds the
  start, and the status says so (“Sketch 1 has 3 degrees of freedom left”). What is
  repaired is the length and the false sentence, not the lean.
- **Known limit.** When the close needs to check a typed length, it can try
  two drags each on up to 32 free points connected to the chain (64 solver
  calls). If the check would take more, the close keeps the typed length
  and says the closing side “was not squared”. Unconnected curves and
  mechanisms that share only a fixed point do not count toward the limit.
- **Known problem: the check runs on the window's own thread and costs time there in a
  big sketch** (review AM's fourth read, decision N-220; the UI thread's time across the
  closing Return, this build against v0.34.2 as tagged, same file, same keys). A rectangle
  closed on the middle arc of 63 arcs: 1.1 to 1.2 s against 0.7 to 0.9. An outline of 32
  free corners in a sketch of 63 curves: 0.7 s against 0.06. The worst case found within
  the limit, that middle arc made Equal to eight more (31 connected free points, 62
  drags): 3.1 s against 0.7 to 0.8, with the window not answering meanwhile. A small sketch
  does not show it (a chain with 16 connected free points checks in about a thousandth of
  a second, by its engineer's count). A sketch of 90 curves or more is solved on the worker
  as before: the window stays live, and the worker takes 3.3 s of processor time where it
  took 0.44. Over the limit
  (33 connected free points) the close costs what it did and keeps the typed length. To
  be repaired in v0.34.4: the close goes to the worker by the work it will take, not by
  the count of curves alone.
- **Known limit.** On any chain the cue predicts the direction and the move before
  the solve. It can say “vertical” or “horizontal” where the receipt says “was not
  squared”, even with no tie, for example with an earlier Alt side followed by a
  typed 5. The receipt gives the result, by click or Return. The closing side gets
  no direction, the corners stay put and the sketch keeps its lengths.

**Joining a typed Line to a point** (`points1`, thirteenth by-hand session). Return or a
click joins the typed end to a sketch point outside the chain being drawn, the origin or a
part corner when the gap is at most 0.0005 mm and the sketch accepts the join.
If the join itself cannot hold, the end stays where typed. Hold Alt to place it freely.
The receipt gives the joined side’s length and angle. With the join made, Line tries
length first, then direction. It keeps a size only if it can hold and removes a freedom.
The receipt that ends the chain says which sizes were left out, including any the
sketch could not hold with the join.

When the chain closes, Line tries the closing direction and checks whether it can
replace a typed length before it tries the joined side’s sizes. Starting on a free
sketch point brings the free points connected to it into that check. With 32 free
points the check can take all 64 drags. With 33 it keeps the length and says the
closing side “was not squared”. A typed end that joins an existing sketch point
ends the line there.

On Front, click from (-60, -40) through (-30, -40) to (-30, -20), press Escape, then
start a Line at (-60, -40) and enter `36.0555 33.69`. Return says “Joined at (-30, -20).
Segment 36.056 mm at 33.69 degrees. Closed outline”. Extrude at 10 mm gives 3000 mm³.
Type the legs as `30 0` and `20 90` instead, and the joined side follows both leg lengths.
Changing Length 1 to 35 mm makes the diagonal 40.311 mm.

For a larger gap the end stays where typed. Choosing Coincident keeps the line, and the
second click takes the nearest other point within reach.

**Still open**

- A Coincident relation between distinct ends puts them at the same coordinates but leaves
  the outline open. With `36.0655 33.69` in the clicked example, two clicks at (-30, -20)
  add the relation and Extrude still asks for a closed outline.
- A last side typed back to the chain’s own first corner needs exact digits to close.
  From (-60, -40), enter `30 0`, `20 90`, then `36.0555 213.69` in one chain. Return
  leaves a gap of about 0.000044 mm. Clicking the first corner instead closes the outline.
- Where the joined side’s angle is kept, the example typed at 33.69 degrees shows
  “Angle 1 = 213.69°” because the closed outline runs along that line in reverse.
- Older than this release and not repaired (found beside `points1b`, decision N-232;
  v0.34.2 does the same): where a typed end meets an arc almost at a tangent and is not
  joined, ending the chain with Escape keeps it as an open path, makes the meeting a
  Tangent and moves the arc's end to make it one, by 0.0007 to 0.0014 mm in the cases
  tried, which shows at three decimals. The receipt “Kept as an open path…” does not
  name the Tangent.

**Checked after the merge** (`points1b`, decision N-232; tests only)

- A command that ends the chain says the sentence about the sizes left out in a large
  sketch too, where the answer comes from the worker. From a fixed point at (-30, -20)
  type `36.0555 33.69` to the origin, then press Hole with a point to drill: “Created
  Hole 1: at the point of sketch 1. The length and angle follow from the join and were
  not added”.
- If keeping a joined side’s typed length would move an earlier corner by an amount
  that shows at three decimal places, Line leaves the length out and says “The length
  could not be held with the join and was not added”; if the join itself would, the
  end stays where typed. This is met where the chain reaches the join through an arc
  that is almost tangent.

**Found by hand on this build, not repaired** (the fourteenth by-hand session, on `main`
before the tag, decision N-231; every volume it read, about 40, was its hand figure)

- **A step back from v0.34.2.** After a Cut splits an edge that a Fillet was picked on,
  the Fillet fails with “has split”, and Edges says of the saved pick that “it stays as
  saved until Take Away Lost takes it out”. That sentence is false here: click one of
  the two pieces and the saved pick is taken as the other piece at once, the panel reads
  “2 edges”, Take Away Lost is no longer offered, and Return rounds both (36105.889 mm³
  on the session's part, where the one piece clicked gives 36132.843). It is said, in
  the panel and in the receipt, but the designer clicked one piece. To round one piece
  alone, click the other, lit piece away before Return. It comes from this version's
  own rule for finding an edge again (an edge that another pick of the row is found as
  is not a candidate: decision N-135, point 5), which takes a click made after the split
  for a pick that stood beside the saved one; v0.34.2 leaves the saved pick lost.
  Traced by `refgone2`'s fourth read to the commit that built the rule; repaired in
  v0.34.4 (decision N-238).
- A feature cannot be put between a Hole and the Pattern that repeats it. Rolled back to
  before the Pattern, a sketch on a face is taken, and its Extrude Cut is then refused
  (“Linear Pattern 1 repeats this feature. Insert before its seed or after Linear
  Pattern 1”); the sketch stays, shown at the top of the tree, and has to be deleted and
  drawn again before the Hole.
- With every side of an outline typed, a click on the first corner does not close it
  until the pointer has been moved away and back; the status says “move the pointer
  farther from the corner” though the open end is 10 mm from it. Return closes it.
- A projected edge of the part, clicked in a sketch, is called a centreline (“Selected
  centreline. Press Delete to remove it”).
- The status rounds a depth it reports (“Depth 20 mm” for 19.9996; the field shows the
  figure). A join that leaves the sketch fully defined says “The angle could not be held
  with the join” where the angle follows from it. A typed end that joins the origin does
  not end the line as one that joins a sketch point does.

**Known problems of the release as a whole** (beside those each piece above lists; v0.34.2's
stand unless a piece above says it repaired one)

- **A step back from v0.34.2:** one piece of a split edge clicked in Edges rounds both
  pieces (the first line of the list above). It is said, on the panel and in the receipt,
  and it is not what was clicked. Repaired in v0.34.4 (decisions N-238 and N-243).
- **The release does not build against the platform as it was updated on 2026-12-10.** It
  needs Makepad `15cf31c3a`. The port (`port1`) is built: on the updated platform its
  reviewer passed the kernel's 2,589 tests, the facade's 44, the engine's 453, the model's
  832, the 34 demos and the 39 volumes. Its review is not clean (decision N-245): at its
  head a sketch with two sides lying on each other, which v0.34.2 refuses, is built as an
  approximate body, and an arc can lose its through-point when a file is opened.
  Not merged.
- **Built or in work, and not in this release** (each is v0.34.4's):
  - *The later rounds of the first piece* (`refgone2`; decisions N-214, N-223, N-238): the
    three things its second read left stand as that piece lists them at its end.
  - *Arc pressed in a Line chain makes an arc through three points*, not one tangent to
    the chain (`arc1`: built, its third read clean, decision N-239).
  - *A Mirror or a Pattern whose seed is suppressed does nothing and says nothing*
    (`seed1`: built, its review not clean, decision N-242).
  - *A row's notice is cut* at the end of the status bar and after two lines in its
    panel, and a caption too long for the tree is cut without a mark; *a fillet that
    fails on a tangent chain speaks of the edge that was picked*, where the narrow face
    is beside another edge of the chain (`smalls2`, in work).
  - *A curve deleted and drawn again is a new curve* to everything that named the old one
    (`redraw1`, decision N-155): not started.
- **Found on v0.34.2 by the review of the port, in code this release does not change, and
  not tried on this build** (decisions N-196 and N-245):
  - A loose line shorter than the sketch's zero (1e-10 mm in a sketch of unit size) takes
    a Coincident between its own two ends, and the relation is saved.
  - With a point on a circle, a Coincident between a line's own two ends is accepted in
    four cases: the ends are left 4.1e-10 mm apart and the circle's radius goes from 10
    to 12.76.
  - A refusal can name a relation, or a Fix, whose removal does not let the edit through:
    on the clevis, a dimension set to 27 names "Horizontal: Line 2".
- **The thirteenth by-hand session's findings on v0.34.2 that no piece above repairs**
  stand as that entry lists them: "Hole 1 repeated 2 times" beside a count of 3, an angle
  typed 91 shown as 89, a dimension's number that does not follow its line's, a circle's
  receipt without its diameter, Delete's words on Plane 1, Mirror wanting its plane
  selected first. So do those of the twelfth that the second piece above does not say it
  repaired (no Midpoint inferred while drawing, no Coincident of a sketch point with an
  edge of the part, a drag in the Line tool that orbits, "1e6" taken without a question).
- **Undo steps through a visit to a sketch one sketch edit at a time.**
- **What a whole run of the tests costs.** The app's test crate takes 8.5 hours of CPU
  (measured alone, at four threads), 86% of it in 70 tests of what the status says after
  an edit (decision N-236); the tests of this release's check took 1 h 41 min on 18 cores
  for that reason, and every round of every branch pays it. No test was dropped to tag
  (`testtime1`, v0.34.4).
- **Not tried by the session on this build** (its own list): crash recovery, the exports,
  Arc in a chain, an angle typed as 91, the Corners field, the last line of "Still open"
  and the second pointer row of the close's second example.

**Architect's grade, given on 2026-12-12 at 18:17 on this release: 84 of 100** (90
passes; decision N-046). The grades before it: 81 on v0.34.2, 75 on v0.34.1, 76 on v0.34,
83 on v0.33.5, 85 on v0.33.1, 78 on v0.32, 72 on v0.30.6, 66 on v0.30.5.

| For | Points | What it lost them |
| --- | --- | --- |
| It does what it says | 23 of 25 (the tester's mark, on `main` before the tag) | Two new parts were built, and every claim the session tried held: the edge that was called gone is found, with true words and the hand volume; Delete's question named exactly the row that then failed; the close held corner by corner in the saved files and the join's example word for word. But a feature cannot be put between a Hole and the Pattern that repeats it, and the refusal cost a sketch drawn twice. |
| It tells the truth | 22 of 25 (the tester's mark, on `main` before the tag) | About 40 volumes, each the hand figure to every digit shown; resaves byte for byte; no work lost. But "it stays as saved until Take Away Lost takes it out" is false once a piece of a split edge is clicked, and Return then rounds a piece that was not clicked; an example of the close's piece said less than the whole (the side still leans; corrected before the tag); a projected edge is called a centreline. |
| A SolidWorks user needs no guide | 15 of 20 (the tester's mark, on `main` before the tag) | As on v0.34.2. Two parts were built without a guide. What cost a workaround: a click on the first corner of a typed outline that does nothing until the pointer has moved, the insert between a Hole and its Pattern, and a lost edge that cannot be replaced by clicking one piece. |
| The code can be kept | 16 of 20 | The rule that finds an edge again is one function with one recorded table, the close's rule is one condition that was read clean, and no kernel type crossed the seam. But the fifth point of that function, which the architect ruled (N-135), is the step back, and a designer found it by hand where the reads of that piece had not; what the second read of `refgone2` left has since taken three rounds and a fresh engineer and is not in this release; the close's check of a typed length runs on the window's thread, 3.1 s in the worst sketch found against 0.7 (listed; rule 4); a run of the app's tests costs 8.5 hours of CPU; and the tree is tied to a platform that has moved, with the port's review showing that the engine's own checks lean on the solver's last digits in more places than the three first named. One less than on v0.34.2. |
| The record is honest | 8 of 10 | The build was used by hand before its tag; what that found is in this entry, the step back first and called one; every sentence the session tried held. But one example needed the session to make it whole; three decisions and the roadmap gave the cost of a test run as "ten core-hours" where it measures 8.5 (corrected at the tag); and the first piece of this entry runs to three hundred lines, more than a session can try by hand. |

The grade rose by three, and the marks a designer gives rose in two of the three lines.
It is six short. The designer's three lines are where the points are: a click on a piece
of a split edge that takes the lost pick's place, a notice that can be read whole, a
repeat that says its seed is off, a tangent arc from the end of a chain, and a typed
outline that a click on its first corner closes. All five are built or in work as
v0.34.4, and nothing new starts before they are read clean (decision N-101). The code's
points come back with the port, with the cheaper tests and with the close's check off the
window's thread.

## v0.34.2: repairs (2026-12-08)

The repairs that missed v0.34.1's cut, most of them in the sketcher. No new command. Each
piece below was read and run on its branch by an engineer who did not write it before it
merged (decision N-101).

**The worst finding of the tenth by-hand session, a sketch that calls an edge of the part
"gone", is not repaired in this release.** Its repair was read six times, and the sixth read
was not finished when the release's box closed (decisions N-167, N-179 and N-183). It is the
first of the known problems at the end of this entry and it leads v0.34.3.

The release check on the tagged tree's program (`bd3727bd`), alone on the machine, on
2026-12-07 from 15:09 to 17:50: 34 demo
scripts, each judged by its exit status and its last line; 2500 tests passed and none failed
(8 ignored); v0.34's demo four more times; the solver comparison (828 passed); the table of
volumes (39 bodies as recorded). The last piece below (`close1`) merged on a read that is
not clean of one fault: that fault is listed in the piece, `main` had it to the last digit
of the saved file, and where the two differ in the twenty chains its reviewer played on
both, `main` is the one that moves a corner without a word or leaves a wrong part
(decision N-182).

**Lines drawn square stay square, typed or clicked, and a Dimension click on nothing says so** (sketch9)

- A Line segment drawn by a typed length now goes where the pointer shows, and where the pointer
  shows the sketch's horizontal or vertical it is drawn exactly along it and gets the same
  Horizontal or Vertical a clicked segment gets. "Shows" is within the Line tool's snap reach of
  the axis through the segment's start (the 8 pixels the view snaps to a point within, 2.4 mm at
  the zoom a sketch opens at) or within 2 degrees of it, whichever is wider, so a hand one grid
  step off near a corner still draws square. Before, a typed segment got no direction at all:
  the designer's stepped shaft typed as 10, 30, 5, 40, 3, 25, 12 and Return opened with "Outline
  added: 1 horizontal, 7 length dimension, 1 coincident with the origin" and 6 degrees of
  freedom. It now reads "Outline added: 4 horizontal, 4 vertical, 6 length dimension, 1
  coincident with the origin. The length of Line 7, 12 mm, follows from the close and was not
  added", fully constrained, with nothing added by hand (`close1`, below: sketch9 had left the
  closing side on the axis without its Horizontal). A clicked segment's rule is unchanged
  (within 2 degrees).
- The cue is the segment the next act makes (N-140, N-144). With the Size field empty the next
  act is a click: within 2 degrees of an axis the preview is drawn along it and the status says
  so ("Segment 18 mm, horizontal, 2 corners"); outside, the preview goes through the pointer and
  the status gives the angle ("Segment 18.028 mm at 3.18 degrees, 2 corners"), and the click
  lands there with no relation, so a slope of 2 mm in 50 is drawn by two clicks. With text in
  the field the next act is Return or a click, and the preview and the status are the segment
  either makes:
  "Segment 50 mm, horizontal, 1 corner" with the preview 50 mm long (before, the pointer's 30
  mm), "Segment 20 mm at 45 degrees" for "20 45" (before, "horizontal" along the axis, and Return
  made 45 degrees), "Segment 20 mm at 0 degrees" with the pointer on the start, and, with text
  Return cannot read, Return's own words with no preview. One function makes that segment
  (`Drawing::next_line`): the status says it, the preview draws it, Return or a click commits
  it, and a click keeps its relation. Near the start, within the reach of both axes, only the 2 degrees
  count. Alt draws where the pointer shows with no direction, and the cue turns as soon as Alt
  goes down, before Return.
- A size typed in the field is the size whichever act follows (N-147). For a Line segment,
  type the length (or a length and an angle), point where it goes, and press Return or click:
  both make the typed segment, and either empties the field. Before, a click with "50" in the
  field made the pointer's segment while the status said "Segment 50 mm, horizontal", and the
  50 stayed for every later click. With text the field cannot read, neither Return nor a click
  makes anything and the status says why in the field's words; empty the field (Escape in it,
  or delete the text) and a click places a point by the pointer again. The words "The point goes
  on ...; hold Alt to place it free", the lit place and the pointer's cross lit green on a point
  are now said and drawn only where the next act ties its point there: a click with the field
  empty. With a size typed the end goes where the size puts it, tied to nothing, none of them is
  shown and the pointer does not snap to points (it only shows the direction) (before, they named what the pointer
  was on, on main too). The same holds for the other tools whose Return reads the field while a
  shape is in work: the Rectangle and the Centre Rectangle ("60 40" now says "Rectangle 60 x 40
  mm" and draws it, where it said "Rectangle 10 x 10 mm" and drew the pointer's square, on main
  too), the Circle (the diameter) and the Slot (the width, after both centres): the status and
  the preview are the shape Return or a click then makes. The Path, the Centreline and an arc
  read no size: a click there is a click whatever the field holds.
- A double click ends a Line chain where its first click left it, whatever that click made
  (N-148). Before, with a size typed, its first click made the typed segment and its second,
  now away from the new corner, drew a segment back over it and left the chain open. A double
  click is the event's own count (a second press within the platform's double-click time and 5
  pixels of the first), not where the last corner is. In the Rectangle, the Centre Rectangle,
  the Circle and the Slot a double click is two clicks, as before: the shape, then the next one
  begun. Escape with a text in the field empties the field and keeps the chain, wherever the
  key focus is; with the field empty it ends the chain as before. A click the field's text
  refuses says why and "Escape empties the Size field". Where the pointer is on what a click
  with the field empty would tie the point to (a point, a line, an axis) or on the chain's first
  corner, and a size is typed, the status adds "The typed size is used; empty the Size field to
  place the point on Line 1, at (35, 6)" (or "... to close the outline on its first corner").
  Where the typed size's own end is the first corner, the status says "The typed size closes
  the outline on its first corner", and Return or a click closes it (sketch10; before, it said
  only "Segment 30 mm, vertical, 4 corners"). After a typed click the pointer stays where it was clicked: the next cue measures to it.
- Where the pointer is after a click is said whole (N-149, N-150; `sketch9c`). A Line click
  with the field empty whose pointer has not left the place of the chain's last click (the
  8 pixels the view snaps to a point within, the reach that already made a click on the last
  corner a click on that corner) places nothing, with Alt held or not, and the status says
  so before it and after, after the count of corners: "2 corners. A click here places
  nothing: move the pointer farther from the corner, zoom in, or type a length" (it said
  "Segment 0 mm, 2 corners"; until sketch10, "... move the pointer to the next corner"). A
  size typed there goes the way the pointer is from the corner, though the view snaps the
  pointer onto it, and along an axis through the corner where the pointer is within a pixel of
  it: the pointer 2 mm below (20, -20), a fraction of a pixel to the side, and "2" makes
  (20, -22), "Segment 2 mm, vertical" (before, "at 0 degrees", and (22, -20); in review AF's
  eighth read of sketch10, "at -87.18 degrees"). Nearer than 2 pixels, where the pointer still
  rests on the click, it goes at 0 degrees as before; the Rectangle and the other shapes are as
  before.
  The same is said, with no segment drawn to the pointer, where the pointer rests on the last
  corner. Before, with a size typed, a slow second click where the first was drew a segment
  back over the typed one (two clicks at (20, 30) after a typed 50 made (20, 0)-(20, 50) and
  then (20, 50)-(20, 30)); `main` refuses it with "Choose a different corner", which now reads
  as above. The second click of a double click still ends the chain. With a size typed a
  click still makes the typed segment. Two more places where the status said "Segment ..."
  and the click refused, on `main` too, now say the click's own words, with no preview: the
  pointer on a middle corner of the chain ("That corner is already in this chain") and on the
  first corner of two ("A line outline needs at least three corners").
- The tie the status speaks of is what the click's own placement would find where the
  pointer is, worked out whenever the cue is made: after a click, when the field fills or
  empties, when Alt goes down or up. Before, it was the one found by the pointer's last move:
  after a click the status had no tail at all, and typing a size then named what the pointer
  had been on before the click ("empty the Size field to place the point on the Horizontal
  axis, at (20, 0)" on the corner just placed there, where such a click ends the chain or is
  refused). The view decides what the pointer snaps to by one rule, which the click and the
  cue both ask (with a size typed the cue asks it with the points a click with the field
  empty would snap to). The status now also says where a click joins a point and so ends the
  line ("The point goes on Point 4, at (30, 2), and the line ends there; hold Alt to place
  it free"; with a size typed "... to place the point on Point 4, at (30, 2), and end the
  line") and where it closes the outline ("Segment 28.284 mm at -135 degrees, 3 corners. A
  click here closes the outline"). After Return makes a typed segment the cue measures to
  where the pointer is, not from the new corner to itself.
- A direction a chain would get by itself is added only if the sketch has one freedom fewer
  with it, asked of the sketch on a copy before the chain is added (N-145): where a segment
  brings nothing but its join, its length and its direction (its far end is new and tied to
  nothing, and it has no tangency or typed angle beside it), its direction cannot be redundant
  and is kept without asking; every other is asked (one inspection with none of those and one
  more for each). So a line between two ends already held on an axis, a segment between two
  held points 0.2 mm off level, or a level line leaving an arc whose shape is held, tangent to
  it, gets no Horizontal or Vertical, and nothing is said of it. The closing side is the
  exception (`close1`, below): where typed lengths hold it, its direction is kept and a length
  gives way, and the receipt says so. A line drawn on an axis keeps its Horizontal and one tie
  to the axis, as before. A direction typed as an angle ("40 270") is kept as typed. A typed
  chain asks at most three inspections at its close whatever its length (3 closed with the
  trade of `close1`, 0 open, for 5, 20 and 40 segments; it was one more than its directions); a
  clicked chain asks one more for each tangent line. Review AF's chain of 20 typed lengths in
  the channel's Sketch 2 (98 curves, 291 relations) asked 22 inspections, then 2, and 3 with
  the trade of `close1`.
- A chain closed by typing its last length back to its first corner now says what was added
  ("Outline added: ..."), as Return and a click on the first corner do, and a receipt no longer
  counts a typed length the sketch left out as implied by the others.
- Dimension, clicked on nothing it can measure, now says so: "Nothing to dimension here.
  Dimension: click a round curve for size, ..." (or, with a point already picked, "... click
  another point, a line or a support edge"). Before, it showed its first prompt again, as if
  the click had not arrived. The relation tools already said "No sketch curve or point here"
  before their prompt.
- Held by tables built through the tools: 216 chains (clicked or typed x nine directions x
  four starts x three ends), 15 square chains, 48 pointers one, two and four grid steps off at
  four distances and two zooms by the next act, the Size field's text (nothing, "50",
  "20 45", "20 3", "20 0", "20 90", "0.5in", "abc") by the act (a click; Return; a double click)
  by the same pointers (1104 cells), each asserting that the end made is the preview's end, that
  the status is the made segment's words, that the field is empty after an act that made
  something and that a double click ends the chain, 224 cells of the Rectangle, the Centre
  Rectangle, the Circle and the Slot by their texts, acts and four pointers, 12 cells of the
  status by what the pointer is on and the field's text, review AF's fourth read's D1 and D3,
  review AF's section-3 rows and its third read's F1 (on a point, an axis and a line, each beside
  the field left blank), F2 and F3 by name, 135 cells of the field (empty, a size, a text it
  cannot read) by where the pointer is (free; on a point, a line, an axis; on the first corner;
  on the last corner; not yet away from the last click after a plain click, a click squared by
  the two degrees and a typed click) by the act (a click, a double click, two slow clicks,
  Return, Escape), each reading what was made against what the status said before it (28 of
  them failed on the build before), review AF's fifth read's E1a, E1b, E2 and E3, the middle
  corner, the first corner of two and Alt by name, a test of the view's one snap rule asked
  with another list, the designer's profile and review AF's run one grid step off by name,
  cells through the window for a line between held ends, a chain between partly held ends and
  Alt going down before Return, the fallback that keeps a path's joints when a tangency
  conflicts, five cells of tangent joints, the inspections a chain's close asks, and 200 clicks
  (the Select tool at the same place as the oracle). The chain tables run both ways, with the
  rule and with every direction asked, and give the same relations, receipts and freedoms. Each
  table fails with its repair taken out.
- Known problems: a click in a relation tool on a line under a label or on an axis did not
  fail on this build in any place tried (it picks what Select picks); the designer's silent
  clicks were not made again. "The relation is redundant" for Horizontal on the 25 mm step
  is true: the closing side, the last vertical and its length already hold it. Vertical on a free horizontal line lying on the sketch's
  horizontal axis is refused ("Line 1 needs two different endpoints"), and Horizontal on one
  on the vertical axis; the solver's. The trial runs where the chain is added (the window's
  thread, or the sketch worker in a large sketch); in the channel's Sketch 2 one inspection
  costs about 4.9 s of CPU. On the hidden window review AF's chain now answers 21.9 s after
  Return (150 s before; main, which tries nothing, 7.4 s by the same script), the sketch
  answering "Solving sketch" meanwhile; making one inspection cheaper is the solver's. The closing side Return draws with the field empty takes the
  click's rule from its ends, and the trial may leave its direction out as held by the others,
  where the cue had said "horizontal".
- Known: a Rectangle or Centre Rectangle typed as "60 40" holds its square and its two sizes,
  but its receipt does not count the sizes; nor does a typed Circle's or Slot's. A typed segment's end, or a typed shape's corner,
  that lands exactly on a point or a line is not tied to it by its Return (N-147): a click on
  that point then ties the end to it and ends the line (sketch10); on a line, tie it by hand. Alt held
  only with the Return (not pressed before it) draws free where the cue had said "horizontal":
  the cue cannot show a key it has not been told of. A Rectangle, Circle or Slot clicked with
  the field empty still says "Rectangle 0 x 0 mm" before a click on its first corner, and the
  click's refusal after it. A segment made by a typed size (Return or a click) is taken off by
  Backspace in one step, and the field's text does not come back; Undo while a chain is in work
  undoes the last change to the sketch, not the chain's last segment (as for clicked corners, on
  main too). A double click whose first click closes an outline begins a new chain with its
  second, as on main.
- Known (N-150): a very short free segment (Alt held, its end within 8 pixels of the corner
  just placed) is placed by moving the pointer away and back before the click; on `main` it
  could be placed at once. Right after a typed click with the pointer resting on a point, a
  click there places nothing: move away and back to join it. The rule of the last click is the
  Line's in its straight stage: an arc's clicks and the Path tool are as before.
- The cue is made again when the view changes under a still pointer (N-153, review AF's C1): a
  resized window, Fit, a standard view, a zoom with the wheel, a turn or a pan (at its release).
  Line, click (0, 0) and (20, 0), the window resized without a move: the status said "2
  corners. A click here places nothing" (on `main` before, "Segment 0 mm, 2 corners") while a
  click there made (20, 0)-(59, -10); now it says "Segment 40.262 mm at -14.381 degrees, 2
  corners", and the click makes that. Fit's words give way to the cue where Fit changed what is
  under the pointer. Held by the view's table of every change and, on the app's paths, by the
  cue and the click after a resize, Fit and two standard views, and by the leave of the last
  click measured at 3, 7 and 12 pixels (it failed nothing when broken before, T1).

- A click with the field empty is stored where its cue drew it, tied to what the cue named and
  to nothing else, and the corner it starts from stays where it was (sketch10, N-157, N-160,
  N-161): in every tool whose add gives a straight segment a Horizontal or a Vertical (the
  Line and the Path's straight stage between corners, the Centreline between its ends, the
  Slot between its centres). One answer serves the cue and the click. On nothing, a click
  within two degrees of an axis through the last corner goes on that axis. On a point, the origin or an end of the
  part's edge, it goes there, tied, at its own angle. On an axis, a line of the sketch or the
  part's edge, where the place on the axis lies on it too, it goes there, squared and tied;
  otherwise the nearer of the two to the pointer answers: nearer the square, the click is
  squared and tied to nothing; nearer the thing, it goes on the thing, tied, at its own angle.
  Before, the chain was drawn with the corner where it was clicked and, when it was added, its
  Horizontal or Vertical moved both ends to their mean: (-70, -30) then (-40, -29) was saved at
  (-70, -29.5) and (-40, -29.5), and in the designer's L the cues said 7, 52 and 31 mm where the
  sides were made 8.5, 51.5 and 31.5. From (5, 1) with the pointer on the Horizontal axis at
  (35, 0), `main` said "Segment 30 mm, horizontal ... goes on the Horizontal axis, at (35, 0)",
  drew (5, 1)-(35, 1) and saved (5, 0)-(35, 0); it now says "Segment 30.017 mm at -1.909
  degrees ... goes on the Horizontal axis, at (35, 0)" and saves (5, 1)-(35, 0). The next cue
  measures from the corner as it is saved. The Centreline and the Slot say the direction their
  line is given ("Centreline 30 mm, vertical", "Slot centres 30 mm, horizontal. Click the other
  centre") and the add gives it from the cue's answer, not again from the ends: from (1, 60) to
  the Vertical axis at (0, 90), `main` said "Centreline 30.017 mm ... goes on the Vertical axis",
  answered "1 vertical, 1 coincident" and saved (0, 60)-(0, 90); it now saves (1, 60)-(0, 90),
  on the axis, with no Vertical. The Rectangle, the Centre Rectangle, the Circle and an arc's
  ends near square are as before: their clicks stay where they were placed. A click whose Alt
  differs from the cue's (no key event told the cue of it, as through the remote control) makes
  the cue again with its own before it stores (review AF's G2).
- Return answers for the Size field wherever the key focus is, as Escape does (sketch10). With
  "2O" typed and a refused click having taken the focus to the view, Return closed the Line's
  outline; it now says the field's refusal and makes nothing, and with a size typed it makes the
  size, in every tool that reads the field.
- What the cue promises, the click does (sketch10). Where a point of the sketch, the origin or
  an end of the part's edge lies at the chain's last corner (a typed end landed on it, or an
  Alt click placed it there), the cue says
  "3 corners. A click here puts the last corner on Point 7, at (59.119, 8.32), and ends the
  line", and the click does: the corner is tied to the point and the line ends (it closes the
  outline where the point is the outline's other open end). Before, the cue said "Segment 0 mm
  ... The point goes on Point 7 ..., and the line ends there" and the click answered "Outline 1:
  A path needs at least three different corners" (or closed the outline with a fourth side of
  0 mm), or, where the view snapped to the corner itself, the cue said a click places nothing
  and the click placed nothing; on the origin or a corner of the part, the click added a side
  of 0 mm. The
  Coincident tool's second click where two points lie at one place takes the one not yet
  picked, the origin included (it said "No outline selected").
- Held by: 1440 cells of every click with the field empty, in each tool that draws from one
  click to the next (the Line, the Path, the Centreline, the Slot, the Rectangle, the Centre
  Rectangle, the Circle, and the Line's arc; which of them the add gives a direction is read
  from the saved files, and is exactly those the answer squares), by (what the pointer lands on: nothing,
  an axis, a line of the sketch and the part's edge, each along the segment and across it, a
  point, the origin, an end of the part's edge; the segment exactly square, within two degrees
  and not; the start on that thing, 1 mm off it and 20 mm off; horizontal and vertical), the
  answer worked out by hand and read from the cue, the drawing and the saved file; each of the
  answer's conditions taken out alone fails cells of it or a test named for it (another tool's
  click on a line, the join at the last corner, the typed size a pixel off an axis). 96 cells through the window's click, each saving the document and reading the saved
  file (where the segment starts: the origin, a free place, a corner of the same chain, a point
  of another outline; horizontal or vertical; one degree over, one under, 2 mm off at 30 mm and
  exactly on the axis; then a click, a typed length or a close): the start where it was clicked,
  the corner at the cue's point, and each next side as long as its cue said (46 failed with the
  repair out); the designer's three clicks and a click held by a point and by a line by name; 10 cells of Return from the view against
  Return in the field (five tools by a size and a text the field cannot read; 10 failed); 10
  cells of every cue that says a click ends the line or closes the outline (on a point; on a
  point at the last corner, exactly and within rounding; on the first corner; a typed size that
  closes), after a clicked and after a typed last corner, read from the document, and the join
  where the view snapped to the corner itself; the Coincident
  pick at one place (two ends, a point on the origin); the typed close and the typed size near
  the corner by name; the join on the origin and on the part's corner, after a clicked and a
  typed last corner. The 135 cells' squared row now holds the corner to 1e-6 where it allowed
  1 mm for the move. Each fails with its repair taken out.
- Known (sketch10): within 2 pixels of the last corner, a typed size goes at 0 degrees: the
  pointer shows no way there. A close on the first corner within two degrees of an axis is
  squared only where its last corner can be moved alone and a little, as its cue says, kept
  square where it reads square already, and otherwise left as drawn (`close1`, below). Two ends made Coincident where they lie at one place (a typed end on another
  outline's open end) leave the outline open: closing it needs the sketch to merge the two
  points into one, every curve and relation taking the one kept (review AF's F3). A double click
  whose first click joins a point at the last corner begins a new chain with its second, as one
  whose first click closes an outline does (F6).

**The link and the lever go to STEP and read back** (step3, decisions N-138, N-141)

- The link (by-hand session 10) and the lever with its boss changed (by-hand session 9)
  are now written to STEP and read back by Solid's own reader. Before, both were left out
  ("Left out Part 1: it would not read back from STEP (... a boundary edge lies off its
  surface). Nothing of it was written"). The link writes 58163.491290413 mm3 and reads
  58163.491327216; the lever writes 31751.726372945 and reads 31751.726389431. The link's
  file is 184632 bytes (28 fitted edges, 468 spans); the lever's 77008 bytes (17, 175).
- Why: an edge where two faces meet along a curve the kernel traces is fitted with
  Bezier spans, and the kernel checked the fit only at the traced points. Between them a
  span could lie 0.000023 mm off its face, in a file that states 0.00001. The kernel now
  measures each span after the fit and splits one that lies off by more than 0.0000045
  mm. The link's fitted edges were 2.283e-5 mm off at worst and are now 4.255e-6; the
  lever's 4.510e-6. The trace itself is as before (the link's 20 traced curves are point
  for point the same).
- Held by a table of 664 junctions built of real bodies (bosses against flat, slanted and
  round walls, fillets, holes, planes through tori), each junction in one placement, each
  edge measured against its two faces in closed form and each volume against its record and
  a hand figure: 661 build, as before; the largest distance is 4.511e-6 mm (4.351e-5 before), with 18 edges over
  1e-5 (1206 before), all of them in the known problem below. Volumes move by at most
  7e-9 of themselves; three bodies of the volumes table moved in their last digit
  (-4.5e-11) and are recorded again. Building the table takes 892 s of CPU (778 before).
- Known problems:
  - *A fillet that ends on a slanted or a round wall at a corner* leaves the edge where it
    meets that wall up to 0.000025 mm off the fillet (9 junctions of the table, 18
    edges, 1.37e-5 to 2.53e-5 mm), as before. Such a part is left out of a STEP file:
    "Left out Part 1: it would not read back from STEP (Solid 1 '...' was left out: face
    #424: a boundary edge lies off its surface). Nothing of it was written" (the boss 10
    against the slanted wall rounded R1, a cell of the app's export test). That edge is
    held to the fillet's own tolerance on purpose: refined nearer, the fillet's check that a ball of the next radius fits (kept fault 7) cannot
    solve its sections on it and lets a fillet through that then fails at its corner.
    The kernel's test keeps the seam between two rounds at 1.975e-5 mm off.
  - *A fillet along a cylinder cut by a slanted plane* is fitted by the fillet's own
    marcher, which this repair does not reach: its edges lie 3.72e-5 mm off. Such a part is
    left out of a STEP file, as on v0.34.1: "Left out Part 1: it would not read back from
    STEP (Solid 1 '...' was left out: face #285: a boundary edge lies off its surface).
    Nothing of it was written" (a cylinder of radius 10 cut by a plane leaning 30 degrees,
    its edge rounded 1 mm; review AH).
  - *The fillet where a boss meets a slanted wall can be refused or built depending on
    where the part stands in space* (kept fault 8). The same boss of radius 15 against the
    10 degree wall is refused at 1, 2 and 3 mm as the table places it; moved, or turned, it
    builds 1 mm or 3 mm; made as a document (Y up) it builds 1 mm and 3 mm. When it is
    refused nothing of the Fillet is built and its row says so ("the 1 mm fillet runs into a
    neighbouring face it cannot trim against (often too large for the material beside the
    edge: try a smaller size) (Fillet Merge Failure: Result Is Not A Closed Manifold
    Solid)"); when it builds on such a wall, the part is left out of a STEP file with the
    words above (face #424). The same on v0.34.1.
  - *A corner rounded over a chamfer and a round* (a box with a 5 mm chamfer and a 3 mm
    round on two top edges at one corner, then the corner's upright edge and the two at its
    top rounded 2 mm) is left out of a STEP file, as on v0.34.1: "Left out Part 1: it would
    not read back from STEP (Solid 1 '...' was left out: face #256: a boundary edge lies off
    its surface). Nothing of it was written". Which edge lies off was not traced (review
    AH).

**A STEP file Solid writes reads back, and the export's words when a part is left out** (step2)

- A file Solid writes is now read by Solid's own reader when its coordinates carry rounding
  noise along a round face's seam. Before, a plane ring or a round face whose edge lay within
  0.00001 mm of a cylinder's or a cone's seam was trimmed on the wrong side of the seam and
  refused ("128 of 255 boundary edges did not survive triangulation"): the designer's lever
  whose last Fillet failed could not be exported at all. It now writes, and reads back at the
  window's volume (24131.42 mm3). This repairs v0.34.1's known problem "A STEP export can be
  refused by its own read-back check". The repair is in the geometry kernel (decisions N-109,
  N-129): an edge on the seam that its face uses twice takes both sides and the kernel picks
  one; one its face uses once takes the side where its face lies. Held by three tables: 128
  faces bounding a hole or ring x 4 places x 4 noises (35 refused before, 3 now), 64 sectors
  of a cylinder or cone written and read back with noise, and the kernel's 112 cells.
- The export's read-back now compares what it reads with the body written: the count of
  solids, the volume and the area. A body that would read back as another is not written.
- When the whole part is left out, the words name the part as the tree does ("Left out
  Part 1: it would not read back from STEP (...). Nothing of it was written"), not its last
  feature, which read as that one feature dropped. Each failed feature is named with its own
  reason ("without Hole 1 (failed: the top of Extrude 2 is gone. ...); Cut 3 (failed: its
  tool Extrude 5 waits for Sketch 5, which failed)"), each name once.
- Known problems: the link and the lever with its boss changed were still refused by the
  read-back here; step3 above writes them (a fillet ending on a slanted or round wall at
  a corner still is not). Three faces with 0.0000001
  mm of noise are still refused, in words (the plane with three holes at 80 mm, the lever at
  80 and 1000 mm). A file read with that noise can be accepted with its volume right and
  built again only approximately. An encoding error still names the part's last feature
  ("Could not export Chamfer 1: ...").

**Every part that fails in an edit is said, whichever answer comes first** (refreshflake2, from review AD)

- Repairs v0.34.1's known problem *When two parts fail in one edit, the status can name only
  one of them*. Each failing part keeps its own sentence for the revision: what its history
  says, or its raw failure until the history has answered. What the status says after the
  receipt is made from those sentences each time the window takes answers: one sentence for
  each part, in the tree's order of parts. Before, it was replaced by the last batch of
  answers. Two parts that fail in one edit are both named, and two parts that fail alike are
  each said.
- The count of rows that wait belongs to its own part: "Extrude 1 failed. 12 features wait
  for it. Extrude 4 failed. 11 features wait for it". A row that waits, answered after the
  histories, no longer brings another part's count with it. Before, when two parts failed at
  their first feature, the status could say "Extrude 4 failed. 11 features wait for it" while
  twelve rows waited for Extrude 1, which it never named.
- A count that changes is said again only while the status the build wrote still stands.
  The receipt keeps its own words even when they hold the part's sentence. A name with a
  full stop in it ("Boss. Left") is said whole.
- Held by tables that take each round's answers in every order of their kinds, whole and one
  message at a time, and every cut of the histories into takes
  (`app/src/refresh/tests/orders.rs`). There are 20 rounds: one, two and three parts; a
  first solid beside another failing part; a part not shown; a part with two causes; names
  with full stops; a receipt that holds the part's words. The "edges open" round of v0.34.1
  is taken out, because a person cannot reach that state on the window: pressing a row
  closes Edges. The rolled-back round still covers its case.
- "Showing X" names the row whose body is on the screen: the last row of the part that built,
  read from the same history as the body. It no longer names a row that failed. The
  eleventh by-hand session found three cases that are now repaired:
  - "Fillet 1 and Hole 1 failed. Showing Fillet 1" now reads "Showing Box 1".
  - A hinge rolled back with its tool drafted said "Showing Union 1". It now reads "Showing
    Extrude 1".
  - The link redrawn said "Showing Fillet 1". It now reads "Showing Hole 3".
  The order tables hold all three rounds, and every round checks that the row shown is one
  the tree does not mark failed, waiting, suppressed or rolled back.
- Still open, found by the review of this piece and on v0.34.1 too (they go to one piece
  that makes what the status says of failures a function of the document's state after
  every edit, `status1`, decision N-137):
  - *A part that was already failing, and that an edit does not rebuild, is not named
    after that edit.* With Fillet 1 of Part 1 failed, typing Box 2's height gives "Height
    20 mm" and nothing of Part 1; the tree marks "Fillet 1 (failed)". So "every failing
    part is said" holds on opening a file and for the parts an edit rebuilds, not after
    every edit.
  - *"Hole 1 suppressed. Fillet 1 failed and is left out. Every other feature of Part 1
    is built"*, while Hole 1 is suppressed and so is not built.
  - A sentence about a failure can stand after an edit that clears the failure and
    writes no status of its own (seen in a test only; seven edits tried on the window
    each wrote a true status).
  - A Hole's notice ("Hole 1: 4 of 4 holes cut") can follow an unrelated status in some
    orders and not in others.
  - The table of two parts that fail alike cannot see a sentence folded into another: it
    passes with the old folding put back.

**What the status says of failures follows the document after every edit** (status1, decisions N-137, N-139, N-159, N-163 and N-165)

- The status is the last command's own words, then what is wrong with the parts. What is
  wrong is made again from the rows of the tree each time the window takes the workers'
  answers: every part with a row marked failed or waiting is said, in the tree's order, the
  first three by name and the rest counted ("2 more parts have failed features"), and with
  it the notices of its rows that say something is missing or did nothing. The status keeps
  no memory of what a notice was (N-165). One walk of the document (`State::marked_rows`,
  `app/src/combine/tree.rs`) gives both the tree's marks and these sentences
  (`app/src/health.rs`). The five things left open above are repaired:
  - A part that was already failing is said after an edit of another part: with Fillet 1 of
    Part 1 failed, typing Box 2's height gives "Height 20 mm. Fillet 1 failed and is left
    out. Every other feature of Part 1 is built".
  - With a row switched off the sentence says so: "Hole 1 suppressed. Fillet 1 failed and is
    left out. Every other feature of Part 1 that is not suppressed is built". When another
    row of the part waits or is still being checked, the claim is not made.
  - An edit that clears a failure and writes no words of its own leaves no sentence about
    that failure behind: the command's words stand alone.
  - A row's notice is classed where it is made, from its values and never from its words
    (N-165). One that says something is missing or did nothing (a count short of its total,
    with the reason for each hole left out; a repeat's copy left out; a repeat or a
    combination that adds or removes nothing; bodies that do not touch; a cut that leaves
    pieces apart) is part of the health: it is said with its part, for every part, at every
    take, as the tree's row shows it, after every edit while it stands, the first three and
    then a count ("2 more rows have notices"), and it waits while a sketch or a question
    holds the bar, as a failure does. A point of a Hole's sketch moved off the plate gives
    "Point added. Hole 1: 4 of 5 holes cut. ..." and a rename made after it "Renamed to
    Plate. Hole 1: 4 of 5 holes cut. ...". A full count ("4 of 4 cut") is said by the tree's
    row and its panel, and by the bar only in the receipt of the command whose own row it is
    (a Suppress, a field of that row, a selection, the command that made it), in the take
    the tree shows it, while that receipt is still the bar's: "Hole 1 enabled. 4 of 4 holes
    cut". No other receipt is given it.
  - What a designer sees change: after Hole 1 is switched on under two Mirrors the bar says
    "Hole 1 enabled" (Hole 1 itself counts one hole and shows no count), and the Mirrors'
    full counts are on their rows, "Mirror 1 (2 of 2 cut)" and "Mirror 2 (4 of 4 cut)"; the
    bar said "Hole 1 enabled. Mirror 1: 2 of 2 holes cut. Mirror 2: 4 of 4 holes cut". A
    point added to the sketch a Hole reads gives "Hole 1 (M5 counterbore, 5 of 5 cut)" on
    the row, where the bar said "Hole 1: 5 of 5 holes cut". Typing a Chamfer beside a Hole
    of four never says the Hole's count. A row's own command says its full count in its
    receipt: "Hole 1 enabled. 4 of 4 holes cut" on a plate of four, and Hole pressed with a
    sketch of four points selected says "Created Hole 1: at the 4 points of sketch 1. 4 of 4
    holes cut", where it said "Hole 1: 4 of 4 holes cut" after the receipt. A file just opened, a rename made at once, an edit
    made before the last edit's counts arrive, a selection, a Cancel, a sketch's cue and a
    question say no other row's full count (review AI's second read, findings A to D: "Renamed
    to Sketch Z. Mirror 1: 2 of 2 holes cut. Mirror 2: 4 of 4 holes cut" after a quick
    rename, "Mirror 2 suppressed. Mirror 1: 2 of 2 holes cut", counts after "Selected Sketch
    6", "Delete cancelled. Nothing was deleted", "Line: click the corners. Return closes the
    outline" and the questions of Delete and New). On the enclosure the exact checks that run
    on after the tree shows the counts last 67.7 s after Hole 1 is switched on (Cut 4's exact
    display at +33 s, Extrude 6's at +67.7 s); nothing waits for them.
  - Two parts that fail alike are each said in full. The test that checks no sentence is said
    twice now compares within each part's sentence, so it no longer depends on wording.
  - A hidden part is not said to show anything: "Hidden Part 2. Fillet 2 failed. The face of
    Box 2 is 2 mm wide beside this edge. A 3 mm fillet needs 3 mm. Part 2 is hidden" where
    the status said "... Showing Box 2" (review AI, finding 2).
  - While a sketch is open, Delete's question stands or a question to discard unsaved
    changes stands ("This document has unsaved changes. Click New again to discard them"),
    the bar is theirs: no part's health follows a sketch's words or a question, whatever
    answers arrive. The tree marks the rows throughout, and the command that ends the sketch
    or answers the question says the health again, where a document is left to say it of
    (N-159, N-163, an exception to N-137 (ii); before, every part but the one being sketched
    was said after each cue, and a failure arriving after the first New was said after the
    question's words). A failure arriving between the two presses of New still does not
    disarm the second.
- Nothing cuts, searches or replaces a sentence after it is made. What the command's words
  already say of a row (its failure, its count, Delete's "Shift+Delete removes the whole
  part", which is shown only while nothing follows it, and counts as shown only once it has
  been on the bar) is recorded as a value when the words are written. A cancellation said
  earlier in the same input stays beside the next receipt as a value, not by searching the
  receipt for its words.
- A report of a worker (a worker that stopped, a moved centreline) follows the command's
  words until the next command or report. Name notes from a rebuild are part of the
  command's words.
- Held by a table (`app/src/refresh/tests/health_table.rs`) built from three lists: 13
  documents (one part with nothing failing, or failing in its middle, at its first row, at
  its last row; failing beside a suppressed row; rolled back above and below the failure;
  two parts each failing, the designer's `twofail.solid`; two failing alike; three and five
  failing; a failing part beside a part that only waits; two parts with nothing failing), 22
  edits, and the edit alone, undone, or undone and redone. An oracle in the test reads only
  the tree's rows. It checks that each failing part is said or counted, no other part is
  said to fail, each claim is true of the rows, the receipt the table states for the
  command is there once (an empty receipt fails), "Showing X" names an unmarked row whose
  body is on the screen, and a hidden part is said to be hidden, never to show anything.
  The review's four findings, the three cases of N-139 and four cells of counts (a full
  count on its own receipt, a short count after its edit, after a later rename and behind a
  sketch) are cells by name, taken in every order of the answers, and each settles on one
  string; before any answer is taken, a row the status says failed is one the tree marks
  failed. The counts in the status are read against the tree's captions alone: a short one
  said once by its row's name, a full one by no row's name and after its own receipt. N-139's
  three cases are also taken with a long build pending (the gate keeps the final answers of
  every row that counts no holes, as the exact checks stay pending on the window), in twelve
  orders, read at every take, with a rename made meanwhile. Review AI's second read's
  findings A to D are nine cells in twelve orders each, read at every take: an edit at once
  after opening; a rename, a Suppress and a size that fails made before the last edit's
  counts arrive; a selection and a Cancel after the counts, with the long builds pending; a
  sketch's cue, Delete's question and New's question, whose words stand alone. The order
  tables now compare the whole settled status, with nothing stripped. On `main`'s
  status code, 200 of the 317 cells of six of the documents fail, and findings 1, 2 and 3
  and N-139's cases 1 and 2 fail in every order. Finding 4 passes on `main` too, because
  `main` names both alike parts. On `63259ed6` the long-build cells fail (the Mirrors'
  counts unsaid while the tree shows them; "Renamed to Renamed row. Mirror 1: 2 of 2 holes
  cut. Mirror 2: 4 of 4 holes cut" after the rename), and so does the hidden part ("Showing
  Box 1" of a hidden part, in 14 of 14 orders; the round that was to hold it hid the Box
  under the Fillet, which hides nothing). With each piece put back out: the health of every
  part loses finding 1, the true claim loses finding 2, the comparison of notices loses
  N-139's case 2 and the three long-build cells, and the status made again after an edit
  loses findings 1, 2 and 3 before any answer (each in all 11 orders).
- One edit of a 31-row part costs the window's thread 75 walks of the tree's marks and 2
  parts' sentences, over 36 takes of answers. No build and no solve.
- Tests whose expected status changed: deleting the bushing's Fillet says "Removed Fillet 1.
  Cut 1: The cut removes no material", where it said Delete's hint after the receipt (the
  notice is health; the hint is said only while nothing follows); moving a Union's tool from
  60 to 65 mm says "The bodies do not touch" again, once; a pattern's seed row that cuts all
  its holes is not said after the pattern's receipt, one that cuts some is; a suppressed Union beside a
  lost bore reads "that is not suppressed"; a worker's report after a new selection follows
  that selection's words; Rebuild no longer says the timed-out failure it is rebuilding.
  The demo of v0.10 reads "Draft 45 degrees. Extrude 1 failed. This draft closes or
  crosses an outline before the full height. Use a smaller angle or height" where it read
  "Draft 45 degrees. Extrude 1 could not be built: This draft ...". A part whose last row
  failed with nothing built before it is said to show nothing only when the window does
  not keep its last good body.
- Known problems: every part's health follows each receipt, and the status bar is one line:
  with three or more failing parts, or two and rows with notices, the end of the status is off
  the window (review AI, finding 8; the same cut is on `main` when such a file is opened).
  Every failed row is marked in the tree. A bar that shows its whole text is a piece of its
  own, after v0.34.2. A first Extrude whose draft fails shows the straight extrusion of its
  profile at its height, the draft left out (the repair preview, `draft_preview`), and the
  status does not say what is shown (older; `review-ai-parts/lone-draft60.solid`). A
  Revolve's notice and a sketch drag's are said once, as a report of that edit; they are
  not health.

**What the relations make one is stored as one** (`exact2a`; decisions N-117, N-119, N-132)

- Points that a Coincident ties together are now stored with the same numbers, and so are circles
  that an Equal ties together. A typed diameter is stored as typed. Where a sketch's origin, a Fix
  or a held edge of the part are tied to one place, that place takes the numbers of the first of
  them, in that order. The pose is then solved on to the floor of the arithmetic. A body built
  from such a sketch no longer has two places a hair apart where it should have one: the
  pillows' split edges are whole (74 edges where there were 76), and seven volumes in the table
  move in the sixth decimal.
- Opening a file settles its sketches the same way. No number moves by as much as 0.000001 mm,
  and a file whose pose already met its tolerance opens unmarked, with no note. Fixed points tied
  together but farther apart than the tolerance are refused in the words v0.34 uses.
- The settle runs only for a pose that is kept: an edit that is taken, the end of a drag,
  opening, and the pose that follows the part. A drag's moves, an inspection, a trial and a
  refused edit do the solver work they did in v0.34. That is counted, never timed, on the
  channel, the bracket, the bushing and a trimmed cell (`settle_cost`, beside a counted build
  of v0.34.1's `main`). A settle that cannot reach the floor stops once a round of 10 iterations
  no longer halves what is left.
- Held by `one_pose`, `fixed_places`, `opening_quietly`, `settle_cost`, trim2's tables, and the
  record of how v0.34.1 opens every tracked file (`opens_as_main`, with each movement listed).
  Of the 288 cells that trim2 records, the 12 whose save moves a number (by at most 9.04e-10 mm)
  are held to their own text, and the other 276 keep their byte check.
- Known problem, kept as a named fault in `fully_fixed_edits`: on the channel, Angle 5 set 10%
  lower is refused with a sentence that also names "Length 7 = 3 mm", which plays no part in the
  conflict. v0.34 names only Angle 1, Angle 5 and the Parallel. The test fails when the
  sentence goes back to v0.34's, so the list gets emptied rather than forgotten.

**Closing a chain in a heavy sketch solves its edit once less** (`solver1`; decisions N-153, N-156)

- A chain's close asks, for each direction it is not sure of, whether the sketch has one freedom
  fewer with it (sketch9). Each question was the whole edit solved on a copy, and the edit was
  then solved once more with the same relations (a third time for a close that asks one
  direction). The edit now takes the copy that already holds what it stores, in the same order,
  from the same document. The file is the same byte for byte, and so are the receipt and the
  relations. A copy that is not of the document as it now stands is refused and the edit is
  solved again; only the last copy kept and the one being asked are held, not one per question.
- Review AF's close in the channel's second sketch (20 segments clicked square, then Return):
  three whole edits are now two. On the hidden window, by review AF's probe, three runs each (review
  Z): 41.56, 41.87 and 41.27 s of process CPU from the Return to the answer on `main`, 27.97,
  29.13 and 29.06 s now; 25.2, 24.7 and 24.6 s on the clock on `main`, 16.1, 16.2 and 16.2 s now.
  A test on the sketch worker's path alone measures 20.4 s of CPU on `main` and 13.6 s now. A chain whose every corner snaps to what is there
  asks every segment: n + 2 whole edits for n segments are now n + 1.
- Held by counts in `trial_tests` of the reviewer's close, the designer's profile (now three
  edits, the third the trade of `close1`, whose copy is taken) and a chain of 4 and 20 segments
  that snaps at every corner, and in the model by `take_sketch_edit` (a stale copy, a copy cut
  before an Undo and its Redo, and another document's, each refused with nothing changed). In
  tests, every close that takes a copy also makes the edit again and compares the file, or, where
  a count test runs it, compares the two paths' files itself.
- Known problem: the close is still two whole edits of the sketch, 28.7 s of process CPU and
  16 s on the clock on the hidden window. By the engineer's probe, most of each edit is a first
  attempt that holds every old point and fails (about 5.4 s of the 6.8 s the test measures for
  one edit); the attempt that is then taken costs 0.05 s. That is the solver's next piece. Asking one solved copy each question in place of
  a solve per question (N-156, point 2) is not built.

**A side drawn square stays square after a length is changed** (`close1`; decision N-157,
rulings 1 and 1b; the twelfth by-hand session's finding 1)

- The designer typed the changelog's own stepped shaft (10, 30, 5, 40, 3, 25, 12, Return). It
  read "fully constrained", and changing Length 1 from 10 to 12 tilted the line on the axis to
  (95, 2): the Revolve was 64884.36 mm3 where the shaft meant is pi x 20780 = 65282.30 (the
  by-hand report and the brief wrote 65281.42, a slip in the product), a cone-shaped hole
  that only a section shows. The L bracket's back slanted the same way at its first edit. The
  cause was sketch9's rule: a direction is added only if it takes a freedom, and in a chain
  typed by lengths the closing side is always held by the lengths before it.
- At the close a direction now outranks a typed length (N-157, N-168, N-181). Where the closing
  side's Horizontal or Vertical would be left out because the lengths hold it, one typed length
  gives way in its place, if the sketch then has the same freedom (one more trial): of the
  typed lengths whose sides run across the closing axis by at least as much as they run along
  it (a side at 45 degrees is kept; a wall leaning a few degrees off the closing axis, or a
  side along it, is not), those that run back (against the first of them), the longest, the
  later of two equal. The short ones are a thickness or a step. The cue and the commit ask one
  function for it. The receipt names it by its line: the shaft reads "Outline added: 4
  horizontal, 4 vertical, 6 length dimension, 1 coincident with the origin. The length of Line
  7, 12 mm, follows from the close and was not added"; Length 1 from 10 to 12 then makes the
  last step 14 and the Revolve pi x 20780 = 65282.30 mm3. The L gives way its inside length,
  as the designer said it should: "... The length of Line 3, 52 mm, follows from the close and
  was not added", and 60 to 70 keeps the back vertical and the upright 8: 10 x (70 x 8 + 8 x
  32) = 8160 mm3 (before review Z's sixth read, the 8 gave way and the top went to 18,
  11360). A typed rectangle gives way its second 20, a U its inside width. Where nothing runs
  back, or the trade does not hold, the closing side is left as before and the receipt says
  what is known to hold it (N-164): "The closing side follows from the lengths" where the chain
  has only lengths and directions; "The closing side is already held, its last corner tied to
  Line 1, and was given no direction" where its last corner is on a line or an axis; otherwise
  only that it is already held.
- A close within 2 degrees of an axis is answered by one function for the cue, the click and
  Return (N-168, N-169, N-170, N-172, N-177), in every tool that closes a chain on its first corner (the
  Line, by a click, by Return or by a typed length that lands there, and the Path, by its click
  on the first corner, where that click closes the path; the Path's Return keeps the path open),
  whatever the number of sides, an arc among them or not.
  A close hands the solver nothing it has not been told the size of (N-177), under (b), (c) and
  (d) below; (a) is the exception, a known problem below (AK-3). In this order,
  with the last corner's distance from the closing axis through the first corner: (a) within
  the model's smallest length, 0.000001 mm, the close is square already; (b) where the last
  corner can be moved alone onto the closing axis, to a place found without a solve, no
  further than a click squared at the band's edge would move it (the closing side's length x
  tan 2 degrees, 1.4 mm on 40), it is moved, however little, so that the solver has nothing to
  move, the last corner tied to nothing: along the side before it, where that is a clicked line
  (no typed length), not parallel to the closing axis, keeping its direction and a length; or,
  only where the distance reads as nothing at the digits the cue and the receipt use (0.000
  mm), swung about the corner before it where the side before has a typed length and no held
  direction (not squared, no typed angle), to the nearer place on the axis at that length;
  (c) otherwise the close is square already only where the last corner is tied to nothing, the
  chain is typed in full (every side before the closing one with its typed length and a held
  direction, squared or a typed angle), a length gives way by ruling 1's pick, and what that
  length then moves a corner by, the distance times its side's length over its run across the
  axis (at most 1.414 times the distance, as the side runs across at 45 degrees or more), reads
  as nothing (N-181): the one freedom the close leaves is that length, on a side that runs
  back; (d) otherwise it is not squared. No decision of the band reads an angle (an angle that
  reads 0.000 degrees on a metre is 0.008 mm). Square already, the direction is kept and
  ruling 1 answers: where typed lengths hold the side, the long one running back gives way,
  named with the value typed, and no corner moves by more than reads as nothing (less than
  0.0005 mm) but the last corner under (b), whose move is said; that holds where (b), (c) or
  (d) answers, and (a) is the exception (AK-3, below).
  No sentence says
  a difference that reads as nothing: a move that reads 0 mm is made and not said, and the cue
  then says only the axis. Review AF's (-70,-30), (-40,-30), (-40,10), (-71,10) closed on
  the first corner is saved with the last corner at (-70, 10) and every other where it was
  clicked (before, the first and the last both went to x = -70.5), and from the origin, (30,0),
  (30,40), (-1,40) puts the last corner at (0, 40). The closing click's cue says it: "Segment
  40 mm, vertical, 4 corners. A click here closes the outline and moves the last corner 1 mm
  to (-70, 10)", and a close by Return says it in its receipt: "... The last corner moved 1 mm
  to (-70, 10) so that the closing side is vertical". Review AK's AK-1, on the hidden window
  (its own script): from the origin, 30 typed to the right, 40 up, 30.15 typed with the pointer
  at (0, 37), and the pointer on the first corner, read "Segment 37 mm, vertical, 4 corners. A
  click here closes the outline" on `b5d4f334`'s build, said nothing more by Return, and saved
  the last corner at (0, 36.996252), 0.004 mm from where it was drawn (in the harness, with Alt
  held at 0.05 degrees, 0.129 mm): (c) had called it square already and the solver swung it. It now reads "Segment 36.996 mm,
  vertical, 4 corners. A click here closes the outline and moves the last corner 0.004 mm to
  (0, 36.996)", Return reads "Outline added: 1 horizontal, 2 vertical, 3 length dimension, 1
  coincident with the origin. The last corner moved 0.004 mm to (0, 36.996) so that the closing
  side is vertical" (the click the same without the sentence), and the file holds (0,
  36.996252) and the typed 30.15; Length 1 from 30 to 32 is then refused, by Return and by a
  click: "Refused: the constraints cannot all hold. Conflicts with Vertical: Line 2, Vertical:
  Line 4, Length 1 = 32 mm, Length 3 = 30.15 mm". With Alt at 0.05 degrees the cue reads
  "Segment 39.845 mm, vertical" and Return "... The last corner moved 0.129 mm to (0, 39.845)
  so that the closing side is vertical". Where the circle of the typed length does not reach
  the axis (29.9996 with Alt), or the swing is beyond the bound (a closing side of 2 mm, a
  swing of 0.152 mm), the close is not squared and said. Review AK's AK-2, on the hidden
  window (its own scripts): from the origin, `30 0`, `40 93` (a wall leaning in 3 degrees),
  `27.907 180`, closed by Return, read "Segment 39.945 mm, vertical, 4 corners" and "... The
  length of Line 2, 40 mm, follows from the close and was not added" on `89561224`'s code: the
  wall gave way, the two upper corners were saved at (27.907, 39.936819) and (0, 39.936819),
  0.0084 mm from where they were drawn, and Length 1 from 30 to 32 then saved (32, 0) (27.907,
  78.099092) (0, 78.099092), a part 78 mm high; from a free start every corner moved 0.0042 mm,
  the first too, unsaid. It now reads, by Return and by a click, "Outline added: 2 horizontal, 1
  vertical, 2 length dimension, 1 angle dimension, 1 coincident with the origin. The length of
  Line 3, 27.907 mm, follows from the close and was not added", saves (0, 0) (30, 0)
  (27.906562, 39.945181) (0, 39.945181), the last corner 0.0004 mm from where it was drawn, and
  Length 1 at 32 saves (32, 0) (29.906562, 39.945181) (0, 39.945181), fully constrained; from a
  free start (-70, -30), by Return, three corners are saved 0.0001 mm from where they were drawn
  (0.000110) and the last 0.0003 mm (0.000329: drawn at (-70.000438, 9.945181), saved at
  (-70.00011, 9.945181)). A triangle `30 0`,
  `573.2273 93` has no length that can give way and is not squared: "Segment 572.442 mm, less
  than 0.001 mm off vertical, 3 corners", "... The closing side is less than 0.001 mm off
  vertical and was not squared". `30 0`, `39.1617 140`, its side 50 degrees off the axis, 0.0004
  mm off: the 39.1617 would move the corner 0.0005 mm, so it is not squared ("Segment 25.173 mm
  at -90.001 degrees", "0.001 degrees off vertical"); with `39.1618` (0.0003 off) Line 2 gives
  way.
- In every other case the close is not squared: no corner moves, the closing side gets no
  direction, its cue says its angle, and a close by Return says "... The closing side is 1.432
  degrees off vertical and was not squared". Review Z's chains: 31 typed to the left from
  (-40, 10) and a click on (-70, -30) read "Segment 40.012 mm, vertical ... A click here closes
  the outline" and saved every corner moved, the first by 0.75 mm; it now reads "Segment
  40.012 mm at -88.568 degrees, 4 corners. A click here closes the outline" and saves (-70,
  -30) (-40, -30) (-40, 10) (-71, 10). The side before parallel to the closing axis, (-70, -30)
  (-40, -30) (-69, -20) (-69, 10), saved the first corner at -69.333; it now saves the corners
  as clicked, with the cue "Segment 40.012 mm at -91.432 degrees". (0, 0) (30, 0) (2, 20) (1,
  40) moved the last corner 20 mm to (0, 60) and said so; it is now left as clicked, at -91.432
  degrees. A typed length is the designer's word: an inference does not change it, and where
  the close swings the last corner to keep it ((b) above), the cue and the receipt say so
  wherever the move reads as more than nothing. Where the last corner is tied to something,
  or the side before it is an arc (one arc and its closing side, a D, included), or a side of
  the chain was clicked, the close is not squared either (unless (a) or (b) answers), by a
  click and by Return alike; a hair that reads as nothing included (N-177: N-172 called that
  square already). Typed 20, 10 and 20.0001 back is square already (typed in full), and with
  the 10 clicked it reads "Segment 10 mm at -89.999 degrees, 4 corners" and by Return "...
  The closing side is 0.001 degrees off vertical and was not squared". Review Z's seventh read: the D, (-70, -30), an arc to (-69, 10)
  through (-64, -10), and Return, read "Outline added: 1 vertical" and moved the first corner
  0.59 mm; it now reads "Added closed outline. The closing side is 1.432 degrees off vertical
  and was not squared" and saves (-70, -30) and (-69, 10), as its click does (cue "Segment
  40.012 mm at -91.432 degrees, 2 corners. A click here closes the outline"). The Path tool's
  (-70, -30) (-40, -30) (-40, 10) (-71, 10) and a click on the first corner said "Segment 40
  mm, vertical, 4 corners" and saved the first and the last corner at x = -70.5; it now says
  "... A click here closes the path and moves the last corner 1 mm to (-70, 10)", reads "Path
  added: 2 horizontal, 2 vertical" and saves the last corner at (-70, 10), every other as
  clicked. Typed 20, 10 and 20.00001 back read "The closing side is 0 degrees off vertical and
  was not squared" (by a click, "at -90 degrees"), held no Vertical, and Length 1 at 22 tilted
  the side 11.3 degrees; by Return and by a click (cue "Segment 10 mm, vertical, 4 corners. A
  click here closes the outline") it now reads "Outline added: 2 horizontal, 2 vertical, 2
  length dimension, 1 coincident with the origin. The length of Line 3, 20.00001 mm, follows
  from the close and was not added", saves (0, 0) (20, 0) (20, 10) (0, 10), and Length 1 at 22
  saves (0, 0) (22, 0) (22, 10) (0, 10); 20.0001 the same ("Line 3, 20.0001 mm"). 20.001 is
  outside the band: "... 2 horizontal, 1 vertical, 3 length dimension, 1 coincident with the
  origin. The closing side is 0.006 degrees off vertical and was not squared", saved at (-0.001,
  10), and at 22 at (1.999, 10), as typed. "1 degree" is said so.
- The words of a close left unsquared (N-172) never read as nothing and never read as the
  axis: Return's receipt gives the angle off the axis where it reads as more than nothing, and
  otherwise the last corner's distance from the axis where that reads as more than nothing,
  and otherwise "less than 0.001 mm off vertical" (N-177); the cue gives the side's angle,
  except where that angle reads as an axis's (0, 90, -90, 180, -180), where it gives the
  distance, or "less than 0.001 mm". One function makes both. A last corner tied to a fixed
  line 0.0003 mm off over 1000 mm, from a free start, reads "Segment 1000 mm, less than 0.001
  mm off vertical, 4 corners" and by Return "Outline added: 2 horizontal, 1 vertical, 1
  coincident. The closing side is less than 0.001 mm off vertical and was not squared"; a
  closing side of 0.5 mm held 0.0004 mm off by a fixed point read "vertical" and now reads "at
  -89.954 degrees" and "0.046 degrees off vertical". Typed 1000, 500 and 1000.001 back is left unsquared as 20, 10 and 20.001
  is (before, its angle, 0.0001 degrees, read 0 and it was taken as square): on the hidden
  window, typed "1000 0", "500 90" and "1000.001 180", the cue on the first corner reads
  "Segment 500 mm, 0.001 mm off vertical, 4 corners. A click here closes the outline", Return
  reads "Outline added: 2 horizontal, 1 vertical, 3 length dimension, 1 coincident with the
  origin. The closing side is 0.001 mm off vertical and was not squared", and the last corner is
  saved at (-0.001, 500), as typed (20, 10 and 20.001 read "Segment 10 mm at -89.994 degrees"
  and "... 0.006 degrees off vertical and was not squared", as before). Review
  Z's eighth read: (-70, -30) (-40, -30) (-40, 970) and a last corner on a fixed line 0.008 mm
  off, at (-70.008, 970), read "Segment 1000 mm, vertical" and saved the first corner moved
  0.008 mm with nothing said; from the origin the cue said "vertical" and the file held no
  Vertical. Both now read "Segment 1000 mm, 0.008 mm off vertical, 4 corners. A click here
  closes the outline", save every corner as drawn with no direction on the closing side, and by
  Return say "... The closing side is 0.008 mm off vertical and was not squared"; the same 0.008
  mm on 40 mm is said "at -89.989 degrees" and "0.011 degrees off vertical". On the hidden
  window, on a sketch holding a fixed line at x = -70.001: (-70, -60) (-40, -60) (-50, 50) and a
  click on the line at (-70.001, 60) read "Segment 120 mm, 0.001 mm off vertical, 4 corners. A
  click here closes the outline"; a click there or Return ("Outline added: 1 horizontal, 1
  coincident. The closing side is 0.001 mm off vertical and was not squared") saves every
  corner as clicked, with no Vertical. The Path tool with
  two corners said "A click here closes the path" over a click that answered "A path needs at
  least three different corners"; the cue and the click now ask one test, the engine's own for
  the outline the click makes: two corners read "Segment 30 mm, horizontal, 2 corners", as
  before `close1` (`3f7afaa3`), the click says "A path needs at least three different corners"
  and the path goes on; an arc and two corners close a D ("Segment 40.012 mm at -91.432
  degrees, 2 corners. A click here closes the path"), answered by the same rule as the Line's.
- The limit N-172 accepted is withdrawn (N-177): a last corner tied to a fixed line that
  slants to the closing axis, from the origin, a hair off that reads as nothing, was square
  already and the solver slid it along its line, unsaid (0.0004 mm off: 0.001 mm at 30
  degrees, 0.005 mm at 5); a typed side at a slant (AK-1) and a fixed circle did the same. A
  tied last corner a hair off is now left unsquared and said, and no corner moves: the line at
  30 and at 5 degrees, 0.0004 mm off over 40, reads "Segment 40 mm at -89.999 degrees, 4
  corners" and by Return "Outline added: 2 horizontal, 1 vertical, 1 coincident, 1 coincident
  with the origin. The closing side is 0.001 degrees off vertical and was not squared", every
  corner saved where it was drawn; a fixed circle crossing the axis at 30 degrees the same.
- The Path's refusals of a click on its first corner are said in the engine's words, without
  "Outline 1: ", as the Line's always were (the click asks the engine's test before the add,
  N-173): "A path needs at least three different corners", "The outline encloses no usable
  area", "The outline crosses itself", "Two sides of the outline overlap."; the path goes on.
- Held by a table of 236 cells on the saved file: the shaft, the L, a U, a staircase of 20 and a
  chain with a typed angle, by the close (Return, a click on the first corner, a typed length
  that lands on it), by the closing side's axis (as drawn and turned a quarter), as closed and
  with each kept length changed by 2 mm: every corner where the hand puts it, fully
  constrained, and the Revolve's and the Extrude's built volume the hand figure. With the
  trade's length picked as before (the last one not parallel), it gives 42 failure lines, all
  of the L and the U (the length named, the corners after an edit), and the L's 8160 fails. A table of 188 clicked
  closes, by the tool (each tool that closes a chain on its first corner, read from the code
  and checked against what each tool's click makes: the Line, and the Path by its click on
  the first corner where that click closes the path), by
  the side before the last corner (clicked square; clicked at 45, 20, 10 and 3 degrees to the
  closing axis; a 0.5 mm one at 45 that the move would pass; typed, the Line only; parallel; an
  arc; one arc alone, a D; the corner tied; square already within 0.000001 mm; a clicked
  square side whose last corner is 0.0003 mm and 0.001 mm off the axis, on a closing side of 40
  and of 100) by the close (a click, and Return where it closes) by the axis by the start
  (free, the origin): the saved corners the cue's, every corner but the last where it was, the
  closing side's direction the one the cue named, and Return's sentence. Each condition out
  fails cells of it: typed 8, a line 8, tied 8, keeps its direction and a length 8, the bound
  24 (counted at N-168); the D's close let past the
  one answer 4 (the D by Return); a move that reads 0 mm said 8, or left to the solver 20.
  Not parallel fails none, as the bound and the kept direction each hold that case too. 18
  cells through the window's click (review AF's two cases; review Z's typed, typed from the
  origin, parallel and 3-degree chains; the Path tool's AF chain; a last corner 0.001 mm and
  0.0003 mm off over 100; as drawn and turned) hold the cue's words, its drawing and the saved
  file: typed out fails 4, the bound out 2, the Path's close outside the one answer 2 (and the
  table of 188 stops at its first Path cell), the Path off the list 2 (and the table stops at
  its check of the list), a move of 0 mm said 2, or not made 2. Twelve cells of the band's edge
  (typed 20, 10 and 20.00001, 20.0001 and 20.001 back, and 1000, 500 and 1000.001; the shaft
  with 12.0001 and 12.001; by Return and by a click; as closed and with the first length +2, by
  the saved file, the cue word for word; at N-170, on its ten, the band out failed 6 and the
  band by the angle alone 2). N-172 adds: one check over every cell of the 236, the 188 and the
  twelve, from the saved file (every corner where it was drawn to what reads as nothing, but the
  last corner where the act said it moved and a corner after a typed length the receipt names;
  wherever the cue named an axis, the saved closing side on it and its direction held or the
  receipt saying it is already held; no "0 mm" or "0 degrees" in a cue or a receipt); review Z's
  probe of a held last corner a hair off, as 182 cells (0.0003 and 0.008 mm on 40 and 1000 mm,
  and 0.0004 on 1000, 0.00087 and 0.00088 on 100; held by a fixed line, a fixed point, a D, an
  arc as the last side, the Horizontal axis with the start free, a parallel side placed free
  (whose close retraces it: no close is promised, and the click and Return say why), and moved
  alone after a clicked square side; from a free start and the origin; by a click and by Return;
  the corners, the direction, the cue word for word and the receipt whole); its probe of the
  rounding edge, 96024 closes where the band and the words must agree; four cells of review Z's
  F1 and F1b through the window's handler; the Path's two corners, an arc and two, and three;
  and the limit's cell. Each out, by the failure lines: the rule back as at N-170 (the angle
  that reads 0 as square) fails 164 of the 182, 8 of the twelve, 10 of the window's four cells'
  and 41484 of the 96024; the cue's distance words out fails 36, 2, 4 and 41490; the cue's
  promise back to two corners for the Path fails the Path's cell and 28 of the 182 (the
  retracing close promised); counted on N-172's tree. N-177 adds 50 cells (AK-1's rows: 30.15
  toward (0, 37), sides typed at 2.5, 3, 30 and 45 degrees a hair either side of the axis,
  toward (0, 30), with Alt at 0.5 and 0.05 degrees, the circle short of the axis, the swing
  beyond the bound, the 40 clicked, both clicked; a side before typed with its angle; 20, 10,
  20.0001 typed in full beside the 10 clicked; a fixed point, a fixed circle and a 0.5 mm side
  held a hair off; (a) alone, from a free start and the origin; by a click and by Return: the
  corners, the direction, the cue and the receipt word for word, the one check), the withdrawn
  limit's four cells, and the Path's and the Line's refusals; the 182 and the 96024 now ask (c)
  and (d). Each out, on N-177's tree: (a) fails 4 of the 50 (12 lines) and an older test's last
  corner tied on the axis from the origin; (b)'s swing 28 of the 50 (112 lines); (c)'s "typed in full" 6
  of the 50 (26 lines) and 24 of the 182 (96 lines); (d)'s "less than" 54 of the 182 (162
  lines) and 30528 of the 96024; a typed angle as a held direction 4 of the 50 (10 lines).
  N-181 adds 56 cells (review AK's second read, every row: the wall at 93 degrees with 27.907,
  27.9066 and 27.91 back, at 100, 91 and 87 degrees, the wide one, two triangles, the rectangle
  with 20.0004; a side at 45 degrees and one at 44.999; 50 degrees with 0.0004 and 0.0003 off;
  from the origin and a free start, by a click and by Return, with the edit after, Length 1 two
  longer, every corner by hand) and a table of the pick alone; the one check now has no
  exception for a corner that follows a named length, and holds the cue's pick and the trade's
  to one answer. No older cell changes its pick (a probe over the 302 sketch tests compared
  the old pick with the new at every ask: no difference), and none fails the tightened check.
  Each out: the pick back as before fails 16 of the 56 cells and the pick's table; the measure
  out 4 of the 56; both out (AK-2 put back) 28 of the 56, with 34 lines of the one check ("...
  and nothing says so") and the pick's table; the cue's pick back as before while the trade's
  is new 16 of the 56, 8 lines of them the cue's and the trade's picks parting.
- Changed receipts: the typed square chain of sketch9's 15 ("2 horizontal, 1 vertical, 3 length
  dimension" is now "2 horizontal, 2 vertical, 2 length dimension. The length of Line 3, 20 mm,
  follows from the close and was not added", Line 4 where a line was drawn before; 9 cells),
  and the designer's stepped profile (two named cells and the count test), as above.
- On the hidden window, by the designer's own steps on Sketch Front (one script, both builds;
  the volumes by an exact build of each saved file): the shaft on `main` (9e8ca03a) reads "3
  horizontal, 4 vertical, 7 length dimension", and Length 1 = 12 leaves the last corner at
  (95, 2) and 64884.36 mm3; on this branch it reads the receipt above, and Length 1 = 12 leaves
  every corner square and 65282.30 mm3. The L on `main` reads "3 horizontal, 2 vertical, 5
  length dimension", and 60 to 70 puts the back from (0, 0) to (10, 40), 9360 mm3; here "3
  horizontal, 3 vertical, 4 length dimension, 1 coincident with the origin. The length of Line
  3, 52 mm, follows from the close and was not added", and 60 to 70 saves (0, 0) (70, 0) (70,
  8) (8, 8) (8, 40) (0, 40): 8160 mm3.
- The cost: a typed close whose closing side its lengths hold is one whole edit more (the
  trade's trial, whose copy the edit takes: 3 where `solver1` left 2). On the hidden window, by
  review Z (review AF's chain of 20 in the channel's Sketch 2, typed): 17.6 to 17.8 s on the
  clock from Return to the answer, `main`'s 17.7 before `solver1`, against 11.7 to 12.3 s with
  the trade out. Review AF's clicked close in the channel asks no trade and stays at 2 edits
  (10.5 to 11.0 s).
- `take_sketch_edit` (review Z's small finding on `solver1`) now refuses, changing nothing, a
  copy on which another row or another sketch's ids changed, or that holds more than one step.
  An edit on a sketch's displayed pose that changes more than its sketch is said and not made.
- Known problems:
  - AK-3, review AK's third read: a close whose last corner is within the model's smallest
    length (0.000001 mm) of the closing axis is called square already ((a)) whatever holds that
    corner, and where the last side runs almost along the axis the solver moves corners by
    what reads, and nothing says so. The steps: Sketch Front, Line; click (80, -30); with the
    pointer to the right type 35 and Return; with the pointer above, 42.135 and Return; with
    the pointer to the left, 5 and Return, which puts the corner at (110, 12.135). Hold Alt
    with the pointer far to the left on the pixel row nearest that corner's height (the cue
    reads "Segment 216.383 mm at 179.994 degrees"), type 30 and Return with Alt held. Put the
    pointer on the first corner: the cue reads "Segment 42.138 mm, vertical, 5 corners. A
    click here closes the outline". Return, or a click there, reads "Outline added: 2
    horizontal, 2 vertical, 4 length dimension" and saves (80, -29.999428) (115, -29.999428)
    (115, 12.135572) (110, 12.135572) (80, 12.135908): the last corner, drawn at (80,
    12.138196), is saved 0.0023 mm from there (0.002288), the four others 0.0006 mm from where
    they were drawn (0.000572), and the closing side the cue called 42.138 mm is 42.135. (On
    the hidden window, by review AK's two scripts, on this branch's binary; the drawn corners
    by the same steps kept as an open path by Escape.) It needs Alt (without it the same
    pointer reads "Segment 216 mm, horizontal, 4 corners") and a pointer within a fraction of a
    pixel of the corner's height: a 30 mm side closes within the smallest length when it is
    drawn within 0.00026 radians of square, which for a pointer 712 pixels away is 0.18 of a
    pixel. The next release keeps a closing side's direction only where the solve moved
    nothing that reads.

**Known problems of the release as a whole** (beside those each piece above lists; v0.34.1's
stand unless a piece above says it repaired one)

- **Built and read, and not in this release** (the box closed; each leads v0.34.3):
  - *A sketch calls an edge of the part "gone" that is on the screen* (v0.34.1's first known
    problem, the tenth by-hand session's worst finding) stands as v0.34.1 lists it. The
    twelfth by-hand session met it on a plain change of a dimension as well: on a bracket,
    Length 1 of the first sketch from 50 to 60 fails a sketch and a Fillet with "Extrude 1
    edge (Line 4 / Line 5) is gone" while the corner is on the screen; back to 50, or three
    Undos, builds everything again. And where a hole is deleted, or a feature that cut an edge is
    moved away, a Fillet or a Chamfer on that edge takes the edge as it now stands and says
    nothing (decision N-158). The repair (`refgone`, then `refgone2`) says so in the row and in
    the Edges panel: on its branch the reviewer's part goes from 25 mm to 65 mm of fillet
    with the words "65 mm now". Not measured on this build.
  - *A close within a millionth of a millimetre of square, on a last side typed with Alt*,
    moves corners by thousandths of a millimetre without a word: the last known problem of
    the piece above (`close1`). The repair keeps a closing side's direction only where the
    solve moved nothing that reads (`close2`, decision N-182); it was started and is not
    built.
  - *The small repairs of the tenth and twelfth by-hand sessions* (`smalls1`), read twice
    and not clean on one finding (decision N-178). So, as before: a finished sketch that is
    healthy reads "Press Use Pick, then click the new flat face" with a Use Pick button;
    the Corners field of a picked outline can show a number with all its digits
    ("60,0.000000000000000024000478382742...").
  - *A curve deleted and drawn again is a new curve* to everything that named the old one
    (`redraw1`, decision N-155): not started.
- **From the twelfth by-hand session** (2026-12-06, on the build before this release's
  last sketch pieces; none of these is repaired by a piece above):
  - No Midpoint is inferred while drawing: a centreline's end clicked on the middle of a
    side is told "The point goes on Line 4, at (0, 30)" and gets a Point on; the Midpoint
    is added by hand after.
  - A sketch point cannot be made Coincident with an edge of the part ("No sketch curve or
    point here"), though the Line tool snaps to the same edge.
  - A drag in the Line tool orbits the view ("Orbited view"), where SolidWorks draws a
    line.
  - Arc pressed in the middle of a chain reads "Arc: click the end", with no preview and no
    word of tangency until the end is clicked; the arc is then made tangent by itself.
  - "1e6" typed as a size makes a segment 1 km long without a question.
  - A radius typed on an arc that is free along an axis can throw the arc far (64.6 mm on
    the designer's link) without a word.
  - "... moved N mm to make room for X. Fix it to hold it." is said in fully constrained
    sketches where the move is what the sketch's own relations ask for.
  - While a heavy sketch's close is being solved ("Solving sketch") it cannot be
    cancelled; a row pressed meanwhile is held and done afterwards, and the chain's own
    receipt is then not shown (seen before `solver1`; not tried again on this build).
- **Undo steps through a visit to a sketch one sketch edit at a time**; there is no one
  Undo for the whole visit.
- **Not made by hand on the window for this release:** a Mirror, a Circular Pattern, the
  Hole wizard's Hole and a radial Hole after `status1` (the path they share with a Linear
  Pattern and a Hole at points, which were made, was read); a pattern whose count is said
  while its exact body is still being built.
- **The tagged build was first used by hand three days after its tag** (the thirteenth
  by-hand session, 2026-12-11). What it found, what it corrects in this entry, and the
  grade follow.

**The thirteenth by-hand session, on the tagged build (2026-12-11, 34 minutes)**

A designer who had not seen the code built a stepped shaft (revolved, chamfered, a radial
hole repeated along it), a flange (counterbored holes from the Hole wizard, repeated round
it, filleted) and a link plate (lines and arcs, a cut on its face, mirrored), changed each
at two lengths, suppressed and deleted features, saved, quit and reopened. About 30
volumes were each the designer's hand figure to every digit shown; every file reopened and
saved again was the same byte for byte; nothing was lost, nothing crashed, nothing hung.
Every sentence of `close1` it tried held word for word (the rectangle by Return and by
click, the L both ways and changed to 8160, the shaft at 65282.295, the side a degree out
moved 1 mm and said, the hair left and said); AK-3 is as listed and is met only by trying
for it. Of the twelfth session's findings, 1, 2, 3 and 7 are repaired. The Mirror, the
Circular Pattern, the Hole wizard's Hole and the radial Hole, listed above as not made by
hand, were made and are right.

Corrections to this entry: what the session found false or short in it.

- **"The arc is then made tangent by itself" (the list above) is false on this build.** Arc
  pressed in a Line chain asks for a point on the arc and makes an arc through three
  points; no Tangent is added. A link's outline needs three Tangents and a radius by hand.
- **`sketch9`'s "the Coincident tool's second click where two points lie at one place takes
  the one not yet picked" does not hold for an end typed onto another point** (a length
  and an angle that land on it): the second click says "No outline selected", and the two
  ends cannot be joined.
- **"With three or more failing parts, or two and rows with notices, the end of the status
  is off the window" says too little.** One row's notice (a Linear Pattern of six with two
  copies off the part) already runs off the bar, and that row's notice in its panel is cut
  after two lines; two failing parts with no notice run off too.

New from the session, not repaired:

- **A Mirror or a Pattern whose seed is suppressed does nothing and says nothing.** Its row
  stays unmarked and no notice is said; the part loses the copies (the link: 21323.893,
  both holes gone). SolidWorks suppresses such a feature with its seed.
- A fillet that runs round a tangent chain and fails says "The face of Extrude 1 is 5 mm
  wide beside this edge" of the edge that was picked, which has 11 mm beside it: the narrow
  face is beside the far edge of the chain. The panel says "1 edge".
- Small: "Hole 1 repeated 2 times" beside a count of 3 (and "5 times" for 6); an angle
  typed 91 shows as "Angle 1 = 89°"; a dimension's number does not follow its line's
  ("Length 3 = 32 mm" beside "The length of Line 3, 52 mm ... was not added"); a circle's
  receipt leaves out the diameter it holds; Delete on Plane 1 says "That is all of Part 1,
  and what other parts build on it" when no other part builds on it; Mirror wants its
  plane selected first (Shift on the plane's row).
- Not tried by the session: the release check's figures, Midpoint, Coincident with a model
  edge, a drag in the Line tool, a radius on a free arc, "Fix it", "Solving sketch", the
  Corners digits, a curve redrawn, the draft's preview; the sketch's Mirror, Trim, Shell,
  Sweep and Loft.

Found on 2026-12-11 after the grade below was given, by the independent review of the next
release's repair of the close (`close2`, decision N-191). It is not in this entry's known
problems, and four reads of `close1` did not find it:

- **A typed length is dropped at a close under a false sentence.** In a sketch on Front,
  Line from (80, -30): type 35 to the right, 42.135 up and 5 to the left; hold Alt, point
  one to four pixels above the row on which the next side would lie level (in the
  review's window (300, 409) or (300, 406), the row being 410), type 30, and close with
  Return. The receipt says "The length of Line 4, 30 mm, follows from the close and was
  not added". It does not follow: the sketch then has three degrees of freedom (two with
  the pointer exactly on the row, where the length is kept), and with Length 2 set to 50
  Line 4 measures 30.257 mm and leans 7.5 degrees. The reviewer's and the engineer's
  replays on this build agree on these figures. The grade stands as it was given; this
  is counted against the next release if it is not repaired there.

**Architect's grade, given on 2026-12-11 at 15:34 on this release: 81 of 100** (90
passes; decision N-046). The grades before it: 75 on v0.34.1, 76 on v0.34, 83 on v0.33.5,
85 on v0.33.1, 78 on v0.32, 72 on v0.30.6, 66 on v0.30.5.

| For | Points | What it lost them |
| --- | --- | --- |
| It does what it says | 22 of 25 (the tester's mark, on the tagged build) | Three parts were finished and changed, every stage at its hand figure, and every claim of the close held word for word; but Arc in a chain is not the tangent arc this entry says it is, and an end typed onto a point cannot be joined to it, which `sketch9` says it repaired. |
| It tells the truth | 21 of 25 (the tester's mark, on the tagged build) | Every volume and every saved corner was the hand figure, resaves were byte for byte and no work was lost; but a repeat of a suppressed seed removes its copies without a word, "gone" is still said of an edge on the screen (`refgone2`, not in this release), "No outline selected" is said of a point, one row's notice runs off the bar and is cut in its panel, and a fillet's failure names the wrong edge of a chain. |
| A SolidWorks user needs no guide | 15 of 20 (the tester's mark, on the tagged build) | Two more than on v0.34.1: three parts were built without the how-tos. What cost a workaround: no tangent arc from a chain's end, two points at one place that cannot be joined, and a Mirror that wants its plane selected first. |
| The code can be kept | 17 of 20 | What the status says after an edit, which lost points last time, is now one table generated from the document, and each of its switches taken out fails cells (review AI); the close's trade is tried on copies of the document and taken whole (N-156); no kernel type crossed the seam. But the rule of the close is four clauses in a file of 1,559 lines, took four reads and left a fault for the next release (AK-3, N-182); a repair held by 1,440 generated cells did not hold for the first end the designer typed onto a point; and the tree is tied to one revision of a platform that moves: it stopped compiling at the owner's next update (N-187). |
| The record is honest | 6 of 10 | Every claim the session tried against the close held, AK-3 was listed before the tag, and this entry's false opening was corrected at the tag; but one sentence of its known problems is false and one says too little (corrected above), one repair is claimed that does not hold for a typed end, the revision of the platform the release was built on was written down only on 2026-12-11 (rule 6), and the tagged build was first used by hand three days after the tag. |

The grade rose for the first time in three batches, by six points: what was repaired held
in the designer's hands, and the designer finished three parts they had not built before
with every number right. It is nine short. The record's points are the cheapest and are
taken here, in the corrections above. The next are the three things the designer reached
for and did not find: a notice on a repeat whose seed is suppressed, two points at one
place joined, and a tangent arc from the end of a chain. They follow the three repairs of
v0.34.3 as v0.34.4 (decision N-188).

## v0.34.1: repairs only (2026-12-06)

The repairs for what the eighth and ninth by-hand sessions and the reviews of the whole
found in v0.34 (decisions N-099, N-100, N-108; the first list is under v0.34, "Found after
the tag"). No new command. The version stayed open for three days and holds what was
reviewed clean by its cut (decision N-123): the pieces below, in the order they landed.
What missed the cut is listed first under "Known problems".

**Held after its cut for two faults of its own** (decisions N-125, N-127, N-128). The
candidate of the cut passed its release check, and the reviews of it and the tenth by-hand
session then found two faults that this release had brought and v0.34 does not have: a
repeat that stands on a suppressed Hole's repeat cut an image of another feature, and
Through All ended 0.00002 mm past a small part. The tag waited for both. They are repaired
below ("A repeat over a row that made nothing repeats nothing", "A cut that goes through
ends clear of the part"), with the status that depended on which answer arrived first
("What failed is said whichever answer comes first"). Each was read and run on its branch
by a reviewer who wrote none of it (reviews AB, AC and AD), and read a second time where
the first read sent it back. The release check on the tagged tree, alone on the machine:
34 demo scripts, each judged by its exit status and its last line; 2335 tests passed
and none failed (8 ignored); v0.34's demo four more times; the solver comparison
(809 passed); the table of volumes (39 bodies as recorded). The three repairs were
not used by hand on the window after they merged: the tenth by-hand session ran on the
candidate, before them, and its marks are the grade's.

**The digits a body can bear, and a STEP file that reads back** (landed first)

- A hole or pocket cut from a face (a Cut or an Extrude going into the part) now reads its true
  volume. It was built upside down by mirroring, which the geometry kernel measures slightly
  wrong on a round face: the split clamp's plain bore read 44575.223 mm3 for
  44,575.22204 (54,000 less 3,000 pi). It now reads 44575.222; its slit 43854.221, its cross
  hole 42412.524, as worked by hand.
- A chamfer on a bore's rim that a slit cuts through is now written to the digits the kernel
  can vouch for. The kernel measures a chamfer cut by a slit up to 0.005 mm3 wrong (the part
  itself is right: an independent reader of its STEP file finds the closed form). The clamp
  reads 42349.6 mm3 (42,349.601 by hand); with its bore at 24 it reads 38310.3; and after
  the designer's whole change (bore 24, height 40, width 56) 51127.8 (51,127.749): one
  decimal, where it wrote three and the third was wrong.
- Two bores crossing square are written to the digits the kernel can vouch for: a block
  160 x 80 x 120 with bores of 32 along two of its sides wrote 1364825.883 for
  1,364,825.8807, and now writes 1364825.9; a 40 x 20 x 30 block with bores of 18, 12619.9
  (12,619.8597), where it wrote 12619.859. Where two round faces meet, the kernel trims each
  by a curve it fitted, and the window now allows for it on every such edge.
- A large flat plate keeps its three decimals: 34,567.8987 x 30,432.1689 x 0.3211 wrote
  337789540 and now writes 337789535.907, its true volume.
- A ball or a round part built from triangles is written to the ten mm3 where its facets bear
  that out, not the hundred: two balls of radius 10 read "about 8400" for 8,377.58, and now
  "about 8380".
- A STEP file Solid exports is one Solid can import. The clamp's chamfer had been built where
  it met the bore 0.000013 mm off its surface, past the file's own 0.00001, and its STEP file
  would not import; it now does, and reads back the clamp's true volume. Each solid an export
  writes is first read back as an import would read it; one that would be refused is left out
  of the file, with the importer's words and the face numbered as in the file.

- A part drawn on the Right plane is measured true. The kernel built a sketch on Right by
  turning it over as a scale of (-1, 1, -1), and measured what was cut through such a part a
  little wrong: by-hand session 8's bracket read 96,115.9209 where it holds 96,115.920554
  (worked step by step; the designer's hand gave .9203), and its STEP file read 96,115.9163.
  It is now built by a half turn, at the one place every kind of solid is placed: the
  window, the part opened from its STEP file and the independent reader all give
  96,115.920554, and the window writes 96115.921. The same holds for every kind of solid
  drawn on Right: a Loft there read its area 0.0003 mm2 short, a hole through a plate drawn
  there 0.0005 mm3 off once written to STEP. A part saved by v0.34 opens in the same place
  and saves as the same bytes.

**Delete: a part keeps its body, and Delete says what it removed**

- After any Delete a part has the body its remaining rows make. **Delete Union 1 only** on
  the eighth by-hand session's plate now leaves the plate, its slot and its fillets built
  (35,280 mm³); the Hole whose points stood on the bosses fails with its sketch and says where
  to press ("Select Sketch 4, press Edit Sketch, click the lost curve and press Release
  Reference ..."), and the Chamfer on the bosses fails with Use Pick. Before, every later
  feature read "(waiting for Sketch 4)" for good and the part had no body.
- **The repair works.** Edit Sketch on a sketch whose part edge is gone says, as it opens,
  to click the lost curve and press Release Reference, or Shift-click a new edge and press
  Replace Reference. Released, the holes are drilled again and nothing is failed but what
  stood on the bosses alone.
- **The view no longer draws what the part no longer has.** A part whose Hole lost its
  points, or whose Rib failed, kept drawing its last body; it now draws what was built.
- **A sketch on a failed finish's face does not wait.** A failed finish passes its body on
  (N-050), and a sketch or a plane on it stands on that body, as when the finish is deleted:
  after **Delete 6** the slot's sketch no longer reads "(waiting for Rib 1)".
- **Delete ... only** is offered only where what is left behind can be repaired: a sketch or
  a plane (Replace or Release Reference, Use Pick), or a Fillet, Chamfer, Shell or Hole (Use
  Pick). A "(fixed)" sketch whose body went stays fixed where it is, on no part.
- The sketch of a Rib or of a Hole at the points of a sketch stays, a loose sketch where it
  is, whenever its feature is taken out of a part that stays (with the question or without);
  it goes with the part when the whole part goes, and when it is itself built on what goes.
- **What Delete says it removed is what it removed.** A Loft, a Sweep, an Extrude or a
  Revolve takes its own sketches. Delete names them in the question and in the receipt.
- A Hole on a round face is named when a Cut on a tool's own branch may make the end it is
  measured from (it moved 4 mm in silence before).
- An edge projected from the inner body of an Intersect stays on that body when the
  Intersect is deleted, as a sketch on its face does: one choice of the body that stays.
- **Deleting a feature inside a Boolean's tool** (a Cut that shaped a cutter) takes it out
  of the tool and keeps the outer Cut, which goes on cutting with what is left of the tool.
  Before, the outer Cut and everything that stood on it were deleted with it.
- What Delete does is held by a table of real documents, every way one row stands on another
  by every route to it (319 cells, 186 of them built, none failing): after each delete the part
  is measured against the same part built without what went, to its volume and its place in
  the world, and every fault found in Delete this week fails it when put back. A body that
  stays after Delete is where it was: the table had read a move of 0.078 mm, which was its
  own comparison rounding the other end of a cylinder.
- The table also measures each part's centre of mass and second moments, so a feature that
  stays and moves inside its part is seen: a Hole of 6 mm moved by 0.05 mm, or by 4 mm, when
  Delete takes a row under it fails 15 cells. Two rows deleted together without a question,
  and the place of an Intersect's operand worked out by hand, are in it too.
- **A Hole on a filleted face stays where it was when the Fillet is deleted.** Deleting a
  Fillet on the rim of a cylinder's end left a Hole (or a Plane) on that end face failing ("the
  piece beside the end of Cylinder 1 is gone"), with nothing asked: the Fillet's round face
  takes the name of the face it rounds, so the flat face was told as a piece of itself. With
  the Fillet gone the face is whole again and every row that names it finds it.
- **A sketch on an Intersect's other body stays when the part's first feature is deleted**, as
  it does when the Intersect itself is deleted: that body stays where it was, and what stood on
  its faces stands on it. Before, the sketch was deleted with the part.

**A tool's picks: leaving a tool leaves what you had selected**

- **Whatever way you leave a tool, what you had selected before it is selected again, and
  nothing the tool picked stays behind.** Press Plane, Shift-click a face, then Escape or
  Cancel Plane, and Delete: nothing is deleted (before, the box was). Press Revolve or
  Revolve Cut, click a sketch, then leave the list of axes by Escape, another command, Undo
  or Delete, or let the cut be refused ("The cut removes no material"): the sketch is not
  deleted. Press Use Pick on a sketch, click a face, then press Plane: Plane asks for its
  own face instead of making a plane on the repair's.
- What a tool made (a Hole the Hole tool drilled, the feature a Return built) is what stays
  selected when it ends.
- Escape on Revolve's list of axes, or while Use Pick waits for a face, ends that command.
- A feature still being built when you press another command is still made, and selected
  when it comes.
- **Opening another document while a tool is open no longer carries anything across.** With
  a box selected and Fillet or Plane open, Open Anyway on a file open in another copy, then
  Delete, removed a row of the new file with the same number ("Deleted Sphere 1"). Now New,
  Open, Open Anyway, a recent file, recovery and Import as a new document all close the
  tool and select nothing, and a selection remembered in one document is never put back in
  another.

**Edges says "lost" only on the exact body, and a commit keeps the names it was not told about**

- Whether a Fillet's or a Chamfer's named edge is on its part has one answer, the one its
  build uses on the exact body, and Edges shows that answer. While the view shows a preview
  or an approximate body, Edges says it is checking those edges on the exact body: it calls
  none lost and offers no Take Away Lost. On v0.34 a preview called a good edge lost (after
  a box was widened from 40 to 60, and on the split clamp's two chamfered rims after the
  bore went from 20 to 24), and Take Away Lost then removed it from the feature.
- When the exact body replaces the preview, the status says what it now finds; it used to
  keep the preview's "lost".
- Finish changes only what was changed: an answer that carries no names (an approximate
  body, the mesh-only engine) keeps every name the feature held. On v0.34 such an answer
  erased the name of an edge nobody touched, and the Fillet failed after the next resize.
- Edges names the edge under the pointer before the click, as v0.34 said it did.
- What Edges lights is what a click acts on, and it is the build's answer. While the part is
  still drawn from its preview, no edge is lit as one of the feature's (v0.34 lit the edge
  that lay at a stored point, which after a notch moved was another edge, and a click on it
  took the real one out), and a click says to click again when the part is drawn exactly.
- A set never holds the same edge twice (v0.34 could store an edge again when it was clicked
  where the preview did not light it).
- The body that answers is the exact body of the part as it now is: in the moment after an
  edit upstream, while the old exact body is still drawn, nothing is lit as one of the
  feature's and a click is refused in the same words as on a preview.
- When what the feature stands on did not build and leaves no body, Edges says so
  ("Intersect 1 did not build, so Fillet 1 has no body to stand on and its edges cannot be
  changed until it does") and no click changes the set; Escape leaves as before. A Fillet
  that failed passes its body on, so Edges on a Chamfer built on it works as on any other.

**The sketch: the notice tells the truth, and a feasible size is accepted**

- When a dimension makes a reference move, the sketch names the geometry the solver
  moved, by what it is. A projection of the part follows its part and is never said to
  have moved to make room, nor called a centreline. After Undo the words say how far the
  reference moved back, and after Redo how far it moved again.
- A typed size that can be met is met: the tighter solve that a value typed back already
  got is given to every typed value (a channel sketch refused 3 of 48 such edits).
- A radius measured to a drawn centreline reads Radius in the list of dimensions, not
  Distance.

**A point clicked on a crossing is saved there, tied to what the status named**

- Click a point exactly where two lines cross, beside a grid line or on two lines that
  overlap: it is saved where they cross and tied to every line through that place. Before,
  a crossing at X 10.4 beside a line at the grid's X 10 was saved at (10, 20) and tied to
  the line at X 10, and the line under the pointer was left free.
- What the status names before the click is what is saved: the place, now written in the
  status ("The point goes on Line 3 and Line 1, at (10.4, 20)"), and everything the point is
  tied to. The hover and the click ask one question of the document, with every kind of
  target in it: a point of the sketch, the origin, a crossing, a curve, a sketch axis, and in
  a sketch on a face the part's edges, their ends and centres.
- The curve under the pointer wins, unless something more exact on that same curve is within
  the snap's reach (its end, a crossing on it), which wins so that an outline still closes
  on its first corner; a point that is not on that curve wins only when it is nearer the
  pointer than the curve. The grid comes last, and nothing after the answer moves the point.
  Where two of a kind are exactly as near, the same one wins every time and the status says
  "the nearest of 2 alike".
- In a sketch on a face, a click beside the part's edge and a sketch line saves what the
  hover named; before, the hover showed the part's edge and the click saved on the sketch
  line.
- A point that lands at the origin by way of an axis or the grid is said to be on the origin,
  as it is saved; a rim's centre at the origin is tied to both.

**Revolve Cut: the part and the axis it takes, and a cut that parts the part**

- **Revolve Cut and Extrude Cut choose their part by one rule**: a part Shift-selected with
  the sketch; else the part the sketch belongs to (a face, a plane made from the part, a
  "(fixed)" sketch's part); else the part the profile meets. Where it meets several, the one
  of them whose edges the sketch refers to, if only one is; otherwise both commands ask for
  the part to be Shift-selected. A rectangle over one box dimensioned from a neighbouring
  box's edge cuts the box it is over. A groove sketched on Front over a sheave, with a line taken from the
  sheave's rim, is now cut by Revolve Cut pressed in the open sketch or with the sketch
  selected; until now it was refused unless the part was Shift-selected too. Where it
  meets two parts, both commands say so and ask for the part in the same words.
- **A line projected from the part is not a centreline.** Revolve and Revolve Cut no longer
  count it ("3 centrelines" for one drawn) and never take it as the axis without asking:
  with no centreline drawn they ask, and the list holds the drawn centrelines and the
  sketch's two axes. With exactly one centreline drawn, it is the axis, as before. The
  sheave's groove was cut about the projected rim line without a word (61,410.1 mm³); it
  now asks, and about the Horizontal axis removes 2π·(115/3)·20 mm³: 57,009.435 mm³.
- **A cut that leaves its part in more pieces than it had says so**: once in the status
  when it is made, and on its row's panel (select the Cut) for as long as it is true, also
  when a later edit makes it so. The sheave's rim made 100 across left the groove cutting
  the rim off the web: Cut 1 now reads "The cut leaves the part in 2 pieces that do not
  touch". Extrude Cut and Revolve Cut alike.
- **A sketch turned about its own Horizontal axis can be edited at once.** After a Revolve
  Cut about the sketch's Horizontal axis, adding a point, a line, a circle or a dimension
  to that sketch was refused ("Duplicate point 5.") until the file was reopened: the cut
  was prepared aside and committed without the sketch's ids. Every edit prepared aside
  (Extrude Cut, Revolve Cut, a boss that joins its part, a feature inserted on Roll Back)
  is now committed with all of its ids, and the ids a file saves stay the same through
  Delete and Undo.

**One count of waiting rows, and every name kept apart**

- **The status counts the rows the tree shows waiting.** A part whose first solid failed,
  with a separate boss standing on its face (directly, or through a plane on it): the tree
  showed twelve rows "(waiting for Extrude 1)" and the status said ten, because the status
  counted the failed part's own history and the tree every part. Both now ask one function
  (`State::waits_for`, counted by `State::waiting_count`), and when an answer from another
  part changes the count, the status says the new number; a row that waits for a failure the
  status has counted no longer replaces it with its own line.
- **Every heading and name that is made goes through the one check.** A part's default
  heading skips a number a person gave as a heading ("Part 2" renamed, a cylinder made: it is
  Part 3, not a second Part 2), a new row's number skips a heading of that name, and a part
  or a row that comes back into view beside a row of its name (an Intersect removed, a
  finish taken off) is given a number ("Peg 2"), and the status says so once. Undo, Redo
  and reopen keep the names apart; an older file, an import or a recovered document with two
  rows of one name opens and says so, as before.
- **Plane says why it refuses a round face**, and what to do: a flat face, two parallel flat
  faces or a base plane; a plane through a round face's axis is not made yet.

**A body built from triangles: the volume's bound holds the truth**

- **"About" is never a figure its bound does not hold.** A box 40 x 20 x 30 with every edge
  filleted 2, built from triangles, read "about 25000" for 23,701.69 (on `main`), and a box
  with one edge filleted 5 was held to 23,784.86 +/- 0.43 for 23,785.40. Each side of a
  body's round faces now falls short by between nothing and the most its facets can stand
  off, worked out from the facets round each corner (whose leaning bounds the surface's
  tangent there), not from the corner normals the mesh carries; the window writes the middle
  of that, held to half of it. Only facets cut evenly (their corner normals' estimate is
  0.62 to 0.71 of the most those normals show, and no more than the facets beside them
  show) keep their estimate, held to 6 % of it: balls, cylinders, tori and cones still read
  "about 4190", "about 6283", "about 9870". Held by a table of 32 bodies at a tenth, one and
  ten times their size (96 cells, `crates/engine/tests/facet_table.rs`), each against its
  closed form, and by the window's own numeral for the same cells.
- The filleted boxes now read "about 24000" (every edge 2), "about 22000" (every edge 5) and
  "about 23790" (one edge 5): true to the last digit written.
- **A Shell's inside is measured too.** A ball shelled 0.3 read "about 380 mm3" and "Mass
  about 0.38 g" for 365.794 while its exact body was built: the cavity a Shell makes from
  triangles is the facets outside it moved in by the wall (on a grid, or exactly for a
  prism), not cut from a surface of its own, and was taken for a flat or a cut one. Each
  cavity triangle is now measured against the facet it was moved from (its distance less the
  wall), and that facet's shortfall counts only for the part of its area the cavity does not
  repeat. Held by a second table of 22 hollow bodies at three sizes (balls, cylinders, cones,
  tori and rounded boxes shelled 0.3, 1 and 2, cylinders open at the top, blind and through
  bores, a ball's pocket, a ring).

**What you select while a tool is open is what is selected**

- **A row or a part's heading pressed in the tree while Edges is open, or while Use Pick waits
  for a face, closes that tool and is what is selected.** The tree lights it, Properties
  shows it, and Delete or Shift+Delete removes it. Before, the status said "Selected Fillet
  1" while the tree and Properties kept the Fillet that Edges was open on, and Delete removed
  that Fillet; pressing another part's heading and Shift+Delete deleted the part Edges was
  open on (review M, finding M1).
- **What the screen shows selected is what Delete acts on, with a tool open or not.** The
  status, the rows the tree lights, Properties and what Delete and Shift+Delete remove are
  the same. A face, an edge or a row a tool takes is said "Picked: ...", not "Selected", and
  Delete never removes it. With Use Pick waiting for a face, a click on empty space says
  "Nothing selected", and Delete now removes nothing (before, it deleted the sketch: review
  M, V1); a face of another part clicked there is "Picked: the top of Box 2".
- Leaving a tool keeps the selection shown in blue. A feature tool waiting for its picks (Fillet, Chamfer, Shell, Hole, Mirror, the
  patterns, Rib, Cut, Revolve, Revolve Cut, Sweep) still takes a row you press as its pick,
  or says why it cannot.
- Fillet or Chamfer pressed with a face selected asks for edges. The feature that owns the
  selected face stays blue and stays in Properties. Delete acts on that feature and asks
  before removing its dependents.

**A typed value belongs to the field as it was when typed**

- When another control of the panel changes what a field means, or whether it is there, a
  value half-typed in the field is dropped and the field shows what is now true. A depth of
  7 typed on a Blind Cut and not entered, End then set to Through All: the field reads
  "Automatic", and Return, a click elsewhere or Escape keeps Through All (Return used to put
  Blind back, with depth 7). The same for every row of a panel against every list (End, a
  Hole's Kind and screw Size, an Axis, a Plane, Measure as), every check box (Both sides,
  Reverse Direction, Second direction) and Other end, each against the rows it changes.
- **A control that does not change what a field means leaves the typed value alone**:
  a Fillet's Radius typed, Suppressed ticked, Return: the Radius is taken. Each row names
  the controls it depends on (`panel_text::depends_on`): an extrusion's Depth its End, Both
  sides and Reverse; Draft its End and Both sides; a Hole's Diameter and bore sizes its Kind
  and screw Size; From end and Angle on a cylinder Other end; a pattern's second Count and
  Spacing Second direction (the first ones nothing); a Revolve's Angle its Axis; a Mirror's
  Offset its Plane; a Fillet's or Chamfer's size nothing; a dimension's Value its Measure
  as. A row that names nothing there is taken to depend on the whole panel.
- With the mouse, opening a list or clicking a box already enters what was typed first, as
  before; what changes is a control changed while the field keeps the keyboard (a screen
  reader's toggle, a list entry chosen with the field still focused). A value typed while a
  build answers is still what is saved when nothing changed its field's meaning.

**A repeated Hole whose copy has nothing to cut: the others are built, and the row says which**

- A Circular Pattern of 4 of a Hole Up to Next on a hub, with one copy landing on a set screw
  that is already there, is now built. The designer's sheave reads "Circular Pattern 1 (3 of 4
  cut)" in the list, and the panel and the status say "3 of 4 copies cut. The copy turned 270°
  lands in the wall of Hole 2 and removes nothing". It failed whole, with "Up to Next finds no
  void", because the copy's drill went on through the existing hole and the bore and met the
  hub's far wall, which it then went through.
- This holds for every Hole (simple or tapped; Blind, Through All, Up to Next; on a flat
  face, on a round face or at sketch points) repeated by a Linear or Circular Pattern or a
  Mirror, and for a Hole at the points of a sketch: a copy wholly in a hole that is there, or
  off the part, or (Up to Next) with no void to stop in, is left out with those words, and the
  copies that cut are built. Off the part, the words ask to check the spacing, count or plane.
  When the part changes so that the copy has something to cut, it cuts.
- A Hole repeater whose moved drills all miss passes its input body on and names the misses.
  A Mirror that keeps the original and misses the part with its copy reports 1 of 2 holes cut.
  A Linear Pattern of five with one off the plate builds four and says so.
- A copy is its seed's drill moved: it begins where the seed's begins, moved with the
  pattern, and travels along its axis through air if air is there. Over a pocket 2 deep a
  Blind 8 copy removes the 6 below the pocket's floor, and an Up to Next copy drills from the
  floor to the bore; over a smaller hole a copy enlarges it. Before, such a Blind copy was
  drilled from the far wall it met, the wrong place, with nothing said; after review L an Up
  to Next copy over a pocket was left out though it had something to remove.
- Whether a copy has something to remove is measured, not guessed: one that begins on a face
  cuts; one that does not is cut from the part on the exact body and its volume compared. Its
  words say which of three it is: in an opening (the wall named), off the part, or no void to
  stop in.
- A repeated Extrude Cut or Revolve Cut says how many of its copies change the part on its
  row and panel ("2 of 3 cut"), counted by the build on the exact body.

**A repeated Hole on a flat face: a copy over a lower step, a pocket or a hole is drilled from the seed's level**

- A Hole on a plate's top face under a Linear Pattern of 3 at 20, whose third copy lands over
  a step 2 mm lower, now builds all three. The third copy begins where the seed begins, at the
  top face's level, in the air, and drills what is left of its depth below the step: Blind 6
  over a step 1 mm lower removes 5 deep, over one 4 mm lower 2 deep; Through All goes
  through; Up to Next drills from the first material it meets to the first void. The row
  failed whole with "Hole copy 3 does not land on the part", which was untrue, and the copy on
  the face was not built either; over a step more than 2 mm lower the copy was left out "only
  in part" though it would cut.
- The same for a copy over a pocket, over a hole narrower than the drill (it enlarges it) and
  half over the plate's edge, under a Linear or Circular Pattern, a Mirror and the points of a
  sketch, for a simple, counterbored or tapped Hole. A copy wholly in a wider hole is left out
  ("lands in the wall of Cylinder 1 ... and removes nothing"), one off the plate as before.
- A copy under a face higher than the seed's would begin inside the part: it is left out with
  "begins inside the part, under a face higher than the seed's, where a drill cannot begin".
- A counterbore or countersink needs a whole seat: a copy that is not on a face is left out
  with "is over a lower face or an opening, with no face at the seed's level for its
  counterbore or countersink to seat on".
- A Hole at several points of a sketch, one of which is not over the part: that point is left
  out and said when its drill removes nothing ("lands off the part"), and drilled from where
  it was put when it would cut (its rim takes the plate's side, or it is over a narrower
  hole). The Hole failed whole with "Point 3 of Sketch 1 is not over the part: its axis misses
  it". A Hole of one such point still says that.
- A copy that lies under or over its seed's own face is on that face: it begins where its
  axis meets the face and its depth is measured from there, as the seed's is. On a plate
  turned by a hair (0.00001 to 1 degree), each copy of a Linear or Circular Pattern or a Mirror
  lies a little under or over the top face and is drilled 6 deep from it; the row failed with
  "makes nothing: ... begins inside the part". Which face is the seed's is decided by what it
  is (its plane, and so also a piece of it a slot divides off), not by how far the copy is
  from it.
- Two rules, by design: a Hole at the points of a sketch drills each hole from the surface
  its point is over (N-083), while a pattern's or mirror's copy is the seed's hole moved, its
  depth measured from the seed's level; so over a step 1 mm lower, Blind 6 is 6 deep at a
  point of a sketch and 5 deep in material for a copy.
- A copy left out is given the reason it has: one whose drill would remove nothing says so
  first, and one that would cut from inside the part names the face over it along its axis
  ("begins inside the part, under ... along its axis, where a drill cannot begin"). The designer's cover mirrors its four
  countersunk holes across the top of the plate they are in: each copy stands on a hole that
  is there, facing up, and its drill would go up into the air beside the corner boss. Mirror 3 reports 4 of 8 holes cut and names each missed drill. Its volume
  stays at Mirror 2’s 50774.977578 mm3.
- A copy over a hole 0.0001 mm narrower than itself cuts the sliver it should (about 0.005
  mm3): what a copy removes is measured with the drill that cuts, which was 0.0001 mm narrower.
  Less than 0.0005 mm3 is taken as nothing, and the words say so: "removes nothing (under
  0.0005 mm3, measured with the drill that cuts)".
- A Revolve Cut under a Linear Pattern with a groove past the shaft's end reads "(2 of 3 cut)",
  now tested with the volume by hand, as an Extrude Cut's count is.

**A repeated Hole says the true reason for each copy, and a copy on another counts once**

- The designer's sheave (a Circular Pattern of 4 of Hole 3, Up to Next) reads "Circular
  Pattern 1 (3 of 4 cut)", 53772.33 mm3, as before, and the panel now says "3 of 4 copies
  cut. The copy turned 270° lands in Hole 2, an opening already there, and removes nothing
  (under 0.0005 mm3, measured with the drill that cuts)". It said the copy "finds no void to
  stop in", which was not true: the copy is Hole 2's twin, and Hole 3 taken there (as deep as
  Hole 3 reached) is measured on the exact body and removes nothing. "Finds no void to stop
  in" is now said only of a copy that drills into material and reaches no gap.
- The reason a copy is left out is chosen in one place, from what was measured of it: in an
  opening that is there (the Hole or cut named), off the part, inside the part under a face
  (named), its seat not whole, Up to Next with no void or no wall to start from, or on an
  earlier copy. Every cell of the tables now asserts the whole sentence.
- A copy that lands where the seed or an earlier copy of the same row has already cut removes
  nothing more and is not counted. A Linear Pattern of 3 along X by 2 along Y at 12 of a
  Hole through a plate 100 x 10 x 60 drills three bores (59623.009 mm3), and now reads
  "Linear Pattern 1 (3 of 6 cut)", the panel naming each copy of the second row and the one
  under it ("The copy in row 2, column 2, lands where the copy in row 1, column 2 has already
  cut, and removes nothing more"); it read "Linear Pattern 1" and said nothing. The seed is
  one of the six, as in every row's count. The later copy is the one left out; two copies that
  only partly overlap both cut and are both counted.
- Whether a copy removes anything more is decided by the cut it would make: the copies are
  taken in their order, each cut from the body as it stands after the ones before it, measured
  on the exact body (the same cut at the same place, the same way and no deeper, is known
  without measuring). A Hole on a channel's floor mirrored or turned onto its ceiling is now
  drilled there (55924.602 mm3, as the two Holes put by hand); it failed with "lands where
  Hole 1 has already cut", which was untrue (review M, N1). The same for a Hole on a pocket's
  wall onto the opposite wall.
- A Linear Pattern of 2 along a through hole’s axis, a Mirror through the Hole’s axis,
  and a Circular Pattern of 2 about that axis each report 1 of 2 holes cut. The moved copy
  lands where Hole 1 has already cut and removes nothing more. A Circular Pattern of 4 of a Hole Through All
  across a hub reads "2 of 4 cut": the copies at 180 and 270 drill the lines of the seed and
  of the copy at 90 again.
- A counterbore patterned across a slot is left out with "would have a seat that is not
  whole: part of its counterbore or countersink is on the face at the seed's level and part is
  over an opening, a lower face or past the part's edge"; it said "no face at the seed's
  level", though half its seat is on the face. Where its whole seat is on the face but its
  axis is over a narrower hole, it says so, and that it is a known limit.

**What you type is answered, and Hole pressed first works rolled back**

- Letters typed into a field while the part is still building ("abc" in a Hole's Diameter just
  after its From end was changed) are answered in words about what was typed: "\"abc\" is
  not a number", followed by what the build then reports. The answer was replaced by the
  Hole's failure when the build of the earlier change reported.
- Hole pressed first with a part's row selected, or while rolled back, asks for the face
  ("Click a flat or cylindrical face to drill there"), as with nothing selected; it was refused
  with "Hole needs a selected flat or cylindrical face".

**Repeated Holes keep the seed's level and count every drill**

- A Linear Pattern, a Circular Pattern and a Mirror carry each drill from the surface
  where its seed started. A copy from a pocket floor into higher stock leaves that
  stock whole. The pocket-floor example keeps 47,796.602 mm³. A 0.0002 mm pad also
  stays whole when the plate is moved a kilometre along X.
- A counterbore or countersink whose rim crosses a slot or the plate edge is left
  out individually. Two good counterbores in the edge example leave 17,742.389 mm³.
  With Up to Next, two good bores stop at the tunnel and leave 26,142.389 mm³.
- The tree, status and Properties count the holes in all positions, including the
  original. Two sketch points at three positions 14 mm apart report “5 of 6 holes
  cut” and identify point 2 at copy 3. A later repeater tries each nominal drill
  again. An older row under a Fillet reports “3 of 4 cut” and 22,303.540 mm³.
  The sheave still holds 53,772.33 mm³. Its panel reads “3 of 4 holes cut” and
  identifies the 270° copy that lands in Hole 2.
- A counterbore patterned around a 30 mm shaft drills all four positions and
  leaves 27,698.2 mm³. Two along the shaft leave 27,986.27 mm³. A copy
  entering off the crown or hanging over the end is left out with its reason.
  With the pattern axis 0.001 mm from the shaft axis, the quarter-turn copies
  report a 0.001 mm offset. The half-turn copy starts 0.002 mm inside the shaft.
- Distinct drills closer than 0.00015 mm are left out. The row names the
  distance and the earlier copy. Three 100 mm bores in a straight line
  spaced 0.0001 mm apart report two of three cut. At 0.000001 mm spacing
  just the seed cuts, including with a counterbore or countersink, and the
  result stays exact for STEP.
- A failed row describes each omission once. A missed hole in a nested row
  identifies the drill within its copy. A Hole's own point off the part
  asks the designer to move the sketch point, including at the seed position of a
  pattern. A circular copy whose angle rounds to 0° or 360° is named by number.

**Fillet and Chamfer at a boss, ledge or pocket**

- Picking either half of a boss junction remembers the web side where it ends. The pick
  follows changes to boss diameter, centre distance and web thickness. Finishing an edit
  to the edge set also names the surviving picks on the exact input.
- If the web grows before the boss, the original point can still locate the junction while
  its faces change. Documents with the new split-junction names use file version 44.
  An edit after the original exact build also upgrades those names in files saved by
  the earlier review build. Undo restores their original bytes.
- A failed fillet or chamfer reports a shortage measured across the adjoining exact face.
  On the lever the wall of Extrude 3 is 1 mm high and an R3 fillet needs 3 mm. Where the
  measured faces have room, the row gives the kernel’s reason. A 6 mm foot fillet or
  chamfer on a 10 mm plate now builds when it fits above the plate.
- The width or height in that sentence is the kernel facade's one measure of a face's
  width, the least distance between the two edges' own curves (`query::face_width_beside`,
  N-117): the same figure, to 1e-9 mm, for a boss open or closed at its foot, with a
  rounded or chamfered rim, conical, square, and for a pocket.
- With kernel2, the R3 fillet at the foot of the lever's large boss builds at every boss
  radius from 15 to 18 mm (100 mm between centres, 8 mm web). Its volume is held against
  the hand figure to 0.01 mm3; the worst, at radius 17.03, is 6.7e-3 under, from the boss
  handed to the kernel 4e-11 mm off the web end's centre (`exact2`, N-119, takes it to 0.001).
- A refusal in the kernel's words shows its sentence and nothing of the kernel's
  engineering status, which goes to the log: it ended "... (a smaller size, or more
  material beside the edge) (Fillet Corner Error: Corner Edge Computation Failure)." A
  bare status ("upstream status 1007") reads "The exact kernel could not make this 3 mm
  fillet."
- Opening a file no longer changes the plain recipe of a fillet or chamfer that holds a
  named pick: the observer of the file's picks rides only in the display's recipe. A
  version-27 patterned cut with an end-qualified pick compared unequal after reopening.

**Tool picks and selection**

- Blue marks the rows you selected. Amber marks what the open tool has picked. Leaving a tool keeps your selection, and Delete acts on the blue rows. Selecting several rows lists their names in the status.
- Click a face to see the feature that made it in Properties. To set an extrusion’s End to Up to Face, select its row, choose Up to Face, then click the flat face. To repair a reference, select its row, press Use Pick (or Replace Reference), then click the new face. Fillet, Chamfer, Shell and midway planes can take several references. Press Return or Use Pick to finish those sets.
- After Delete, nothing is selected. Undo and Redo name the selection they restored.
- A Boolean tool’s face names the row lit in the tree and the source surface. Delete names every additional row it would remove and asks first, including for Shift+Delete and the face menu. Cancel keeps the saved part intact.
- Select Other works inside a tool, including for hidden edges. A row or face menu command ends the open tool and acts on the menu target. Escape says which question closed. An open sketch stays available to edit while choosing an axis, another sketch for Sweep or Loft, or a body for Hole. Sweep and Loft pressed with an empty selection ask for their sketches.

**The body after a repeated Hole**

- On the plate with a deep pocket, the row that cuts 1 of 2 holes supplies that same plate to Chamfer, later patterns and export. A six-position Circular Pattern cuts 6 of 12 holes. After a Linear Pattern of that row, the status starts with the new row’s 19 of 36 holes cut.
- A copy at zero degrees names the same pocket wall as its source drill. A command refusal stays on screen until the next interaction.

**Patterns of a partly cut Hole row**

- Linear Pattern, Circular Pattern and Mirror can use a row as soon as it is selected. A six-position circular pattern of the two-hole row over a deep pocket cuts 6 of 12 holes. When the selected row cut no hole, the command names that row and explains why it could not be repeated.
- The status reports each row’s omitted holes once. A mirrored counterbore that meets a shaft two degrees from square identifies the change of angle. A turn of 0.0005° and a separation of 0.0001 mm keep their measured digits.
- A copy that lies partly over earlier drills and partly over material is a cut, measured against everything already cut together: a Mirror of a Linear Pattern of the deep-pocket row now cuts 10 of 12 holes (62682.333 mm3), where the drill beside a pocket wall was left out. Save's "Saved ..." stays on screen when a build reports after it, and the build's words follow it.

**Circular Pattern asks for its axis**

- Select the seed and press Circular Pattern. Click a round face or rim for its axis, click a straight edge to turn about its line, or choose X, Y or Z through the origin. Escape keeps the original selection. An axis selected with the seed, or the cylindrical support of a radial Hole, supplies its axis immediately.
- Picking the seed’s own axis keeps the selection and asks for another axis. The axis question keeps the part under the pointer.
- Properties names the face, rim or straight edge. Choose a world axis or Use Pick to change it in one undo step.

**The kernel: a body turned or mirrored by a scale keeps its exact faces** (kernel1, decision N-109)

- The exact kernel now makes a scale of one size on every axis with a sign in it as what it
  is, a half turn or a mirror (and a size): every face keeps its plane, cylinder, cone, sphere,
  torus or fillet and its trims. It made every face a B-spline and fitted the trims anew, so a
  circle of radius 10 extruded 10 and mirrored held 3,141.5905 mm3 for 3,141.5927, a cylinder
  lost 1.1e-4 mm2 of its area, and a later cut met B-spline planes in fitted curves. Every
  plane, cylinder, cone, sphere, torus and fillet under the three half turns, the three
  mirrors, a quarter turn and a scale of 2 holds its volume, area and centre to their closed
  forms, with the same kinds of surface and curve (`vendor/csg_brep_model/tests/kernel_faults.rs`).
- A scale that differs by axis is refused by the kernel in words ("is not the same on every
  axis"); it was built 1.2e-3 mm3 off. The app makes none.
- Nothing a user builds changes today: the app already gave the kernel a half turn where it
  had a scale, and a mirror through the Mirror feature. Those steers stay until a branch of
  their own takes them out.

**The kernel: a cut close to a face is built, not dropped** (kernel1, fault 5)

- A second bore of radius 5 a separation of 1e-4 mm from the first came back as the part with
  one bore, its 0.2 mm3 sliver gone without a word; so did every separation up to about 5e-4
  mm. The end face read the bore's arc as outside it (a point outside the hole's loop taken
  for outside the face), and the clean-up made two cylinders one face within five times the
  tolerance. Two parallel bores, two parallel planes, a cylinder near tangent to a plane and
  two concentric bores now hold their closed form at every separation from 1e-3 down to
  2.5e-5 mm, or are refused (`vendor/csg_brep_model/tests/kernel_close_faces.rs`).

**The kernel: a fillet that ends where the face beside it narrows to nothing** (kernel2, the
designer's lever)

- A 3 mm fillet at the foot of a round boss standing on the round end of a web, the boss as
  wide as the end, now builds at every size tried on the designer's lever (not on every
  part: see "Known problems"): a boss of radius 17.125 to 18 was refused ("A 3
  mm fillet does not fit", from about 17.1 in the designer's document). Radius 17.125 reads
  34153.453 mm3 (34,153.453 by hand), 17.5 34951.484, 18 36032.753. The fillet ends where
  the web's straight side leaves the boss tangent to it; the kernel read the convexity of
  that tangent edge from a rounding error, which flipped with the size, and from a boss radius
  of about 17.5 took the wrong end of the curve where the side's plane touches the fillet.
- Held by a table of 4,032 levers built from lists (eight boss radii from 12 to 30, three
  small ends, three lengths, steps 3 and 4, fillets of 1 mm to the step, the boss on the end's
  centre or 4e-11 mm off it as a sketch leaves it, top and underneath, one half or both
  picked), each against its volume worked by hand, its fillet a surface of revolution and
  the body valid by the kernel's own check (`vendor/csg_brep_model/tests/kernel_tangent_end.rs`).
- A fillet the kernel cannot end or close is said in words true of what was picked: one half
  of a tangent chain, "cannot end at (15.000, 0.000, 4.000), where the selected edge runs on
  smoothly into an edge that is not selected (select that edge too)"; a 4 mm fillet on a 3 mm
  step, "does not fit: a face beside the selected edges is 3 mm wide, narrower than that". It
  said "cannot close a corner where the selected edges meet" with one edge picked. The width
  is the exact body's: the least distance between the two edges' own curves
  (`query::face_width_beside`, to within 1e-9), not between chords of them, which read a
  3 mm annulus of radius 18 as 2.999 and one of radius 100 as 2.993 and told a 3 mm fillet it
  did not fit (`vendor/csg_brep_model/tests/face_width.rs`, 42 cells).

**Delete: it takes only what stands on the row, says only what is so, and a failed row stays marked** (delete4)

- **A Hole on a round face is asked about only when what goes makes the end it is measured
  from.** The bushing's foot Fillet, and its groove, now go without the grease Hole, which is
  measured from the free end: the Fillet alone goes at once and the part reads 48974.71 mm3,
  as with the Fillet suppressed; the groove goes with its own tool and nothing else. Where the
  end is made by what goes, the bar names it: "Hole 2 is measured from the end of its round
  face that Fillet 1 makes". The end is read on the part as the window last built it; a
  Fillet or Chamfer on the edge between the Hole's face and that end counts as making it.
- **"Delete ... only" is offered wherever it can be taken**: what stood on the row stays, and
  fails with its reason or is measured again. It is withheld only where the file could not
  hold what is left (a feature without the body it is built on, a repeat without its seed),
  and the bar then says why: "Box 1 cannot go alone: Cut 1 is built on it". In the table of
  every route, 76 of the 186 built cells withhold it, each for that reason (37 of them "Cut 1
  is built on it").
- **A lost curve's repair is named as it is where you are.** A sketch on a plane says "click the
  lost curve, then press Delete to remove it"; a sketch on a face also names Release Reference
  and Replace Reference, which its toolbar has. The Hole whose sketch failed, the sketch's own
  row and Edit Sketch all build their words from the same list of repairs.
- **A failed row stays marked as long as it fails**: "Rib 1 (failed)" no longer loses its mark
  when the Hole after it was selected and a sketch was edited and finished with nothing
  changed; the mark and the words a selected row shows read one record. Selecting "Hole 1
  (failed)" says why Hole 1 failed, and stays so: the Rib's failure is not said over it.
- **A receipt says what went and what it took**: "Removed Cut 1 with its tool Extrude 2,
  Sketch 2", without "Hole 2 stays"; "Removed Mirror 1"; "Deleted 3 rows: Part 2 (Loft 1),
  Sketch 3 and Sketch 4", naming the part a Loft took with it. It stays on the status, by
  the one rule for a receipt (holes6): a build's notice ("Cut 1: The cut removes no
  material") follows it and never takes its place.
- Deleting a sketch's last lost curve leaves a file that opens as the bytes it was saved as.
- Held by the designer's bushing, plate, block and Loft as documents
  (`crates/model/tests/delete_designer_parts.rs`), by the table of every route, whose cells
  after "only" now check that the file saves and opens and that a failed row names only a
  repair its sketch offers, and by a table of the five ways the window builds a part again
  with nothing changed, for each kind of failed row (`app/src/history/failed_marks.rs`).

**Trim cuts wherever two curves meet, changes only the curve clicked, and keeps what is
still true** (trim2, from by-hand session 9's first finding; rounds after reviews T and Y)

- Trim cuts where a line touches a circle or an arc at a tangent point, where two rounds
  touch, where another curve's end lies on the curve, and where two ends meet, as well as at
  a crossing. A meeting is a place both drawn curves pass through, between their ends: a
  Point on or a Tangent says which point it is and that curves a hair apart there meet, but
  never makes a meeting on a curve's extension. A centreline or other construction curve
  cuts as a drawn curve does and is never cut itself; clicked, Trim says so. The sketch's
  own axes do not cut. The curve nearest the pointer is the curve clicked, whatever its
  kind, a free-standing point included: a click on a centreline beside a drawn line, or on
  a point above one, is refused in the model's words and cuts nothing (finding 3; before this
  repair it cut the line). Delete pressed while Trim is armed ends Trim and says so (finding 7).
- Only the curve clicked changes. The curve it is cut against stays one curve, with its
  length, its Parallel and all its relations and dimensions; the new end is tied to it by
  its own end where they meet at its end, or by a Point on it. Its overhang goes when it is
  clicked. The keyhole is two clicks in either order; the designer's lever is two clicks on
  the circles' inner pieces: one closed outline of 2514.416 mm2, fully constrained.
- Trim moves no relation onto a curve it did not cut. The pieces of one cut are tied to
  each other as it is made (a line's pieces stay on one line, a circle's on one circle, a
  Horizontal or Vertical line's pieces stay so, a diameter stays a diameter), and a new end
  is tied to what it was cut against. A curve that goes whole takes its relations and
  dimensions with it and the receipt names each; a curve beside it keeps exactly what it
  had, and if that leaves it freer the receipt says so ("Arc 2 is no longer held by Equal:
  Arc 1, Arc 2."). A designer who wants a dimension of a piece that went on its neighbour
  puts it there again. Trim joins nothing it did not cut: three lines that merely start at
  one place stay three free lines when one is trimmed away (finding 4; they were welded).
  A new end is tied once, to one curve: where several curves pass through the place it was
  cut, to the one drawn first, and the receipt says so ("Its new end where Line 2 and Line 3
  and Line 4 meet is held on Line 2 only"); the others keep the freedoms they had (review Y,
  finding 2: three crossing lines were made concurrent). A relation the cut did not make is
  written back field for field, whatever else the Trim does: a Tangent at a point the person
  made at the joint of a line and an arc stays one when an unrelated line is trimmed
  (review Y, finding 1: it was saved as a plain Tangent). A relation the cut writes again,
  such as a T's Point on once the line under it is cut, keeps its id and is not listed as
  removed (finding 6). A one-step drag of a Tangent's own point at two circles goes wherever
  the figure can follow (finding 3: the drag solver's first move could stop short).
  The lever, a slot and a belt round two unequal circles keep all four tangents through a
  change of size and distance, with their areas as worked by hand.
- A cut at a touch is saved as a Tangent at a point, file version 45 (43 was this branch's own
  while it was developed apart; no released build wrote it, it stays refused, and the
  branch's earlier files with it), and the Tangent
  command makes it too when the point is clicked first, then the two curves. It holds all
  that it says by itself: the point on the first curve, the point on the second, and one
  direction there. No other relation has to stay for it to be true, so deleting a Point on,
  a typed distance of 0, a deleted point, Replace Reference, a drag or an Undo cannot leave
  a Tangent across a gap: the edit holds the point on both curves, or is refused in the
  solver's words with the saved file unchanged (review T's second replay, findings 1 and 6).
  Older files are read and solved exactly as before: every saved file in the fixtures, the
  gate's parts, the samples and the by-hand and review folders, and a table of 288 sketches
  made through the commands, open with the same points, freedoms and redundant list as
  before this repair, and save the same bytes.
- The receipt names what was trimmed and every relation that went, with the true reason
  ("Point 4 and Point 6 met where the cut is and are now one point"), and a Sketch Row or
  Ring the cut ends, with which of its curves its ties still place, as the sketch holds them
  ("Sketch Row 1 is no longer a row that can be edited: its ties still fully place Line 1
  and Line 3. Line 2 is no longer fully placed by them"). A circle met at one place only is
  not cut.

**What failed is said whichever answer comes first** (refreshflake; decisions N-125, N-128, N-130)

- With a part rolled back and a feature below the bar failing (the designer's bracket,
  rolled back at Cut 1, Chamfer 1 typed 15 mm), the status named the failed feature only if
  one of two answers from the background happened to arrive before the other; in the other
  order it settled on "Size 15 mm" alone while the tree marked "Chamfer 1 (failed)". On a
  busy machine that order came often enough to turn one of this release's own tests red
  (decision N-125). The body shown in a rolled-back part's place now speaks for the part:
  "Size 15 mm. Chamfer 1 failed and is left out. Every other feature before Cut 1 is
  built".
- Two more faults of the same kind, seen once the answers could be held and let through in
  a chosen order: a sketch that the part's own history had built was said to fail when
  its answer came after that history; and a part that could not build was summed up twice
  with two counts ("Extrude 1 failed. 12 features wait for it. Extrude 1 failed. 11 ...").
  Each is now said once.
- Held by tables that take a round's answers in five orders of their kinds
  (`app/src/refresh/tests/orders.rs`), for the bracket rolled back and not, two failures, a
  first solid that cannot build and a satellite on a face: the same settled status and
  tree in every order, every row the tree marks failed named once. The review took the
  same rounds one message at a time as well (104 runs, none differing); those orders join
  the tables in the next release. The three refresh tests no longer depend on the clock.
- **With one part failing.** When two parts fail in one edit and another answer is taken
  between their two histories, the status can still name only the second (the tree marks
  both); see Known problems.

**A cut that goes through ends clear of the part** (through1, from by-hand session 10;
decision N-128)

- A cut made Through All reads its true volume on a part of any size. It went past the face
  it leaves by 1e-6 of the part's largest coordinate: 0.00002 mm on a 20 mm part, inside the
  geometry kernel's tolerance for two faces being one. Since this release builds a cut going
  into the part as an exact half turn ("The digits a body can bear", above), the kernel took
  the cut's end for the part's face and left the cut's walls ending 0.00002 mm below it. The
  designer's 40 x 20 x 30 box with a 2 x 22 slot read 23119.999 mm3 for 23120, and a
  cylinder of radius 15 and height 20 with the same slot 13257.166 for 13257.167; both now
  read their hand figures. Every end the program is free to place (Through All, Through All
  both ways, an Up to Next that leaves by the part's last face, and an Up to Face on a slanted
  face before it is trimmed to that face) now goes past by a thousand times the kernel's
  tolerance for a part of that size: 0.01 mm on a part up to 500 mm, 0.1 mm up to 50000 mm
  and 1 mm beyond (parts of that size are outside the range the kernel builds exact).
- Held by a table of 2871 cells built through the document's commands
  (`crates/model/tests/through_ends.rs`): the part's size from 0.5 to 5000 mm; a box about the
  origin, a box away from it, a cylinder from a sketch and a box with a pocket in the face the
  cut leaves by; a slot, a rectangle and a circle; from each of the six faces; Through All,
  both ways, Blind to the far face, Up to Next, and a Hole Through All from a flat and from a
  round face. Each cell checks on the display worker's final answer that the body is exact,
  its volume, area and walls are the hand figures within the body's own bound, and its box
  does not reach past the part. The candidate before this repair failed 710 of them: 60 at
  0.5 mm, 96 at 1, 96 at 2, 126 at 5, 126 at 10, 126 at 15, 80 at 20 and none from 25 up;
  235 Through All, 240 both ways, 235 Up to Next, none Blind or Hole. 168 cells the kernel
  does not build exact (parts of 2 mm and less with details of hundredths of a millimetre,
  and the Hole across the cylinder at 0.5 and 5000 mm) are held to the bound each body states
  for its volume and to the part's box; 48 Up to Next cuts on parts of 0.5 to 2 mm are refused
  in words ("The exact build could not verify the Up to Next cut."). Both counts are asserted.
  The box with a pocket meets the fault in none of its cells: every outline lies inside the
  pocket, and no cut leaves by the exit face itself.

**A repeat over a row that made nothing repeats nothing** (seedoff, from the review of the
whole; decisions N-127, N-129, N-131)

- With a Hole switched off (Suppress), a Mirror or a pattern that stood on that Hole's own
  Mirror or pattern cut an image of another feature of the part: the one made before the
  Hole. The fifth by-hand session's enclosure (Hole 1, Mirror 1 of it, Mirror 2 of Mirror 1)
  with Hole 1 suppressed read "Mirror 2 (2 of 2 cut)" and 78150.489 mm3 for 78209.394: the
  extra cut was an image of the floor's Ø5 hole. A Mirror on a reference plane did it one
  row up; a Cut or a boss as the seed did it as a Hole did; and with a repeat switched off
  in the middle of a chain of three, a row above it repeated the seed again. None of this
  was in a tag: it came into this release's own candidate with its repair of Circular
  Pattern's axis, the review of the whole found it, and the tag waited (decision N-127).
  v0.34 builds every one of these parts as they are built now.
- The rule is one, at any depth and by any route: a Mirror or a pattern of a feature
  repeats what the row below it made. A row that is switched off, or left out because it
  failed, made nothing; a repeat on a row that made nothing makes nothing, hands the part
  on as it got it, and reads its bare name with no count. So nothing above the first
  switched-off row of a chain repeats, as what stands on a suppressed feature is
  suppressed with it in SolidWorks.
- Both sides of the seam hold it, each alone: the document names to the geometry the seed
  of each chain, and the geometry repeats under a placement only that seed's own feature.
- Held by a table of 2,079 cells built through the document's commands
  (`crates/model/tests/seed_off.rs`: six kinds of seed, nine routes, chains of one to three
  repeats, each row and pair of rows switched off, six features under the seed, none of
  the seed's own volume), each asserting the exact body against a hand figure, the rows'
  words, and that the file reopens to the same bytes and comes back byte for byte when
  everything is switched on again; and by the review's 47 files and the enclosure. On the
  candidate 498 of the cells fail.

**Known problems**

- **Found before the tag and not repaired in it** (each leads the next point release):
  - *A sketch calls an edge of the part "gone" that is on the screen* (the tenth by-hand
    session's worst finding). On a link whose bosses and window take their centres from
    the web's rims: in the web's sketch, delete one tangent line and draw it again with
    its Tangents (the same outline, the same area): on Finish the two bosses' sketches
    and the window's fail, "Extrude 1 edge (Arc 1 / top) is gone", and eleven rows fail
    or wait behind them, though the arcs were not touched. "Delete Union 1 only" on the
    same part: the window's sketch fails with the same words while the rim is there, and
    the bar had named only Hole 1 and Chamfer 1 as what would fail; Replace Reference
    onto the rim repairs it. A web's end made larger than its boss does the same until
    the boss is made to match. Undo brings everything back each time. Whether v0.34 does
    the same is not yet known; its cause is looked for first in the next point release.
  - *A Blind cut typed to within 0.00002 mm past the far face keeps its walls to that depth*
    (kernel fault 6, kept in `vendor/csg_brep_model/tests/kernel_faults.rs`): on the
    designer's 40 x 20 x 30 box, a slot Blind 20.00002 deep reads 23119.99912 for 23120
    and its box reaches 0.00002 below the part; 20.00003 reads right. From 20.000005 to
    20.00001 the body is wrong in the same way and the window still writes 23120 (review
    AC). Type the far face's depth exactly, or use Through All.
  - *After a suppressed Hole is switched on again the status does not add the repeats'
    restored counts* ("Hole 1 enabled"), though after a Mirror is switched on it does
    ("Mirror 1 enabled. Mirror 1: 2 of 2 holes cut"). The rows show the counts either way.
  - *Up to Next is refused on a part half a millimetre across with a pocket beside the
    cut*: "Up to Next would change the side of Extrude 1 along Line 4 beyond the first
    wall. Choose Blind or Up to Face." The cut is a good one; the check is too careful
    (six cells of a table kept for the next release; before this release the same).
  - *The Edges panel adds up one piece of a rim.* Where the kernel holds a round rim in two
    pieces (a clamp ring's rim, split by its slit), "Picked: 2 edges, 60.829 mm in all" is
    said of two rims that are 121.66 mm, and one rim reads 14.706 mm. The Fillet or
    Chamfer itself takes the whole rim and the volume is right. v0.34 says the same.
  - *Tangent, the line clicked first, on a line drawn exactly tangent with its end on the
    circle, is refused as "redundant" when no Tangent holds*; the next clicks are then out
    of step and can tie two circles. Click the point first, then the line and the circle.
    v0.34 does the same.
  - *When two parts fail in one edit, the status can name only one of them* (the tree
    marks both rows): it depends on whether another answer from the background is taken
    between the two parts' own. Seen where the tests let the answers through one at a
    time, not on the window (review AD; decision N-130). Where two parts each fail at
    their first feature, the status can give one part's failure with the other's count
    of waiting rows ("Extrude 4 failed. 11 features wait for it" while twelve rows wait
    for Extrude 1) and not name the first at all (found in the tests of the next round).
    The repair for one failing part is in this release ("What failed is said whichever
    answer comes first"); this is its next round.
  - *The designer's lever reads its volume wrong in the third decimal at some sizes, and at
    a web radius of 17.03 or 17.125 loses a sketch and a hole* (29472.409 for 29786.568):
    a point that two relations put at one place is solved and stored as two places a hair
    apart. The repair (decision N-119) was not reviewed clean by the cut.
  - *A STEP export can be refused by its own read-back check* on a body with a plane ring
    whose coordinates carry noise of 1e-9 mm (the lever whose last Fillet failed: "tessellating
    face 10: 128 of 255 boundary edges did not survive triangulation"). The file itself is
    right; the fault is the reader's. The words then blame the Fillet.
  - *`solid --help`, or any flag the program does not know, opens a window* and prints no
    usage. The forms are `solid [file]`, `solid --export-step out.step part.solid` and
    `solid --export-stl out.stl part.solid`.
  - *After a Delete, an Undo or a Redo, a build's notice that was already true is said
    again after the receipt* ("Removed Fillet 1. Cut 1: The cut removes no material"), and
    can read as the consequence of what was just done.
  - *A Circular Pattern's axis cannot be a round face or a rim that a later feature has
    split.* On a bushing whose bore a groove cuts, clicking the bore answers "Pattern: the
    side of Revolve 1 along Line 8, the piece beside the side of Revolve 2 along Line 4
    has split. Choose X, Y or Z in Axis, or recreate the pattern with another pick",
    though no pattern was made and there is no Axis field to choose in; a flange's rim
    answers "... is gone". A face or rim that nothing has split works, and so do X, Y, Z.
  - *Mirror takes one feature.* With a Hole and its Linear Pattern both selected it
    answers "For Mirror, select a part of its own", which does not say why, and its Plane
    field has no list (type Front, Top or Right). Mirror the pattern's row alone.
  - *Fillet pressed with a part selected is refused at the 2 mm it offers, and the tool
    ends*, where 2 mm does not fit every edge: the radius cannot be lowered there. Press
    Fillet with nothing selected, type the radius, then pick the part.
  - *An Extrude or a Revolve from a sketch on a base plane makes a part of its own, also
    where it stands on a part*; Union joins them (select the part, Shift-click the new
    one). A sketch on a face joins its part by itself. So in every version so far; it is
    the first thing a SolidWorks user trips on here, and the next new command (decision
    N-133).
  - *Two designers' parts cannot be exported to STEP*: the link, and the lever with its
    boss changed, each with a fillet at the foot of a boss that the web's sides cut off.
    The export's own read-back refuses them ("... face #1346: a boundary edge lies off
    its surface. Nothing of it was written"), and the words name the part's last feature
    ("Left out Chamfer 1") though the whole part is left out. The kernel fits that edge
    0.000024 mm off the fillet, in a file that states 0.00001.
  - *A keyhole whose slot's lines run on into the circle takes four clicks of Trim, not
    two*: the two overhangs are pieces of their own. The outline and its area come out
    right.
  - *Small, from the same session:* Sketch on Face does not work command first (press it
    again after the face); a Chamfer's panel counts 5 edges where the chain it takes has
    8; Edit Sketch says "Fully constrained" of a sketch whose curves are lost; a Mirror's
    "left out" sentences are said again in every later status; with one freedom left
    along an axis, a drag's words say "Arc 1 can still turn about its centre".
- **Trim: two ends held by a Coincident are still two ends to the outline finder.** Where
  a trim leaves an end a hair from another curve's end with only a Coincident (or two Point
  on relations) between them, the outline stays open at that place and Extrude refuses the
  sketch (review T, finding 6; the same before this repair). On a sketch drawn so, delete
  the chords before trimming either circle: the designer's lever then gives one closed
  outline of 2514.416 mm2 in two clicks. Trimming the circles first, then the chords,
  leaves four open ends.
- **Trim: a dimension that a cut makes redundant is not named as such.** Trimming a circle
  between two fixed cutter ends fixes its radius; its diameter is then a redundant driver
  but the sketch reports none redundant, and a changed diameter is refused as a conflict
  (finding 11).
- **A long receipt is cut off at the right edge of the status line** at the usual window
  width; the whole text is in the window's accessibility tree (finding 13).
- **Replace Reference names a dimension, not the Tangent, when a Tangent at a point stops
  it** (review Y, finding 5): the refusal is right, but it reads "while holding Diameter 1 =
  6 mm"; the words are older than this repair and list the dimensions only.
- **A one-step drag at a plain Tangent of two circles held by two Point on can stop short**
  where the figure could follow (as before this repair; the window's drag comes in small steps and
  goes). The Tangent at a point retries in smaller steps; the plain Tangent does not yet.
- **A drag of the point of a Tangent at a point between two circles (or a circle and a
  line) can end with the curves touching on the other side**: the small circle inside the
  large one, or the circle's centre across the line. Every relation still holds and Undo
  gives the sketch back. (Before this repair such a drag was refused.) (Review Y's replay, finding 1.)
- **In a sketch that holds such a Tangent between two rounds, a drag that cannot be made in
  one move is tried in smaller moves, and where it ends can depend on the path of the
  pointer**, not only on where the pointer stops (replay, finding 3).
- **A Trim at a place where several curves cross ties the new end to one of them, the one
  drawn first; the receipt names it. Deleting that curve later frees the end, and nothing
  says so** (replay, finding 4).
- **Files saved by trim2 while it was developed apart** (file version 43, before another piece
  took 44) are refused: "This version of Solid does not read file version 43" (review Y,
  finding 4). No released build wrote them.

- Where the engine finds no straight normal section across the face beside the edge (a
  boss on a sloping face, whose foot is an ellipse; a boss on a round face), the row gives
  the kernel's sentence and its width, not the engine's: a 3 mm fillet at the foot of a
  Ø10 boss on a plate sloping 10° reads "... a face beside the selected edges is 1.041232
  mm wide, narrower than that ...", which is true (7 − (5 + 5 sin 10°)/cos 10°), but does
  not say which face or that it is a wall.
- With the lever's boss 1e-9 to 1e-6 mm off the web end's centre across the web, or 1e-8 mm
  and more towards the small end, the kernel can refuse the foot fillet with a bare
  status and no words of its own. The row then reads "The exact kernel could not make
  this 3 mm fillet." and the kernel's status goes to the log: true, but it does not say
  why. The designer's sketch leaves 8e-11 mm along the web, which builds.
- Unedited version-41 files from the first fillet review retain their original bytes.
  The old reader can report two lost edges on those files. For these review files,
  let the exact build finish before editing so the saved edit includes the version-44 names.

- A menu command that ends an open tool does not say that the tool was cancelled: Sketch on
  Face, Hole, Shell and Plane from a face's menu, and Edit Edges from a row's menu, end the
  open tool and start their own without "... cancelled" in the status (the replay of the
  picks piece, R1). The tool does end, and the selection is what it was.
- While Plane waits for its second face, Return typed in a Properties field goes to Plane
  and not to the field; Return and then Escape clears the selection (R2; the same before
  this piece).
- **A cut closer than 2e-5 mm to a face of the part is made one with it, its sliver dropped
  without a word** (two bores 1.5e-5 apart: the part with one bore). That is the kernel's
  intersection tolerance, twice its 1e-5; a cut 3e-5 from a face on a slant to the bore's
  seam loses a tenth of its sliver where the seam's vertex lies within it. Some cuts between
  2e-4 and 2e-3 mm from a face of a bore of radius 50 or 500 are refused ("the boolean bounds
  are inconsistent"), which does not say the distance. Kept, ignored, in
  `kernel_close_faces.rs`.

- **Where a round face is cut by a round face, the edge is a curve fitted 2.3e-6 mm off both
  surfaces, within the kernel's 1e-5, and the STEP file carries it** (a hole across a
  cylinder, `cap.solid`; a pattern through a torus, `knob2.solid`, 1.6e-6). The kernel fits
  the intersection to half its own tolerance; the volume of a cylinder r 10 drilled r 2 along z is 2.9e-4 mm3 high, along x
  4e-8, because its integral is of z n_z. A plane through a cone is fitted too (a single cubic,
  7.4e-8 mm off on the clamp's chamfered slit), not written as a hyperbola. Not repaired in
  kernel1; the cases are kept, ignored, in `kernel_faults.rs`.

- **A fillet at the foot of a boss whose side cuts into the web's side, or stands off it, by
  4e-11 mm or more is refused, or built with a cusp in a curve** (a boss of radius 30 on a web
  with ends 5 and 10 mm, 60 apart, its axis 1e-10 mm towards the small end: "cannot end at
  (12.500, 27.272, 4.000), where the selected edge ends"). The side's plane meets the boss
  along two lines a few hundredths of a micrometre apart, or misses it, and the corner's edge
  down the side is not found. The app's sketch leaves 8e-11 mm, which builds today on the
  designer's lever; kept, ignored, in `kernel_tangent_end.rs` (kernel2). **A part drawn
  wholly in the app meets it**: the tenth by-hand session's link (bosses of 50 on a web 6
  thick, 140 between centres) refuses a 2 mm fillet at the boss's foot ("cannot end at
  (2.321, -3.000, 24.892), where the selected edge ends") where 2.5 and 3 mm build; the
  words then offer Use Pick, which is no repair. Use a slightly larger fillet.
- **The designer's lever with a boss of radius 16.5 reads 32847.968 mm3 for 32,847.973** (5.4e-3
  under; every other size within 6e-4). The same body built by the kernel from its exact
  sizes reads 32847.973; the document's is the one the app's sketch gives. Not changed by
  kernel2, not explained.
- **Six levers of the table build to their figure but fail the kernel's own check of a curve**:
  in four, the rail circle on the boss, its arc starting 2.4e-6 degrees short of a quarter
  turn where parallel sides meet it, has its B-spline form 1.6e-7 mm off its arc (the check
  allows 1.5e-9; the arc ends where kernel2's fillet ends, 8e-7 mm from the exact tangent
  point, within the fillet's 4e-5); in two, a fitted curve has coincident control points or a
  cusp, also with the opposite-rail repair taken out. Listed in `kernel_tangent_end.rs`.
- **One half of a tangent chain picked is refused** ("cannot end at ..., where the selected
  edge runs on smoothly into an edge that is not selected (select that edge too)"): the kernel
  ends a fillet only where a face or an edge stops it. The app picks the whole chain.

- Measure from a set screw's rim to a hub's end: on two hubs made to the designer's account
  the window measured the nearest distance between the rim and the end, "about 5.35" for a
  rim of 3.3 at 7 from the end, and named both things. The "about 15 to an axis" was not
  reproduced and was not tried on the designer's own part, which is among the eighth
  session's parts (`docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid`).
  Nothing in Measure was changed.
- The question on closing with unsaved changes does not name the document yet.
- Delete pressed on a part whose exact body is not drawn yet asks about every Hole on a round
  face under the row, with "measured from an end of a round face that what goes may make":
  which end it is measured from is read on the built part. "Only" then keeps the Hole, measured
  from the end that is there.
- A Hole whose sketch failed still adds "Press Use Pick, then click the new flat face" to its
  reason; Use Pick is in its panel, but it moves the Hole to another face, it does not repair
  the sketch. Finish Sketch on a sketch whose curve is lost says "Sketch 4: 2 points. Hole 1
  drills at each" while the sketch still fails.
- Left out and said, though it would cut: an Up to Next copy whose profile meets a wall again
  before it clears the first (over a smaller hole on a hub, its words quote why), and an Up to
  Next point of a sketch whose axis meets no face (over a narrower hole or the plate's edge:
  "Up to Next has no wall to start from"). A Mirror with only such a copy says it "makes
  nothing", which is not the whole truth.
- Not in the table: a copy partly over a hole beside its axis, on a thin wall, or with only its
  rim in material (checked by the reviewer by hand).
- A counterbored or countersunk copy whose whole seat is on the face but whose axis is over a
  narrower hole is left out (said so, as a known limit), though it would cut.
- Two points of a sketch at one place are one point (review F, finding 5): a Hole at them
  drills one hole and says nothing of the second point.
- A Hole of one entry that lands in an existing hole keeps its old words ("the drill centre
  misses its cylindrical face", "Up to Next finds no void").
- A 0.5 mm Hole through a cylinder of radius 1000 still builds approximate where the same Cut
  is exact (review J2, N2): not looked into.
- A Hole that leaves the part in two pieces says nothing; a cut does.
- A part with two bores that cross, or with a chamfer or a fillet that another cut
  interrupts, is written to one decimal (two before): the kernel's own measure of such a
  body is off in the third. Plain bores, turned parts and plates keep three.
- The clamp with a chamfer cut by the slit, after the designer's whole change (bore 24,
  height 40, width 56), reads 51127.8 in the part and 51127.7 opened from
  its own STEP file: both within a step of the true 51,127.749, but not the same digit. The
  file is measured exactly on import; the part, by the kernel, is not.
- A STEP file v0.34 wrote of a part cut downward with a chamfer on its round edge still does
  not import: export it again.
- The bar does not say beforehand that a later feature with no reference to the deleted row
  will fail (the plate's Rib, which had nothing to reach once the bosses were gone): that is
  known only by building the part without the row, which the bar does not do.
- A radius to the sketch's own Vertical axis reads "Distance" in the list of dimensions
  while its panel shows "Measure as: Radius".
- In one Line chain, two corners placed on the same edge of the part (one on the edge,
  one on its end) convert that edge into the sketch twice; the sketch solves as before.
- Within the snap's reach of a line's end a point goes to the end, as the status says: to
  tie a point to the line that close to its end, zoom in.
- Left out of Revolve Cut's piece: the same notice for a **Hole** that parts its part; Reverse for a Revolve Cut;
  a projected line offered in the axis list under its own words. A circle turned about a
  line is built from triangles, so a Revolve Cut of a circle over two parts cannot tell
  which it meets: it says so and asks for the part to be Shift-selected.
- A cut whose profile is over one part but whose depth passes through another behind it,
  or a sketch on one part's face that reaches over another, cuts the one part only.
- An ordinary line drawn in the sketch, also one drawn along a projected edge, is taken as
  the axis without a question when it is the only one. When a Revolve Cut's profile is on
  the far side of its axis the refusal says "Move the sketch onto the body" though it is
  on it.
- A Shell of a part that is already shelled is drawn, until its exact body arrives, as
  another body: a ball shelled 3 and then 1 reads "about 0 mm3" and stands at the origin
  where the part is at (0, 20, 0); the exact body, when it comes, is right (older than
  v0.34.1).
- A tool's picks are still kept in the selection while the tool is open (so that they are
  lit and the build reads them); the selection from before is put back when the tool ends.
  The class is held by a table of every tool, stage and exit (584 cells, by saved bytes),
  a document replaced while a tool is open among the exits.
- On a part whose exact body is never made (approximate to the end, or the mesh-only
  engine), Edges keeps saying it is checking the edges and no click changes them; the
  feature's own row says whether it failed.
- Where nothing is within the snap's reach, the grid can put a point on a place where three
  lines pass, untied, and the status names nothing (older than v0.34.1).
- A body built from triangles with every edge filleted is written coarsely: the facets'
  rows lean along the long edges where three fillets meet, and what they alone can stand off
  there is a hundred to three hundred times what they do ("about 24000" for 23,701.69). The
  same box shelled 1 or 2, at ten times its size, is written three places coarser than its
  triangles' own miss (8,000,000 for 7,826,430): true, but coarser than the rule's two
  places. A shelled ball, cylinder or torus is written to the ten or the hundred ("about
  360" for 365.794): the cavity's corners lie off the true surface by up to the wall times
  the square of the facets' lean, and that is held whole. The rule holds for a surface curved one way; a saddle (a torus's
  inner side) is not proved, only measured (the tori in the table).
- A value typed in the Sketch Row's fields (Count, Spacing, Direction) or in the section
  view's offset is not yet dropped when the panel's other control changes; they are applied
  together by Apply Row, and the section by its own Return. Rows a control adds (a Hole's
  bore rows after Kind, the second direction's rows) are tested only as they go away.
- Rows that name no dependency, and so drop a typed value at any change of their panel:
  a planar Hole's X and Y (or Edge 1 and 2), a sketch Hole's Points and Sketch rows, a
  primitive's sizes, a Shell's or Rib's thickness, a Plane's rows, a circular pattern's and a
  pattern along an edge or a cylinder's rows, and a sketch's point and outline fields.

**Architect's grade, given on 2026-12-06 at 08:27 on this release: 75 of 100** (90
passes; decision N-046). The grades before it: 76 on v0.34, 83 on v0.33.5, 85 on v0.33.1,
78 on v0.32, 72 on v0.30.6, 66 on v0.30.5.

| For | Points | What it lost them |
| --- | --- | --- |
| It does what it says | 19 of 25 (the tester's mark, on the candidate) | A link, a bearing cover and a slotted plate were finished and changed hard, every stage at its hand figure; but the fillet at a boss as wide as the web's end did not build "at every size" (the changed link at 2 mm), a Circular Pattern's axis cannot be a round face or rim that a later feature split, a keyhole took four clicks of Trim for two, and Mirror takes one feature |
| It tells the truth | 20 of 25 (the tester's mark, on the candidate) | About 40 volumes matched the hand figure to the last digit shown, resaves were byte for byte and no work was lost; but the Edges panel says 60.829 mm for two rims of 121.66, Through All wrote 23119.999 for 23120 (repaired since, and not marked again), and after one sketch line is redrawn or after "Delete ... only" the words call an edge "gone" that is on the screen |
| A SolidWorks user needs no guide | 13 of 20 (the tester's mark, on the candidate) | Two fewer than on v0.34: an Extrude from a sketch on a plane makes a part of its own to be joined by hand; redrawing one line of a sketch breaks every sketch that referred to the body; Tangent and Trim work in one order of clicks and not the other; a Hole cannot be tied to a pitch circle |
| The code can be kept | 16 of 20 | Each class repaired here is held by a table generated from the lists that define it (2,079 cells of repeats, 2,871 of cuts that go through, the orders of answers), three kernel faults were repaired in the kernel and no kernel type crossed the seam; but what the status says after a build is still put together from single slots and has needed a third round (two failing parts), the sketch's settle sits where a drag pays for it (decision N-132, not merged), and the engine reads the kernel's tolerance for itself |
| The record is honest | 7 of 10 | The tag waited for two faults its own reviews found, and every claim a reviewer corrected was corrected before the tag; but a decision of mine said a repair changes what released files build when it changes none (N-129, corrected by N-131), a commit of mine to the notes left `main` failing a test for three hours, and one branch was reviewed clean with a red test that nobody had run (N-130) |

Three days of repairs only repaired each way of losing work that the reviews of v0.34
had found (the tenth by-hand session lost none), and the grade did not move: the designer
built three parts they had not built before and met new everyday trips at about the rate
the old ones were repaired. What a designer reaches for first is not a repair. The next
batch finishes the repairs in work (v0.34.2), takes the designer's worst finding first (a
sketch that calls an edge gone), and then builds one new thing, alone and reviewed before
the next: an Extrude that joins the part it stands on (decision N-133).

**Used by hand after the tag** (the eleventh by-hand session, 2026-12-06 from 08:30 to
09:19, on the tagged build; the report, its parts and pictures are in
`docs/notes/2026-12-06/by-hand-11/`).

- **Its marks: 22 of 25, 21 of 25 and 13 of 20** (19, 20 and 13 on the candidate). "No,
  not yet without a guide": what trips a SolidWorks user first is now the sketcher. The
  grade above was given on the candidate's marks, before anyone had used the tagged
  build, and stays as given (one grade for a batch); on these marks it would read 79.
- **The three repairs the tag was held for hold on the window.** Through All from four
  faces of a box, both ways from a middle plane, a round cut and a Hole, on a cylinder
  and on parts 5, 2 and 800 mm across, Up to Next and Up to Face on a slanted face: each
  volume the hand figure (23120, 13257.167), each far side clean. The enclosure with its
  Hole switched off reads 77614.977 by hand, and a plate of the tester's own with the
  seed off and with the middle row off reads its hand figures; resaved byte for byte.
  The rolled-back bracket's sentence is word for word.
- **Two new parts were finished**, a hinge leaf (7636.894) and a stepped shaft
  (48083.4), each at its hand figure, changed hard (14324.39 and 70537.1 by hand),
  saved, reopened and resaved byte for byte, and written to STEP and read back at the
  same volume. About 45 volumes were worked by hand and all were right; no work was
  lost; a crash was recovered whole.
- **Two lines of the known problems above are no longer as written.** After a Hole is
  switched on the status now adds the next repeat's restored count ("Hole 1 enabled.
  Mirror 1: 2 of 2 holes cut"), but still not the counts of the repeats after it. And
  Mirror with one feature selected offers Front plane, Top plane and Right plane as
  buttons.
- **Found by it and not repaired:**
  - *"Showing X" names a row that has itself failed*: "Fillet 1 and Hole 1 failed.
    Showing Fillet 1"; "Extrude 2 and 2 other features failed. Showing Union 1" with
    Union 1 failed. The tree is right; the sentence is not.
  - *A chain of lines drawn by typed lengths gets no Horizontal or Vertical relations*
    on steps drawn square (a clicked line does). The session also reported that a click
    on a line that lies on an axis or under a dimension's label does nothing and says
    nothing; an engineer and a reviewer could not make that happen again in 56 tries on
    the same build (the session drove the window by scripted clicks), so it is not
    confirmed. A Dimension click on nothing did say nothing.
  - *Chamfer pressed while a new Box is still selected chamfers every edge at 1 mm at
    once* (the twin of Fillet with a part selected, above). Undo restores it.
  - *A sketch point cannot be made Coincident with an edge of the part*: the edge has to
    be brought in with Convert first, and the tie is then held by a number, so the
    intent is lost when the part changes.
  - *Undo of a sketch edit takes one press for each step of it*, and the first presses
    after a redraw change nothing that can be seen.
  - *True to the model, and said nowhere:* a Hole placed on an end face that a boss
    shares with the plate stays when the boss is switched off, and cuts the plate's
    edge; a keyway cut from a plane offset from a base plane does not follow the
    shaft's diameter and can end as a closed pocket inside it (there is no plane
    tangent to a round face).
  - Small ones: a typed depth of 20.00002 is shown as 20; a Hole across a cylinder shows
    180 in Angle while its sentence says 0; a Hole's panel, while the tool is open, says
    "The feature could not be identified" of a box's top; a Hole on a 2 mm part is
    refused at its default diameter with no way to set it first; "From end" shows six
    decimals of a click; a Hole or a Chamfer that is too large advises Use Pick; Reverse
    Direction is on the Union's row, not on the Extrude's where Depth is typed; a Mirror
    on a Plane is put in the tree above that Plane; the part's panel says "12 of 12
    holes cut" on a part with 14; for a second or two after an edit the repeats' rows
    drop their counts.

## v0.34 "Straight on the part" (2026-12-03)

- Click a cylindrical face and press **Hole**, or press **Hole** and click first. The drill
  goes square to the cylinder's axis, at the picked position. Change **From end** or
  **Angle** in Properties. **Other end** changes the datum while keeping the drill in
  place. Angle zero is local −Z of the face's maker projected perpendicular to the
  cylinder axis, or local +X if −Z is parallel. The view marks the zero ray and the drill.
- Simple and tapped Holes support **Blind**, **Up to Next** and **Through All**. The
  designer's M5 removes 173.608485 mm³ into the round bore, and 134.048105 mm³ into the
  keyway. A Hole follows the named cylinder as it is moved or resized. If the face is
  missing, the Hole reports it and the part continues from its input. Pick a new cylinder
  on the input and press **Replace Reference**. The two coordinates and the end choice
  save in file version 38.
- Circular Pattern about the cylinder's axis, Linear Pattern along it, and Mirror can
  repeat a cylindrical Hole in place in the history. An Up to Next copy finds its own
  stopping gap.
- Counterbores and countersinks need a flat seat. A cone, ball or torus uses Plane,
  Sketch on Face, Point, then Hole. Direct drilling from a bore's inside is left out.
  A spot face and picking a different face for the From end datum are left out.
- **Revolve Cut**, beside Revolve: a closed profile turned about an axis and removed from
  the part. Press it with the sketch selected, press it first and pick the sketch, or press
  it while the sketch is still open. It asks for its axis in Revolve's words and list (a
  centreline, a line picked in the sketch, the sketch's own axes). It cuts the part that
  Extrude Cut would cut for the same sketch: the part the sketch lies on, or the one part
  a sketch on a base plane meets; where it meets several, Shift-select the part. The
  designer's retaining-ring groove (journal 20, groove 1.5 wide and 18 at its bottom) now
  takes one sketch and one command: 60,879.877 mm³ before, 60,790.341 after.
- The tree reads **Cut 1**, with its **Revolve** and **Sketch** under it, as an Extrude
  Cut's does. **Angle** (360 by default) and **Axis** are edited on the Cut's row or on the
  Revolve's; Edit Sketch, Roll Back, Undo, Redo and Delete work as for an Extrude Cut. A
  cut across its axis, off the part, from an open sketch or over the whole part is refused
  and changes nothing.
- Files are unchanged: a Revolve Cut is a Cut of the part and a Revolve, which every
  file version holds.
- Left out: **Reverse** for a Revolve Cut (Revolve has no Reverse either; a partial angle
  turns one way from the sketch).

- **Delete with what is built on it.** Select a feature that others are built on and press
  Delete: a bar names everything that will go, in the tree's order, and asks, as in
  "Delete Cut 1 and what is built on it: Chamfer 1? Box 2 goes with them", with
  **Delete 3** (how many rows go) and **Cancel**. While it asks, the tree marks every row
  that would go; a long list names the first four and says how many more. Yes removes them
  all in one step: one Undo brings back every row with its name, place and values, and Redo
  removes them again. Cancel, Escape, or any other command while the bar asks deletes
  nothing. A view (Fit, the standard views) does not end the question. Where what is built
  on it only names its faces or edges, the bar also offers **Delete Cut 1 only**: Cut 1 goes
  alone and what named its faces stays, shown as failed with its reason, to be repaired.
- What counts as *built on*, read from every way one row stands on another (decision
  N-097): a feature on a body that is gone (so the first feature of a part takes the whole
  part; the bar says "That is all of Part 1, as Shift+Delete" only when it is); a feature
  that uses the deleted row as a tool or a sketch; a Pattern or Mirror of it; anything whose
  lasting name of a face or edge names a face the deleted rows made, the faces at an edge's
  ends included (also in another part: "Fillet 2 in Part 2"); a sketch on a face, a plane on
  a face, a "(fixed)" sketch or an edge projected into a sketch on a plane, when the body it
  was on is gone; a sketch or a Mirror on a deleted Plane; and a Hole on a round face when
  what goes comes between the face's maker and the Hole ("Hole 1 is measured from an end of
  a round face that what goes may make"). A Cut's or Union's tool goes with everything under
  it (a filleted cutter with its box), and the bar names each. A row selected with its own
  sketch goes with it. A feature that merely comes later stays and is rebuilt on what is
  left; if it no longer finds its place it shows as failed with its reason. Delete with
  nothing built on it, and Shift+Delete, work as before, without a question. Several
  selected rows ask once.
- What stays keeps its place in the world: the body that stays of an Intersect, or a sketch
  left by a Hole, keeps the pose it had. A finish taken out passes its body on, and a sketch,
  a plane or a projected edge that stood on the finish now stands on that body.
- **A Fillet's or a Chamfer's edges can be changed.** Select it: the panel shows how many
  edges it has and **Edges** (also **Edit Edges** in the row's menu). Press it: the view shows
  the part as it was just before the feature, with its edges lit. Click an edge to add it,
  a lit edge to take it away; the count follows each click, and what is under the pointer
  is named before the click. The last edge stays ("A Fillet needs an edge, so Fillet 1 keeps
  this one. Delete removes Fillet 1"). **Finish** or Return applies the new set as one edit
  that one Undo takes back; **Cancel Edges** or Escape keeps the feature as it was. The added
  edges keep lasting names as the first ones do. A set that cannot be built is applied and
  shows the Fillet as failed with its reason, and Undo takes it back. Two Fillets can now be
  made one: add the second one's edge to the first, then delete the second.
- Edges keeps the set by the lasting names the feature stores, from the first click to
  Finish, not by the numbers of the edges on screen: when the exact body replaces the
  preview while you choose, Finish applies what you chose, and Finish with nothing changed
  makes no edit and no Undo step.
- A Fillet or a Chamfer on every edge (made with nothing picked) shows "every edge" in the
  panel; Edges lights every edge it rounds and counts them. Taking one away makes it a list
  of the others, by name, and the status says so once: an edge the part gains later is then
  not rounded. Putting that edge back before Finish leaves it on every edge.
- An edge whose name is gone (its maker was deleted or moved away) is shown as lost: the
  count says "2 edges, 1 lost" and the status names it. It stays in the set exactly as it
  was saved, failing the feature, until **Take Away Lost** takes it out; it is never bound to
  another edge that lies where it was.
- After Finish the edit is over: a click or a key before the answer waits and is then an
  ordinary click or key, and another command always leaves Edges. Edges on a suppressed
  Fillet says "Unsuppress it, then press Edges"; while the part is rolled back it says
  "Roll Forward to the end of the part, then press Edges".
- A lit edge in an inside corner now shows (it was drawn under the faces that meet there).

**Known problems**

- Delete does not say beforehand which later features may fail: a feature that picked its
  edge or face as a point, without a lasting name, cannot be told apart until it is rebuilt.
- The sketch of a Hole at sketch points or of a Rib stays as a loose sketch when its feature
  is taken out of a part that stays (rule since v0.34.1, with the question or without).
- A Hole on a round face is named whenever a feature between the face's maker and the Hole
  goes, also when that feature makes neither end (which end it makes is known only after a
  build), and **Delete ... only** is then not offered: the Hole would be measured from
  another end and move.
- Edges is refused while a part is rolled back or the feature is suppressed. A Shell's
  faces cannot be changed this way yet, and a feature cannot be dragged in the tree.
- Which edges "every edge" lights is the sharp edges of the body as drawn; the kernel rounds
  its own list of every edge. The two agree on a block (a test holds it, Fillet and
  Chamfer); other parts are not yet tried.
- Not yet tried by a test: Edges on a Fillet along a Hole's rim and on a Fillet that a
  Mirror or a Pattern repeats; Delete of a sketch that a Hole drills at the points of, and
  Delete of a row whose edge a sketch in another part converted.
- The demo's steps 5 and 6 run on a block with a keyway, not on the hub of steps 1 to 4.

**Held back twice before its tag** (decisions N-095 and N-097). Two passes of a review by
an engineer who wrote none of it found sixteen and then twenty-two faults in this
version and in the repairs before it; five of the second pass's were loss of work, in
Delete, in Edges and in a tool's picks. Each went back to the engineer who wrote the
code. They are repaired in this build (v0.33.12 to v0.33.19 below, and the second rounds
of Delete and Edges described above), except what is listed as known here and under
those entries. The release check on the tagged tree: 34 demo scripts, each judged by
its exit status and its last line; 2,097 tests passed and none failed (8 ignored); this
version's demo four more times; the solver comparison (690 passed); the table of
volumes (38 bodies as recorded). A third pass of that review, a second pass of the
other review and the eighth by-hand session then ran on this tag (decision N-098). What
they found is below, under "Found after the tag".

- Known, from the first pass: at the start of a round some rows inside a part have no
  "(checking)" yet. Tried and undone (v0.33.18): "(checking)" in the row's name keeps a
  script's press from finding the row while it builds (`demos/v0.11.sh`), and a note
  under every such row pushes the last rows out of the tree's view (`demos/v0.6.sh`,
  `v0.27.sh`).

**Found after the tag** (2026-12-03, in the two hours after it; decisions N-099, N-100).
The reviewer's verdict was "withdraw v0.34". The tag stays, because a tag here marks a
tree that passed its release check and history is not rewritten; but this is what v0.34
does, and v0.34.1 is its repair. Every fault the earlier passes found replays as
repaired.

- **A way to lose work.** Delete a Loft or a Sweep: its sketches go with it and the status
  names only the feature. One Undo brings them back. (The two ways by leaving Plane or
  Revolve's axis question and pressing Delete are repaired in v0.34.1.)
- **A wrong part with nothing said.** Revolve Cut on a sketch drawn on a base plane over
  the part is refused until the part is Shift-selected, and then turns the profile about
  a projection of the part's edge without asking for the axis. Deleting a cutter that is
  nested in another cutter's branch moves a Hole on a round face (4 mm in the reviewer's
  case) without naming it. "Delete ... only" on a boss's Union leaves the part with no
  body, the bosses still drawn, and no repair that works but Undo. In Edges, on a part
  just resized, an edge can be called lost while only the preview is drawn, and Take Away
  Lost then removes a good edge; a Finish while the body is approximate can drop the
  lasting name of an edge that was not touched.
- **Numbers written to a digit that is not true.** Two crossed 32 mm drills in a 160 x 80
  x 120 block read 1,364,825.883 where 1,364,825.881 is right; a plain 20 mm bore reads
  44,575.223 for 44,575.222; a 1 mm chamfer on a bore's rim that a slit interrupts is
  0.013 from the hand figure, and the STEP file exported from that part is refused on
  import ("a boundary edge lies off its surface"). The other way round, a large thin
  plate is written to the nearest 10 mm3 where it is known to 0.001.
- After a Revolve Cut about the sketch's own Horizontal axis, the sketch cannot be
  edited ("Duplicate point 5") until the file is opened again.
- A cylinder's outline seen from the side cannot be picked in a sketch, so a groove
  cannot be tied to a rim; a cut that leaves the part in two pieces says nothing (as
  listed above). There is no Collinear. Plane takes a second face only with Shift.
- A Circular Pattern of an Up to Next Hole fails when a copy lands on a hole that is
  already there, and gives a reason that is not true. Edges says "2 edges, 2 lost" on a
  Chamfer that is built, after its bore was resized. The status can
  count fewer waiting features than the tree shows when the wait crosses parts; two parts
  can end with the same heading. A typed depth with End then changed puts End back to
  Blind on Return. A feasible typed dimension is sometimes refused as conflicting.
- The guards on the code (`tests::clocks`, `tests::seam`, `tests::temp_places`) still
  pass spellings a reviewer wrote to get past them (an import under another name, a raw
  identifier, an escape with an underscore), and a demo's helper that reports success
  early ends the demo as passed. These are not repaired further: see
  `docs/ARCHITECTURE.md` for what the guards hold.

**Architect's grade, given on 2026-12-03 at 19:30 on this release: 76 of 100** (90
passes; decision N-046). The grades before it: 83 on v0.33.5, 85 on v0.33.1, 78 on v0.32,
72 on v0.30.6, 66 on v0.30.5.

| For | Points | What it lost them |
| --- | --- | --- |
| It does what it says | 21 of 25 (the tester's mark) | Three new parts were finished and changed hard, and every item of the seventh session is repaired; but Revolve Cut, "Delete ... only", a Circular Pattern of an Up to Next Hole and one STEP round trip failed |
| It tells the truth | 18 of 25 (the tester's mark) | About 25 of 30 volumes were right to every digit; a groove cut about the wrong axis, deleted bosses still drawn, a chamfer 0.013 off, a bore's last digit, edges called lost that are built |
| A SolidWorks user needs no guide | 15 of 20 (the tester's mark) | Stopped by Revolve Cut, by a cylinder's outline that cannot be picked, by Plane's second face, by a sketch whose reference is gone and cannot be repaired |
| The code can be kept | 16 of 20 | No kernel type crossed the seam and the Codex-written repairs stand as classes; but a tool's picks, Delete's dependencies and Edges' names were each repaired by the case for the third time, and two questions have two answers in the code (which part a cut cuts; whether an edge is found) |
| The record is honest | 6 of 10 | Five claims of this entry did not hold by hand; the architecture's paragraph on the guards claimed more than they check; and the tag was given ninety minutes before a review found three ways to lose work |

The grade fell for the second batch running. Each of v0.34's four new commands was
built in one night beside the others and brought faults of its own at about the rate the
older ones were repaired. The next batch is repairs only (decision N-099).

## v0.33.19: a refused pick selects nothing (2026-12-03)

- **A pick a tool refuses selects nothing.** Press Hole and click inside an existing bore:
  the Hole tool says why it cannot drill there, and nothing is selected, so Delete pressed
  next deletes nothing. Before, the existing Hole was selected and Delete removed it. The
  same holds for a face Plane refuses (a face that is not flat is refused at the click) and
  a sketch Revolve refuses.
- When you leave a tool, by Escape or by another command, what stays selected is only what
  the tool made while it was open (the Holes the Hole tool drilled), never what was there
  before.
- A pattern says how many copies of the feature it made, in the count you typed: a Linear
  Pattern of count 2 of a Hole at two sketch points says "Hole 1 repeated once" (it was "3
  times"), though it drills two more holes.
- For those who keep the code: the guards against a wait on the clock (`tests::clocks`) and
  against the window reading a name's text (`tests::seam`) now read every Rust file through
  one walk (`tests::sources`), past comments and across a statement's lines. What each
  holds and cannot hold is in `docs/ARCHITECTURE.md`.

## v0.33.18: one failure is one failure (2026-12-03)

- When the first solid of a part cannot build, it is the one failure. On the designer's
  bracket with Sketch 1's profile opened, the window settled on "Extrude 1 and 3 other
  features failed. 8 features wait for it", with Sketches 2, 3 and 4 and Plane 1 failed,
  each for the same reason. A sketch on a face or a plane whose part did not build, and a
  plane on such a face, now wait for it: the part's history records what each waits for,
  and the window counts a face, a plane or a converted edge a sketch stands on as one of its
  inputs. Now: "Extrude 1 failed. 11 features wait for it", Extrude 1 "(failed)", and every
  other row "(waiting for Extrude 1)". Undo, or the profile closed again, and all of it
  builds as before. A row that waits names what it waits for: "(waiting)" became
  "(waiting for Extrude 1)"; `demos/v0.14.sh`, `v0.15.sh`, `v0.16.sh` and `v0.22.sh` match
  "(waiting for " where they matched "(waiting)", the same check.
- No two rows read the same. Every name goes through one check, `Document::name_in_use`,
  over every row of the tree, features and parts' headings: a rename, a part's heading
  (refused in words, as a feature's rename is), a Duplicate ("Box 1 copy", then "Box 1 copy
  2"; a copy's copy is "Box 1 copy copy"), and a part's default heading (Part 3 when a row is
  already called Part 2).
  Names are compared with the spaces at their ends taken off and their case kept: "box 1"
  reads differently from "Box 1" in the tree, and no name the program makes differs from
  another only in case. A file, or a recovered document, with two rows of one name opens
  and says so once.
- Known: two solids of one product name in a STEP file still open as two rows of one name,
  and the Imported status says so once. Naming the second "Bracket 2" on import changed the
  file a STEP round trip writes (`demos/v0.27.sh`, the plate), so it was undone.
- Known: the status can end on a waiting row's own answer ("Plane 1 waits for Extrude 1,
  which failed: ...") instead of the part's summary, depending on which answer comes last;
  either names the one failure.

## v0.33.17: the digits a body can bear (2026-12-03)

- A body built from triangles ("about") is written to the digits its facets bear out, no
  longer always to the whole mm3. A round face cut into flat facets falls a little short
  of the surface; the window now works out by how much from the facets themselves, adds it
  back, and writes the volume, the area, the mass and the centre only to the digits that
  are left true. The Revolve whose profile touches its axis at one point read "about
  5752 mm3" for 5,759.587; it reads "about 5760 mm3". A cylinder of radius 10 by 20 built
  from triangles reads "about 6280 mm3" (6,283.185), not "about 6275".
- Many bodies built from triangles therefore show a digit fewer than before: a round part
  of a few thousand mm3 is written to the ten mm3, and its area to the ten mm2 where its
  facets leave that much doubt.
- The volume, area, mass and centre the panel shows for one body all come from that body.
  In the mode that builds from triangles only (`SOLID_ENGINE=mesh`), a primitive showed the
  volume of its sizes, without "about", beside the mass of its facets, 80 mm3 apart; it now
  shows the facets' numbers, all with "about".
- An exact part with a hole drilled across a cylinder is written to two decimals, no
  longer three. Where two cylinders cross, the geometry kernel keeps the edge between them
  as a curve fitted to the true one, and the volume it works out can be up to 0.0003 mm3
  from the true volume (more on a large part); the window now measures how far each such
  edge lies from its two faces and writes only the digits that leaves true. The hub with
  three holes reads 50530.06 mm3 (50,530.055); with six or twelve holes, one decimal; the
  hub ten times the size, the whole mm3.
- A sketch kept as stored when it is within 0.000001 mm of its dimensions (v0.33.7) no
  longer has its part written to more digits than those dimensions bear out: a block
  labelled 400 x 200 x 100 with one corner 0.00000099 mm off in its file reads 8000000 mm3,
  not 8000000.010. A sketch drawn or solved in Solid misses its dimensions by far less and
  its part keeps its digits.
- The area of a picked face ("Flat face ..., 1200 mm2") and the total of several picked
  faces are written to the digits the body bears, as the panel's numbers are.

Known problems:

- The volume of a part drilled across a cylinder is still the kernel's, up to 0.0003 mm3
  from the true one; only the digits written allow for it. A cylinder drilled along X is
  right to 0.00000004 mm3, along Z it is 0.00029 off, and at 45 degrees 0.00015.
- On a face that is neither flat nor a cylinder, how far a fitted edge lies from it is not
  measured but taken as 0.00001 mm.

## v0.33.16: a tie is what it says (2026-12-03)

The repairs of review I's findings in the ties of v0.33.6 (decision N-095).

- **A drag that is refused changes nothing.** Drag a fixed point over a line and let go:
  the point stays, the status says it is fully constrained, and the line stays where it
  was. A point is tied to a curve it is dragged onto only when it moved and reached it; a
  point held off the curve by a dimension is not tied. After a drop the status counts the
  freedom the sketch has with the new tie.
- **A point placed on an arc or a circle stays on it**, as the status promised: the file
  holds the relation, and a drag or a radius change takes the point round with the curve.
  A relation that the tool promised and the sketch cannot make is said in the status,
  never left out in silence. Coincident between a point and an arc, refused until now,
  works the same way. Like a point on a line, which may lie on the line extended, a point
  on an arc lies on the arc's whole circle and can be dragged round past its ends.
- **A click where two curves cross is tied to both**, on the grid or off it: two lines, a
  line and an arc, an arc's end on a line, and three lines through one point (all three).
  Two parallel lines are never taken for a crossing, however close and however far from
  the sketch's origin; a tie a million millimetres out behaves as one near the origin.
- **A drawing in a large sketch is solved in the background**, as a dimension of it is:
  in a sketch of 500 lines, placing a point on one takes 0.7 ms of the window's time
  instead of 84 ms, and what you do meanwhile waits its turn.
- **Undo at the history's limit says so.** After 200 steps in an open sketch, Undo says
  that the history's limit is reached and earlier steps of this visit can no longer be
  undone, instead of saying the sketch is as it was opened.

## v0.33.15: a Hole opposite a hole (2026-12-03)

- Drill a second **Up to Next** Hole opposite the first on a hub. It stops in the bore
  even when the other hole or a keyway opens the far wall. A drill that reaches the
  outside without finding a void still asks for Through All or Blind.
- **From end** measures from the named flat shoulder, including the shoulder beyond a
  fillet. For a slanted or rounded end it measures from the outermost point of the
  actual rim along the cylinder axis. The panel names the end. An older Hole keeps its
  seat. A Hole stored from the exact rim uses file version 42. **Other end** waits for
  the current length if the cylinder is rebuilding.
- A deep blind or through Hole in either round end of an extruded slot stays exact.
  A radial Up to Next cut into a clear conical bore now stops in the bore, including
  on a half-revolved sleeve. Oblique cuts still use the conservative curved-face check.
- The straight-trim check uses an absolute tolerance of 0.00000001 mm. A bowed edge
  goes through the curved-trim check even on a very long part.

## v0.33.14: what you typed is what is saved (2026-12-03)

- You can correct a size while the part is rebuilding. The field keeps your text and
  cursor when the build answers. Press Return to apply the correction, then Save.
- The cause: when the answer for a build that had failed came in, the window filled the
  panel again from the document, over a field that had the focus and held a newer value;
  Return then committed the older one, and Save wrote it. A field that a person is typing
  in is now left alone by every refresh, its selection and caret too; Escape puts back the
  newest committed value. An answer for an older revision of the document does not change
  the document.

## v0.33.13: the centreline stays for every value (2026-12-03)

- Changing a radius or diameter keeps its centreline still whenever the sketch can
  take the value that way. If a reference must move, Solid names it and shows how
  far it moved. Fix the reference to hold it. A Revolve also reports a bore that
  changes size when its centreline moves.
- Moving a point keeps the line or centre used by Sketch Mirror, Row or Ring
  still whenever the point can reach its new position. Move that line or centre
  itself to move the copies with it.
- Typing a previous dimension value can recover from tiny rounding errors around
  a fixed sketch datum, as when returning the channel's distance to 12 mm.

## v0.33.12: Replace Reference stays in its part (2026-12-03)

- **Replace Reference** (and **Use Pick**) on a sketch whose boss, cut, Hole or rib works
  on a body now keeps the sketch on that body: the body the feature is joined to, cut from,
  drilled into or ribbed onto, as it stands where the feature is in the history. The window
  shows that body alone, for an attached sketch as for a "(fixed)" one, and a face of it is
  taken, a copy made by its own Pattern included. Any other face is refused, and nothing
  changes: "Extrude 2 is a boss of Extrude 1, in Part 1. Pick a flat face of Extrude 1."
  That holds for another part, a copy made by **Duplicate**, and the other body of a later
  Union, Cut or Intersect, whichever comes first, also suppressed and also a copy of a
  pattern in it (review I, second pass). Before, the sketch moved and its boss went with
  it, standing on the other part as a lump of the first (review J); inside a later Union
  the cut stayed where it was and its cutter went to the other body, so the cut did nothing
  (47,991.416 mm3 for 47,941.150).
- A sketch with nothing built from it may still move to any part, and then belongs to it:
  the status says "It now belongs to Part 2", and a boss, a cut or a Hole made from it
  goes into Part 2. A sketch whose boss is a separate body takes its body along, and the
  status says "Extrude 2 stays a separate body, now on Part 2".
- A piece of a face that a cut or a change of size removes whole is called gone, not
  split: "the top of Box 1, the piece beside the right of Box 2 is gone: a cut or a
  change of size removed all of it". A piece that a cut divides still "has split". Either
  way Solid asks for a pick.

## v0.33.11: the repairs for review H (2026-12-03)

- Change your mind between commands safely. Press Fillet, click an edge, then press
  Chamfer, Linear Pattern or any other command: the new command opens its own tool and asks
  for its first pick, and nothing is built. Before, it built at once on the edge picked for
  the Fillet (a Linear Pattern copied the whole part). The same holds for every command
  pressed first, for Plane's Shift-picked faces, and for a Mirror waiting for its plane. What
  you selected before pressing a command is still that command's input, as before.
- Select Hole 1 on a part with a Fillet and a Chamfer after it, pick a direction edge, an
  axis edge or a flat face, and press Linear Pattern, Circular Pattern or Mirror: the copies
  go in right after the Hole. Before, this was refused with "select a part of its own". A
  feature that cannot be repeated where it stands is refused by its name.
- A round edge, such as a boss's rim or an arc, is refused as a Linear Pattern's direction or
  a Circular Pattern's axis at the click: "Cylinder 1 edge (top / wall) is not a straight
  edge." The tool stays open with what you picked.
- Click a picked edge or face again in a tool to take it out of the picks: "Removed ... from
  the picks". Return with nothing picked asks once for the first pick.

**Known problems**

- A Sketch Row whose direction is a Line still learns that the line is an arc only when it is
  applied, not when it is clicked.
- The source checks that keep the window from reading what a name says, and tests from
  waiting on a clock, read the code a line at a time: text passed through a function or a
  field before it is compared, or a deadline passed in from another file, is not caught.

## v0.33.10: a sketch refers to the part, and a centreline stays put (2026-12-03)

- Changing a dimension keeps its reference and the centrelines still whenever the sketch
  can accommodate the change. A Revolve warns about an untied edge lying on its axis.
  An edit that gives the Revolve a bore or removes one puts a notice on the feature.
- In a sketch on a reference plane or a base plane, snap to a part's projected corner
  or edge, press **Convert** to bring over an edge, or press **Dimension** to hold a
  distance to it. One sketch can refer to several parts. If an edge disappears, Solid
  names the lost reference and keeps the sketch where it was.
- A rim or flat face seen edge on is a straight reference. A distance to the sketch's
  Horizontal or Vertical axis offers **Radius** and **Diameter** under **Measure as**.
  Files with the new projected references use version 41.

**Known problems**

- A tilted rim projects to an ellipse and cannot drive these dimensions.

## v0.33.9: the status while a part is checked (2026-12-03)

- A feature after the one that failed is no longer called failed while the part is still
  being built. On the designer's bracket, Chamfer 1 to 15 read "Hole 1 failed. The features
  after it are being checked", with Hole 1 and Fillet 1 "(failed)", before it settled on
  Chamfer 1. The part's features are built side by side and answer in no fixed order: Hole 1's
  build, which holds the chamfer, came back failed before Chamfer 1's own answer, and the
  window found no failed input under Hole 1 yet, so it took the failure for Hole 1's own. A
  failed feature with an input still being built in this round, at any depth, now reads
  "(checking)" in the tree and is left out of the status, and so does a feature that waits for
  a failed input while the part's round runs (it read "(waiting)", and the status "1 feature
  waits for it"); the status names a failure only when the feature's own build has said so. Now: "Size 15 mm. Checking the input to Fillet 1"
  or the like while it runs, Hole 1, Cut 1 and Fillet 1 "(checking)", Chamfer 1 "(failed)"
  once its answer is in, then "Chamfer 1 failed and is left out. Every other feature of Part 1
  is built", as before. Tested on the bracket with the failure in the middle and in the last
  feature, two in one round, an Undo and a second value while the round runs, and rolled
  back; and on a part with a Mirror after a failing first feature.
- An approximate feature in the middle of such a round never reads "failed": a test holds it
  (an approximate Mirror with a failing Chamfer after it).

## v0.33.8: a sketch belongs to its part (2026-12-03)

- A sketch made on an unnamed flat face keeps its fixed plane and remembers the part it
  was drawn on. Extrude and Revolve add to that part by default. Tick **Separate body**
  for a separate boss. Extrude Cut, Rib and holes at sketch points use the sketch’s stock.
  File version 40 stores fixed stock and the tick, or the distinguishing border of a newly picked piece.
- **Replace Reference** selects faces on the stock below an existing boss. Attaching a
  version 37 fixed sketch can also join its standalone boss to the selected part in one Undo.
- Pick a divided face to see which border distinguishes its piece. When the pieces rejoin,
  an attached sketch follows the whole face. When the cut returns, the sketch shows the border under its outline.
  An outline spanning the slot shows both borders and stays on the common plane.
- When an older file is built, a point-only finish pick can gain a name on the next edit.
  The original exact stock must identify a single edge or flat face at the saved point.
  A corner shared by several edges stays a point. Opening or building alone leaves the file as saved.

## v0.33.7: a file that is opened and saved is the same file (2026-12-03)

- Open and save an unchanged document to keep its original bytes when it stays at the same
  file version. A sketch whose saved geometry already meets its dimensions and relations
  stays where it was drawn.
- If an older or hand-edited sketch needs repair, Open says which sketch moved and by how
  much at most. Save records the repaired geometry.
- In a sketch on a face, use Dimension on a point or line and then a round edge.
  **Measure to** offers **Centre**, **Nearest side** and **Farthest side**. A keyway
  can hold its depth from the bore as the bore grows. If the edge disappears, Solid
  names it and asks you to replace or release the reference.
- Pick two round support edges with Dimension for a reference distance between their
  centres. To measure just one support edge, click it and then click empty space.
  Dimensions that hold a distance to a round edge use file version 39.
- The Hole panel keeps the offset you are typing while it refreshes the face coordinates.
  Features still being checked after a failure are reported as being checked.

**Known problems**

- A round edge needs to be parallel to the sketch plane. A tilted rim or an elliptical
  edge cannot drive one of these distances.

## v0.33.6: a profile is tied to what it was drawn on (2026-12-03)

- **A point placed on a curve stays on it.** Click a corner onto a line, a centreline, an
  arc, a circle or the sketch's own Horizontal or Vertical axis, and the point is tied to
  that curve (a Coincident relation, point on curve), in the same step: one Undo takes the
  point and its relation together. A click near a sketch curve puts the point on it; an
  axis takes a point only where the grid puts it on the axis (X or Y zero). This works for every click that places a point: each
  corner of a Line chain, Point, the corners of a Rectangle and the centre of a Centre
  Rectangle, the centre of a Circle, the ends of a Centreline and of an arc, the centres
  of a Slot, and a point dragged onto a curve and let go. The shaft of the seventh by-hand
  session now stays solid: its diameter from 20 to 30 reads 28,274.334 mm3, not a tube of
  25,132.741.
- **You see the relation before you click.** With the pointer on a curve, the curve lights
  up and the status names it: "The point goes on the centreline Line 1", "on Line 3", "on
  the Horizontal axis". Where two lines cross, the point is tied to both. Hold **Alt** to
  place the point free, as for every other snap.
- A relation that adds nothing is not made: a bottom line drawn along a horizontal
  centreline gets its two ends tied to it and no Horizontal of its own, and the status
  counts only what was made. If a tie would clash with what the sketch already holds, the
  drawing is added without it and the status says so.
- Older files open as they were. To tie an old profile to its centreline, press
  **Coincident** and click a corner and the centreline: one step per corner.
- **Fix works command first.** Press Fix with nothing selected, then click points or
  curves: each click fixes what it lands on (a curve by its points), and Fix stays ready
  for the next. Escape or Fix again leaves it.
- **Undo stays in the open sketch.** While a sketch is open, Undo takes back that visit's
  edits one at a time and then stops: "Sketch 1 is as it was opened. Finish Sketch before
  undoing earlier steps". Redo likewise. After Finish Sketch, Undo reaches the earlier
  steps again.
- **Hole in the sketch.** The sketch toolbar has a Hole button: it finishes the sketch and
  drills a Hole at its free-standing points, as Extrude and Revolve pressed in a sketch do.
  A sketch without a point says so and stays open.

**Known problems**

- After Finish Sketch, each edit of the visit is still its own Undo step; the visit is not
  taken back in one.
- A point is tied only where it is placed. A point that moves onto a curve later (a
  dimension edited, a relation added) is not tied; neither is a point that lands on a
  line's middle (no Midpoint relation is made: the snap does not show the middle).
- Fix on a circle fixes its centre, not its size.
- When a dimension is changed, the solver may still move a centreline that nothing fixes,
  carrying the tied profile with it: the part stays solid, but the axis can move. That is
  the second half of decision N-093, in the sketch's solver.

## v0.33.5: a face keeps its name (2026-12-03)

- Sketch on the base between the fins after cutting a slot flush with it. The face still
  reads “the top of Extrude 1”. A boss or hole sketched there follows the base as it grows.
- Sketch on a mirrored ear, snap the pin to the centre of its round end, and chamfer the
  rim. The pin follows the ear when the clevis widens or the ear grows taller. A copy
  keeps its seed face and the Mirror or Pattern that made it, including a copy of a copy.
- Pick either piece of a face divided by a cut. Its named borders identify the piece.
  If the pieces join again, Solid asks for a fresh pick. A sketch attached before the cut
  still follows the common plane. A sketch or reference plane attached to one piece uses
  file version 37.
- **Sketch on Face** can also start a sketch on a flat triangle-built face or a piece
  that has no unique name. Its row reads “(fixed)” and its properties give the plane’s
  placement. Draw and extrude as usual. The sketch stays where the face was picked.
  To make it follow, select the sketch and use **Replace Reference** with a named flat face.
  These fixed face sketches also use file version 37.

**Known problems**

- An old sketch saved on a fixed plane keeps that placement. Use Pick to attach it.
  A finish saved with only a point likewise needs a fresh pick to gain a name.
- Two pieces with identical named borders, or two rims with identical generating faces
  and ends, cannot be told apart. Solid refuses a lasting reference in that case.
- Found by the seventh by-hand session on this build (2026-12-03), in repair (decision
  N-093):
  - **A Revolve can silently become a tube.** A profile drawn beside a centreline away
    from the origin is not tied to it: a corner clicked onto the centreline gets no
    relation. Change a diameter and the centreline moves instead of the profile, and the
    part has a bore down its length (a cylinder of 30 read 25,132.741 mm3 where
    28,274.334 is right). Until it is repaired: add Coincident between the profile's
    corners and the centreline, and Fix the centreline.
  - A boss extruded from a "(fixed)" sketch becomes a part of its own, not a boss on the
    part, against "Draw and extrude as usual" above.
  - When the two pieces of a divided face join again, the sketch on one piece fails and
    says the face "is gone", though it is whole. Use Pick repairs it. Both pieces read
    the same name in the status.
  - While a part is being checked after a feature failed, the status and the rows can
    name a later feature as failed for a moment (v0.33.3 says they no longer do).
  - A sketch on a reference plane cannot snap, Convert or dimension to the part's edges;
    a round edge seen edge on (a shaft's end) cannot be dimensioned to; a distance to the
    sketch's own axis cannot be a diameter.
  - There is no Revolved Cut: a groove takes a second Revolve and a Cut of bodies. Fix
    does not work command first. Undo in an open sketch goes on past the sketch's own
    edits into the features before it.

**Architect's grade, given on 2026-12-03 at 04:15 on this release: 83 of 100** (90 passes;
decision N-046). The grades before it: 85 on v0.33.1, 78 on v0.32, 72 on v0.30.6, 66 on
v0.30.5.

| For | Points | What it lost them |
| --- | --- | --- |
| It does what it says | 22 of 25 (the tester's mark) | All three parts were finished and nearly every claim works; a boss from a fixed sketch makes a separate part, the status blames the wrong feature while checking, there is no Revolved Cut |
| It tells the truth | 19 of 25 (the tester's mark) | Every volume on three parts, their hard changes and three STEP round trips was right, but a diameter edit silently turned a solid shaft into a tube; one message says a face is gone that is there |
| A SolidWorks user needs no guide | 16 of 20 (the tester's mark) | Sketching and the feature commands feel like SolidWorks; a corner clicked onto a centreline is not tied to it, and a sketch cannot refer to the part in three places a designer expects |
| The code can be kept | 18 of 20 | 650 clicks read the same before and after the seam; but the two guard tests caught one in seven of the forms a reviewer injected, and forty tests shared names in the temporary directory |
| The record is honest | 8 of 10 | Three claims did not hold when tried (the seam's guard, "no failed while checking", "draw and extrude as usual"); each is now in the known problems |


## v0.33.4: the sketch tells the truth about what holds it (2026-12-03)

- The sketch reports the freedom left and names a point or curve that can still
  move. Repeated and implied relations and dimensions are refused. A sketch on
  a changed part starts with its previous shape at the new support corner.
- Sketch Mirror takes free-standing points alongside curves. Each reflected
  point is a Hole position and follows its original.
- With Dimension, pick a point or parallel side and then a centreline. Place the
  label across the axis for a diameter or on the near side for a radius. Change
  an existing dimension with **Measure as** in Properties. Typed profile lengths
  still drive their segments. To resize a bore and flange separately, replace
  the transverse lengths with separate dimensions from their axis.
- Press Extrude, Extrude Cut, Revolve, Rib, Sweep or Loft from inside a sketch.
  A feature that needs a closed outline leaves an unfinished outline open for
  repair. Sweep and Loft ask for their other sketch inputs.
- A corner wins a click only close to its screen position, so a short side's
  middle can be picked. Sketch datums use their names, including Origin. In
  Dimension, click a line and another item for a gap or angle, or click empty
  space after the line for its length. A distance from Origin to a support edge
  measures the part.
- File version 36 holds a dimension across a centreline that is measured as a diameter.
  Older files open with their distances as they were.

**Known problems**

- A profile typed as a chain for a Revolve still keeps segment lengths: changing the bore
  moves the flange's outside until the transverse lengths are replaced by dimensions from
  the axis, by hand.
- With Dimension, a line's length now takes a second click in empty space, as in
  SolidWorks; a click on the line alone no longer dimensions it at once.
- A Fix on a point that is already fully located is refused as adding nothing.

## v0.33.3: Up to Next from every side, and the window's words (2026-12-03)

- A Hole with Up to Next builds from every side of a revolved hub. The designer's tapped M5
  from a plane at Right +30 was refused ("meets the curved face ... again before the whole
  profile clears ..."), and built from Right -30, Front +30 and Front -30. The keyway leaves
  the revolved bore as two faces that meet along a straight line at the revolve's seam, in
  the plane of the sketch at +X, and that drill runs along it; because the bore also has a
  trim against the chamfer's cone, every unpaired chord of the bore was taken as possibly
  bowed, that straight line too, and its band of doubt let the far outside of the hub stand
  for where the drill leaves its first wall. A chord that lies on a straight edge of its
  face has no error and now has no band. The hole reads 93,529.607 mm3 from Right +30,
  Right -30 and Front +30 (Blind 15 gave the same), and 93,569.168 from Front -30, where
  the drill is over the keyway and leaves the wall into its slot (a hand integral of each
  drill agrees to 0.0005). A cut in place of the Hole, a bore with two keyways and the same
  hub revolved 180 degrees are tested too; the refusals of yesterday still refuse.
- What a click will pick is named before the click. In a tool that waits for a pick (Fillet,
  Chamfer, Shell, Hole, Mirror, the patterns, Rib, Cut, Plane, a Section's face, a hole from
  two edges) the face or edge under the pointer was already lit; now the status names it,
  "Under the pointer: Box 1 edge (front / right).", before the tool's own words, and a face
  under Fillet or Chamfer is named as a face. The first time in a session it adds that the
  right button offers Select Other, for a face or an edge behind it.
- The status no longer says a feature failed while it is being checked. While the part's
  history is still building what follows a failure, it names only that failure and says the
  features after it are being checked; "failed" or "waits" comes when the build has said so.
- A failed feature that is left out says so: "Mirror 1 failed and is left out. Every other
  feature of Part 1 is built", in place of "The rest of Shell 1 is built without it".
  `demos/v0.16.sh` quotes the new words (the same check).
- A depth typed for a Mid Plane cut says "Mid Plane depth 4 mm", not "Blind depth".
- With Fillet, Chamfer or another feature command pressed first, the panel is the tool's:
  the fields of the feature selected before are no longer shown under it.
- A rename to a name another row has is refused in words ("Another row is named Hole 1.
  Each row needs a name of its own. Kept Hole 2"). New features already took a number past
  every name in use; a test holds it. An older file with two rows of one name opens
  unchanged and says so once, in the Opened status.
- Plane pressed with nothing selected asks for its reference and waits: click a flat face
  for a plane on it, Shift-click two parallel faces for a plane midway between them (Return
  takes one), or press Front, Top or Right plane on the bar. Escape, Cancel Plane, Plane
  again or another command leave it. With a selection it works as before.
  `demos/v0.24.sh` pressed Plane with nothing selected and expected Top at 0: it now presses
  **Top plane** after the prompt, and checks the same plane.
- **Rebuild** is in every feature row's menu, not only where a build was given up, and
  **Ctrl+B** (Cmd+B) rebuilds the selected row's part, or every part when nothing is selected.
- Known: the Rebuild of a row builds its whole part afresh, not from that feature on; the
  result is the same. A single injected pointer move after a jump is not reported as a hover
  by the view (two are); a real pointer sends many.

## v0.33.2: what the README's reader found, and the seam between the window and the geometry (2026-12-03)

- A Hole can be patterned or mirrored when features follow it. Select **Hole 1** (on a face,
  at a sketch's points, or from a plane) with a Fillet after it and press **Linear Pattern**,
  **Circular Pattern** or **Mirror**: the copies go in right after the Hole and the Fillet
  stays. A repeat of such a Hole can be repeated again. Where a repeat cannot go in (the Hole
  is already repeated by a later feature) the status says why and where to insert it,
  instead of "select a part of its own".
- A feature inside a part reads its mass, area and centre from the same body as its volume.
  A Linear Pattern of a pocket below a boss showed an exact volume beside an "about" mass and
  area: the pattern's preview from when it was made stood in for its body. This was not the
  change to how numbers are written (v0.32.1): the preview was published this way since
  2026-12-01, before it. A body built from triangles now gives its mass to the digits of its
  whole-mm3 volume and its centre to a tenth of a mm, all with "about".
- The status answers the last thing done. Once a part had a density, every build put
  "Union 2 takes Fillet 1's density, 7.85 g/cm³; Extrude 4's 1 g/cm³ is not used" and its
  like in the status, in place of "Created Linear Pattern 1" or "Depth 25 mm". The density
  stays in the panel. Union or Cut of bodies of different densities says first what it made.
  Ticking **Separate body** says that Extrude will make a separate body.
- Each list's arrow button is named for its field: "Choose end", "Choose depth", "Choose hole
  kind", "Choose screw size", "Choose axis", "Choose second axis", "Choose mirror plane",
  "Choose base plane", "Choose revolve axis". A Hole's Depth list was "Choose axis" and an
  End list "Choose value". `demos/v0.33.sh` presses the Cut's End list by its new name.
- The README names what a newcomer meets in the window: Duplicate, Shaded Edges, Marks,
  Both sides, Separate body, Suppressed and Suppress, Remove Feature and New, each as seen
  on the hidden window, and **Select Other** in the right-click menu. Replace Reference and
  Release Reference were not tried and are not yet named.
- A test exports the tour's part to STEP, reads it back and builds it again: volume and area
  agree to the digits the window writes (71563.157 mm3).
- The window now asks the engine and the document what a pick is, what may be a Mirror's
  plane or a pattern's direction, and what a command built, and no longer works these out
  for itself (decision N-089); a test fails when it does. Nothing a person sees has changed
  by this.

**Known problems**

- The README reader's 71563.183 mm3 for the tour's part in the window, against 71563.157 for
  its STEP, was not reproduced: the saved part reads 71563.157 in the window, in the writer,
  read back, and built again, also after an edit and its undo. What the reader's window had
  built differently is not known.
- A body built from triangles still writes its volume to the whole mm3 and its area to the
  whole mm2, more digits than facets of 72 a turn can promise on a round part.
- The window still holds some rules of its own: a pattern's default counts and the bounds
  of its fields, Delete over a selection of several things, and the tolerances of a
  repaired face.
- A cylinder's rim is accepted as a Linear Pattern's direction and the pattern then fails.
  A part turned to 90 degrees about one axis reads differently while it is dragged and in
  its placement fields.
- Found by a review after the tag (review H, 2026-12-03), in repair:
  - With a feature command pressed first and one pick made (Fillet and an edge), pressing
    another feature command builds that command on the pick at once: Linear Pattern
    copies the whole part three times, Chamfer chamfers the edge, Mirror after Shell
    doubles the part. One Undo takes it back. (Since v0.33.)
  - A Hole with features after it repeats with the default direction, axis or plane, as
    this entry says, but not along a picked edge, about a picked axis or across a picked
    face: those are refused with "select a part of its own". The reviewer checked the
    repeats that work on the window, each volume against a hand figure.
  - The test that guards the seam catches the window indexing a mesh's tables. It does
    not catch most ways of matching a name's text, which the decision says it holds.
  - A round rim is taken as a Linear Pattern's direction and refused only at Return, when
    the tool closes and its picks are lost.
  - One sketch (a version-31 file from a by-hand session) does not save to the same bytes
    twice: its points move by about 0.000000009 mm at each open. Its volumes do not change.

## v0.33.1: sketch habits from the fifth by-hand session (2026-12-02)

- Type Line lengths and headings around a profile. Axis-aligned headings add
  Horizontal or Vertical relations. Other angles use the previous side or arc
  tangent when available. The closing segment adds no driving dimensions.
  Edit an independent length to resize the outline. Dimension
  refuses a distance that the rim or parallel support edges already fix.
- Copy free-standing points with **Sketch Ring** or **Sketch Row**, on their own
  or with curves. A Hole uses the copied points as positions. Pick a seed or
  copy to change the pattern's Count or Spacing.
- Click a point or curve through a dimension label. Double-click the label or
  select its row in Properties to edit the dimension.
- Scroll to zoom towards the pointer while editing a sketch.
- Press **Horizontal** or **Vertical**, then pick a line or two points. Two
  points get a relation when you pick the second.
- Enter Size while drawing a circle, rectangle or slot to add its diameter,
  two side dimensions or width. A size placed by clicking stays free.
- Files with point patterns, two-point alignment, an arc-to-line angle or a
  typed slot width use file version 35.

**Known problems**, from the sixth by-hand session on this build (17 of the 20 earlier
findings repaired, 3 in part), all in repair or ordered (decision N-090):

- **A sketch can land silently on the wrong plane.** Sketch on Face on a face that has
  lost its lasting name (the top of a base after a cut through it; a face that a Mirror
  made) puts the sketch on the base plane through the origin, with only "Part references
  need an exact support body" in the toolbar, though the body is exact. An edge picked on
  such a face is lost at the next resize.
- A Hole with Up to Next from a plane on one side of a hub is refused, where the other
  three sides build exact.
- In a sketch: the count of degrees of freedom can be wrong (a Tangent on one side only
  read one degree of freedom, and the outline moved by 0.007 mm2 after an unrelated
  change); a relation that is already there, and then a redundant Length, were accepted;
  Sketch Mirror refuses a free-standing point; a typed profile for a Revolve keeps segment
  lengths, not diameters, and there is no diameter dimension across a centreline.
- After Redo of a failed feature the status reads "Hole 1 failed" for a moment while the
  rows read "(checking)". The depth typed for a Mid Plane cut says "Blind depth". With
  Fillet or Chamfer pressed first, the panel shows the fields of the feature selected
  before. Two rows may have the same name. Revolve and Extrude cannot be pressed while
  the sketch is still open.

**Architect's grade, given on 2026-12-03 at 01:20 on this release: 85 of 100** (90 passes;
decision N-046). The grades before it: 78 on v0.32, 72 on v0.30.6, 66 on v0.30.5.

| For | Points | What it lost them |
| --- | --- | --- |
| It does what it says | 21 of 25 (the tester's mark) | All three parts were finished and nearly every claim tried works; one false refusal of Up to Next, Sketch Mirror refusing points, a redundant dimension accepted, a chamfer lost on a resize |
| It tells the truth | 21 of 25 (the tester's mark) | Every volume and every STEP round trip was right and no work was lost; but a sketch went silently onto the base plane, and the count of degrees of freedom was wrong while an outline moved |
| A SolidWorks user needs no guide | 15 of 20 (the tester's mark) | Sketching and command first now feel close to SolidWorks; faces without a name, lengths in place of diameters, no mirrored points and hidden edges that are hard to pick each took trial and error |
| The code can be kept | 19 of 20 | The seam is held by a test, the UI thread's heavy paths are on workers, the largest file is split; some pattern defaults and Delete over a selection are still the window's own |
| The record is honest | 9 of 10 | The README was followed to the letter (72 of 104 sentences as written, 3 differing, corrected); a finding the architect had recorded as a fault was the tester's arithmetic |

## v0.33 "Command first": press the command, then pick (2026-12-02)

- Press **Trim**, **Sketch Fillet**, **Convert**, **Offset**, **Horizontal** or
  **Vertical**, then click to apply. Each click works immediately and the tool
  stays ready for the next. Enter the radius for fillets or the distance for offsets.
  **Parallel**, **Perpendicular**, **Equal**, **Tangent**, **Coincident** and
  **Midpoint** apply on the second pick and wait for another pair.
- For **Sketch Mirror**, pick the curves and then click a centreline or sketch
  axis. To mirror across a drawing line, select it last and press Apply. To make a
  **Sketch Row**, pick the seeds; for a **Sketch Ring**, pick the seeds and one point
  for its centre; then press Apply or Return.
- **Fillet**, **Chamfer**, **Shell**, **Mirror**, **Linear Pattern**, **Circular
  Pattern**, **Rib** and **Extrude Cut** let you pick after pressing the command.
  Press Apply or Return when the picks are complete. While a feature builds, its
  button asks you to wait for the result.
- Press **Revolve**, then pick an unused closed sketch. If its axis is ambiguous,
  choose from the list under Revolve.
- Press **Hole** and click a flat face to drill there, or click a sketch with
  points to drill at those points. The tool stays ready for another hole.
- Press Escape, press the command again or choose another tool to leave it.
  Undo takes back one application at a time. You can still select geometry first.
- Select a Linear Pattern's row and turn on **Second direction** in its panel to make
  a grid with its own axis, spacing and count (the panel that opens when the command is
  pressed first does not offer it yet). Edit either count on the same feature. Two-direction
  Linear Patterns save in file version 34. Sketch Row offers a perpendicular
  second direction. Pick a seed or copy to edit either direction.
- Choose **Mid Plane** in an extrusion's End list to extend it equally on both
  sides. The first extrusion offers Blind and Mid Plane. Both sides stays available.
- With **Dimension**, pick two parallel support edges to show their reference
  distance. Pick one edge and then empty space to show its length.

**Known problems**

- A command-first Offset follows one connected, unbranched chain. At a branch,
  select just the curves to offset before pressing Offset.
- If a freestanding sketch's points could drill more than one part, Shift-click
  the part's row to choose where to drill.

## v0.32.2: the window stays quick on large parts (2026-12-02)

- Actions held during a dimension solve run as soon as the answer is ready. A replayed click
  leaves its own message in the status bar.
- A feature row shows when its exact body is being built. If the build runs out of time,
  the selected feature's properties offer **Rebuild** beside the build state.

- Keep working while a sketch dimension solves. Edits, picks, Undo, Finish Sketch, Save and
  Quit take effect in the order you asked for them. You can orbit, pan and zoom meanwhile.
- Selecting a large sketch leaves the window responsive while Solid prepares its drawing
  and checks its constraints. Editing a large sketch can still pause during other sketch tools.
- The view keeps showing the previous body while its new display mesh is prepared. Fit frames
  the body that is visible.
- Sketch points on a Hole tells you if a selection or document change cancels it.

## v0.32.1: the repairs for the fifth by-hand session (2026-12-02)

- A reversed M4 Hole with End **Up to Next** drills through the round neck of the designer's knob
  into its D bore. There is 5.005494 mm of clear space across the whole drill before the flat
  on the far side. The finished knob is exact at 21,954.235 mm³. A cut with the same circular
  profile follows the same wall. A trim on the far side of a bore used to hide the near exit
  from the check. Chord allowances still protect a wall behind the opening, and the finished
  cut is checked against the stock faces outside the first wall. On v0.32, building the cold
  stock took 25.6 s of CPU and the mistaken re-entry refusal took a further 9 ms.

- Time no longer decides whether a new feature exists (N-088). A new Hole, Fillet, Chamfer,
  Shell, pattern, Mirror or Extrude Cut was checked by a command worker of its own that had
  built nothing yet: it built the whole part again exactly (6 to 7 s of CPU on the vented
  cover and the bearing cap) inside an allowance of 5 s, and the command was dropped with
  "Exact geometry timed out" and no row. Now the command takes the exact bodies the display
  worker has already built (a store of the accepted exact bodies, shared by the engines of
  the window) for the names of what was picked, is checked on the triangle preview, and makes
  its row; the exact body is built by the display worker as after any edit, under the one
  allowance of 120 s of CPU, and the panel says it is still being built meanwhile. Measured
  in CPU on the designer's parts: a Hole on the cover from 5.0 s and dropped to 0.7 s (the
  command) and 1.5 s (the exact body, in the display worker); on the cap from 5.0 s and
  dropped to 0.5 s and 2.1 s; the cover's Hole and Mirror of a Hole make their rows after
  1.6 s of the window's CPU and end exact.
- Should a command's check still be given up for time, a Hole, Fillet, Chamfer or Shell makes
  its row anyway ("Created Hole 3. Its exact body is still being built").
- A row whose exact build was given up says why: "(not exact: out of CPU time)", "(not exact:
  stopped by the watchdog)", or "(failed: ...)" when there was no preview. Its menu (right
  button) then offers **Rebuild**, which builds the part again afresh with a new allowance.
  The words "Try the build again" and "Save and reopen the part to try again" now name Rebuild.
- An Extrude Cut from a plane over one part is checked on the preview too; over several
  parts it still needs exact bodies to choose its part, as before.
- Known problems: Rebuild is in the row's menu only, not yet as a button beside the
  row's state in the panel. A new row does not say "(building)" in the tree; the panel's
  mass line does. A cut over several parts still runs its exact check on the command worker,
  which can run out of its 5 s and say so in words.
- N7, the knob's Revolve 1 "volume 38288.16 mm3" against 38,288.271: the body and the window
  were right and the hand figure was not. pi x 12187.5 is 38,288.160; Pappus from the saved
  sketch, the same integral a hundred times finer and the STEP file read back by the
  independent reader all give 38,288.160466 (the window writes 38288.16: three decimals, the
  trailing 0 dropped). Kept as a test with the designer's two files.
- An exact body's volume, area, centre and mass are written only to the digits that are true
  (N-088). They come from the kernel's integral at 1e-9, the one the acceptance checks already
  make, so this costs no CPU. The engine now says how far each can be off (its curved faces'
  area times the body's size, from the integrator's own scale; held ten times over against
  formulas and against the integral at 1e-11 on spheres, cones, tori, spline faces, cut and
  whole, every part we have and a 4 m cube), and the window rounds to that. Every part we have
  keeps its three decimals; a 4 m cube with a round 62.8 mm3 pocket reads 63999999940 mm3
  (and with a 10 mm3 square one, 63999999990: flat faces are integrated exactly).
- Known: an approximate body's "about" numbers still show whole mm3 and mm2 however far its
  triangles are off (ruling 3 of N-088 not done). The integral of a sphere face is slow (5 to 9 s
  of CPU for a revolved half disc cut once) and a whole sphere's or torus's cannot be
  integrated at all (a closed form is used). Measure's edge lengths come from an integral at
  1e-6 and were not checked here.
- **Revolve asks for its axis** (N-088, finding N5). With one centreline in the sketch it is
  the axis, as before. With none, or several, Revolve changes nothing, says "Revolve needs an
  axis: Sketch 1 has no centreline. Choose Vertical axis or Horizontal axis from the list, or
  pick a line in the sketch and press Revolve" (or "... has 2 centrelines. Choose one from
  the list, or Vertical axis or Horizontal axis"), and opens the list under Revolve. Where
  the profile crosses one of the sketch's axes, the other comes first and the status says
  why. A straight line or axis picked last in the sketch being edited is taken: Revolve
  finishes the sketch and turns it about that line. The Axis field reads "Vertical axis" and
  "Horizontal axis" alike (it read "vertical"); typing "vertical" still works. Choosing the
  Horizontal axis adds it to the sketch in the same undo step. An older file's Revolve
  opens as it was: no axis is still the vertical axis.
- **A Hole from a point on a plane drills from the side of the part the plane is on**
  (N-088, finding N6), with Reverse Direction from the other side. Where the plane is inside
  the part it drills from the side the plane was on when the Hole was made, or the side the
  sketch faces if that was not known (the part was still being built). **File version 33**:
  such a Hole is written with `"from": "plane"` (or `"front"`/`"back"`, the side kept). A
  file of version 32 or before keeps drilling from the side the sketch faces, and is saved
  with that meaning.
- **Delete and Remove Feature say first what they did not do** (finding N11): "Revolve 1 was
  not deleted: Fillet 1 is built on it. Delete Fillet 1 first, or press Shift+Delete to
  delete the whole part". The same order for a sketch under a feature, a tool, a plane that
  a sketch refers to, a repeated seed ("Hole 1 was not deleted: Linear Pattern 1 repeats it.
  Delete Linear Pattern 1 first"; Remove Feature: "... was not removed: ... Remove ...
  first") and Remove Feature on what is not a finishing feature.
- **No working file is left behind** (finding N13). A Recent list being written when Solid
  ends finishes first, and none is begun after; a working file `.solid.<pid>.<n>.saving` left
  by an unclean end is removed at the next start once the recovery offered then has been
  answered, only when the process named in it has ended.
- **A sketch's position label names its part** (F14): "Sketch 1 position in Part 1 (mm)",
  for a sketch, a plane or a tool as for a feature, wherever the frames between it and the
  part are the part's own. Moved inside the part, the label still names the feature whose
  frame the numbers are in.
- **A Fit pressed before the part is shown fits it when it arrives** (finding N12): "Fit to
  view when the part is shown".

Demo scripts changed: v0.31 and v0.32 now expect the saved file's version 33 (they expected
30 and 32), because a Hole made at sketch points is written with its side; each still checks
that the file reopens to the same part. No script relied on Revolve's silent choice (v0.8's
sketch has one centreline).

Known problems: the side a new Hole keeps is read from the part on the screen at the moment
it is made; a part still being built gives none. A sketch line can be the Revolve axis only
from inside that sketch (lines are not picked in the 3D view).

## v0.32 "Holes where a designer puts them" (2026-12-02)

The first release check of this version passed all 32 demo scripts and did not compile its
tests: two tests from other branches built a Hole with the fields it had before this
version changed them. They were repaired and the check was run again before the tag.

- A Hole drills into a round face from a point on a plane over it (N-083). Make a Plane over
  the part, **Sketch on Face** with the plane selected, place a **Point**, Finish Sketch,
  select the sketch and press **Hole**. The hole's axis is the line through the point square
  to the plane; it starts where that line first meets the part, on a flat face or a round
  one, wherever the plane lies (over the part, touching it, or inside it after the part has
  grown), and its depth is measured from there. **Reverse Direction** in the Hole's panel
  drills from the other side. A point whose axis misses the part fails the Hole and is named
  ("Hole 1: Point 2 of Sketch 1 is not over the part: its axis misses it.").
- A Hole's **Depth** is a list: **Blind** (a length from where the hole starts), **Through
  All**, and **Up to Next**: through the wall the hole first enters and no further, worked
  out by the same calculation as a cut's Up to Next (N-082). An oil hole from a plane over a
  boss ends in the bore, and still does when the boss is raised through its plane or the bore
  is made larger. It is checked as a cut's Up to Next is: a drill that would nick a wall
  behind the first (a ball 0.01 mm into its circle) is refused, naming that face. Each point of a sketch Hole stops at its own wall. Where the drill would
  leave the part (a solid block) it is refused: "Up to Next finds no void: the drill would go
  through the part. Choose Through All, or Blind with a depth." A typed "through" still means
  Through All.
- On a round entry a Simple and a Tapped hole are made, exactly. A Counterbore or a
  Countersink there is refused in words that name the face ("a countersink needs a flat face
  to seat on, and Point 1 of Sketch 1 meets the part on [the face], which is round. Make it
  a Simple or Tapped hole, or move the point over a flat face.").
- **From two edges** takes any straight edge of the part that is parallel to the hole's face,
  not only the edges of that face: the outer edges of a plate under a joined rim, an edge on
  the far side of a step. The distance is measured in the plane of the face, to the edge's
  projection, and the hole follows both edges when the part is resized. An edge that is not
  parallel to the face, or two edges parallel to each other, are refused in words that say
  what would work.
- While the two edges are picked, the view shows the part with the hole in it where it is
  now (it showed the Hole's input, so the hole seemed not to have been made).
- Clicking a round face and pressing Hole says how a hole on a round face is made: "A hole on
  a round face is drilled from a point on a plane over it: press Plane for a plane over the
  face, Sketch on Face with the plane selected, Point where the hole goes, Finish Sketch,
  then Hole".
- Repairs from review F of v0.31, in the Hole at sketch points: whether a point is on the
  part, and where its axis meets it, is decided by the faces' exact boundaries, the same at
  every azimuth (a point 0.001 mm inside the opening of a bore no longer nicks its rim; one
  0.02 mm inside a round cap drills at every angle); where only the display triangles can
  answer and the axis passes within their chord of an edge, the point is refused in words.
  Two points are one hole only when they are within 0.000001 mm in the sketch's plane,
  wherever the part is (two holes 0.08 mm apart on a face 100 km from the origin stay two).
  Deleting a picked point together with a line deletes both in one step. A newer edit no
  longer waits for the points of a superseded build to be scanned. Sketch points takes the
  hole's face from what its placement already resolved, not from a search of the display
  triangles on the window's thread.
- Files with a sketch Hole drilled from the other side, or a Hole Up to Next, are version 32
  (31 is v0.31.2's editable sketch patterns). Older files open as before.
- `demos/v0.4.sh` reads a through Hole's Depth as "Through All" where it read "through".

**Known problems**

- From the fifth by-hand session, on this build (of the sixteen earlier findings nine are
  repaired, six in part, one could not be checked), all in repair or ordered (N-088):
  - **A new feature can be lost to time.** On a busy machine a Hole, a Cut or a Mirror
    added to a part of about ten features is dropped after 5 to 16 seconds with "Exact
    geometry timed out. Try the build again": no row is made and nothing in the window
    tries again. The exact build that goes on in the background (v0.31.1) covers a part
    that is shown, not a feature that is being added.
  - A Hole with Reverse Direction and Up to Next into the round side of a bore runs out of
    time and leaves the part approximate; Blind builds at once.
  - (Withdrawn: the session reported an exact Revolve reading 38,288.16 mm3 "for
    38,288.271". The hand figure was wrong: pi x 12187.5 is 38,288.160. Three independent
    checks of the body agree with the window.)
  - **Revolve with no centreline takes the horizontal axis without asking**, which makes a
    different part. A Hole from a point on a plane drills from the side the sketch faces,
    whichever side of the part the plane is on.
  - In a sketch: a closed outline typed segment by segment keeps two dimensions too many,
    and its first resize is refused; Sketch Ring will not copy a Point, so hole positions
    cannot be put on a pitch circle; a dimension's label takes the click meant for the
    point under it; the wheel zooms about the origin, not the pointer; Horizontal between
    two points is refused; a typed size of a circle or a slot is not a dimension.
  - Delete on a feature that others use says which is kept in words that read backwards.
    The view is empty for some seconds after a file opens. A clean close can leave a
    working file of the Recent list behind until the next start.
- Hole does not make the plane over a round face itself; the plane, the sketch and the point
  are made by hand (the status says how).
- A Counterbore or Countersink cannot seat on a round face; a spot face is not offered.
- Up to Next needs the exact kernel; on a part that stays approximate it is refused.
- A vertical edge where two pieces of the part meet flush (the outside corner of a plate and
  a rim joined on it) is refused as "Pick a named straight edge of the part" rather than as
  not parallel.
- The other known problems of v0.31.2 stand.

**Architect's grade, given on 2026-12-02 at 20:00 on this release: 77 of 100, amended to 78
at 21:00** (90 passes; decision N-046), when one of the session's three reasons under "it
tells the truth" proved to be a mistake in the tester's arithmetic and not in the product.
The third grade, on v0.30.6, was 72; the second, on v0.30.5, was 66.

| For | Points | What it lost them |
| --- | --- | --- |
| It does what it says | 18 of 25 (the tester's mark) | All three parts were finished and kept their intent through hard changes; but new Holes, Cuts and Mirrors were dropped for time, against what v0.31.1 says, and one Hole end condition never builds |
| It tells the truth | 21 of 25 (the tester's 20, and one for the volume that was right after all) | Every volume was right to the third decimal and every refusal was honest; but a dropped feature leaves only a line of status, and Revolve took an axis without asking |
| A SolidWorks user needs no guide | 13 of 20 (the tester's mark) | Sketching is close to habit now; over-defined typed outlines, labels that take the click, zoom about the origin, no ring of points and a hole on a round face in five steps each need a hint |
| The code can be kept | 18 of 20 | The largest file is split, waits end on facts, and the kernel's changes are reviewed against a table of volumes; some modelling rules still live in `app`, and the UI thread's heavy paths are repaired on a branch that is not merged yet |
| The record is honest | 8 of 10 | v0.31.1 said an exact build goes on in the background, which was too wide; two release checks failed and the changelog says why |

## v0.31.3: what the window shows is true (2026-12-02)

This release has no tag of its own: it is inside the tag that follows it.

- An approximate volume is right when the holes of one sketch touch. A 60 x 6 x 40 plate
  with two touching 10 mm holes read "about 8,972 mm3", a third too little; it now reads
  about 13,458.7 (13,457.5 exactly; the difference is the 72 facets a turn). Makepad's
  triangle boolean, given the two touching holes as one tool, dropped the plate's whole top
  and bottom faces and left an open shell; every cut or boss of such a sketch was wrong
  this way, most likely since v0.10.6 let touching outlines extrude (not rebuilt to
  confirm). The outlines that touch now go in one after another, as two cuts would:
  three holes in a row, holes touching at the edge of the
  plate, a hole touching a slot, two squares sharing a corner, a Sketch Row spaced at its
  diameter, a boss, and a cut trimmed Up to Face all hold their volumes. Two outlines
  sharing a side are still refused in the same words.
- A cut or a join built from triangles is checked against what its stock and tools allow
  (a cut leaves no more than the stock and no less than the stock less the tools; a join
  holds no less than the largest and no more than their sum). A result outside that is not
  shown as "about": the feature fails with "The approximate result of this cut could not
  be trusted: it holds ... mm3, where this stock and tool allow ... to ... mm3". The same
  check covers the holes of a Hole feature and the copies of a pattern.
- A dimension made from the geometry no longer stores the solver's noise. Clicking a line
  with Dimension took its length as the solver had left it (the knob's 20 was stored as
  19.999999998, which then made its Revolve approximate). A clicked length, distance,
  diameter, radius or angle, and a distance to a part's edge, now store the measure rounded
  to 0.000001 mm (or 0.000001 degree), and the sketch is solved to it. The label still shows
  three decimals; the Value field shows the stored value in full. A size the sketch already
  fixes is refused as redundant, or keeps its measure where the part fixes it, as before. A
  typed value keeps every digit typed, a reference dimension still only measures the part,
  and files are not changed when they are opened.

**Known problems**

- Two holes of one sketch that touch each other still make the part approximate: the
  exact kernel does not build a body whose material pinches to a line between them.

## v0.31.2: sketch habits and small true-ups from the fourth by-hand session (2026-12-02)

- Face and edge picking stays responsive on large parts, including in Wireframe
  and Select Other. Large section cuts and highlights appear as they are ready.
- The current sketch stays visible while a large dimension edit solves. The
  solved drawing and its new value appear together. The window can still pause
  when first selecting a sketch with hundreds of curves while Solid calculates
  its constraint state.
- Saving a document with embedded STEP keeps the view responsive while Solid
  writes the version of the document captured when you pressed Save.
- A mirrored or patterned cut that builds exactly with separate cutters stays exact
  when you add a Hole, Fillet, Shell or another repeat. The slotted bracket with
  the mirrored cut and a 3 mm blind Hole exports to STEP at 94,186.261 mm³.
- A pattern or Combine reports a loose piece even when another copy joins two
  islands of the original part.
- A partial Revolve checks its faces and volume against the sketch. A bore too
  close to the axis to preserve its inner wall now reads “about” and says why.
- If an exact build stops at its elapsed time limit, the feature row tells you
  to save and reopen the part to retry. Advice to simplify the feature appears
  when the build has used its two minutes of processor time.
- **Up to Next** leaves the next wall intact even where a circular cutter just grazes
  a sphere. A whole sphere ahead of the sketch is measured by its radius. Where a
  curved boundary needs triangles, the cut allows for their chord error and can ask
  for Blind or Up to Face in a narrow gap. After cutting, Solid compares the other
  stock faces with the exact result and names any face that changed.
- In **Line**, type a length and optional angle, then press Return to place the next
  segment. Keep typing or clicking along the same chain. Returning to the first
  corner closes the outline and keeps each typed dimension. Escape or double-click
  at the last corner to keep it as an open path.
- The sketch origin, endpoints and centres take priority over curves when you pick.
  A point snapped to the origin keeps a removable **Coincident** relation. This
  also anchors a Centre Rectangle, a circle or either centre of a slot.
- In **Sketch Row**, Return in **Count** moves to **Spacing**. Apply or press Return
  in the last field to make the copies. Turn on **Second direction** to make a grid.
  Pick a seed or a copy to edit a new row or ring. Older rows and rings keep their
  geometry and relations. Selecting an older row's seed or copy explains why Count
  and Spacing are unavailable. Sketches with editable patterns use file version 31.
- Sketch Row and Sketch Ring explain what to pick if the selection includes a
  free-standing hole position. A ring takes the sketch origin, a curve endpoint
  or a curve centre as its centre.
- A part's size, position and rotation fields are hidden while you edit a sketch.
- **Extrude Cut** from a free reference plane finds the part by itself when there is
  one part or the cut reaches only one. If it reaches several, the status names
  them and asks you to Shift-select the part to cut.
- Hold Alt to draw a slot freely. Its caps stay tangent and equal in radius, and
  its straight sides stay parallel.
- The table of volumes (`tools/gate/volumes.sh`) fails when a body recorded as exact is
  not exact now, whether it ran out of time, became approximate, failed or is gone. It
  printed "all as recorded" and passed when an exact body ran out of time (review F,
  finding 10). A body that ran out of time and now finishes is a difference too, to
  accept; only one that still runs out is left out. The summary reads "N bodies compared,
  M not compared". The comparator has its own tests on small made-up tables.
- A Quit (or a close) held by a Save says what became of the recovery copy it asks for, and
  never calls it kept unless its write was confirmed (review F, finding 1: a second Quit
  could end Solid with the edit in neither file while the log said "the recovery copy is
  kept"). The status reads "Saving ... Solid will close when the file is written." and then
  "Writing the recovery copy ...", "Your changes are in the recovery copy. Quit again to
  close without waiting", or "Could not write the recovery copy: <the system's reason>.
  Quitting now loses the changes since the last Save. Quit again to close without waiting"
  (or "since the last recovery copy", or "this document, which has never been saved"). A
  second Quit while the copy is still being written waits for that one write, then ends if
  it was written, or stays to say it was not; the next Quit ends. A window that keeps no
  recovery copies (a scripted run without a data folder) says so the same way.
- The sample sketches' parity test fails when its child process runs no test, as the
  other self-running tests already did (review F, finding 11).
- A countersink preset now fits its screw. The sizes come from ISO 15065:2005, Table 1:
  M2 4.4, M2.5 5.5, M3 6.3, M3.5 8.2, M4 9.4, M5 10.4, M6 12.6, M8 17.3 and M10 20 mm
  across at 90 degrees (the M4 used to be 8.3, smaller than an M4 screw's head). The
  standard has none for M12 and the less common sizes, whose presets stay as they were.
  A countersunk hole in a file made before this keeps the diameter it was made with; its
  Size then reads "M4 custom", and choosing M4 again gives the new size. The counterbore
  and tap-drill presets are unchanged and still unchecked against a standard.
- The Size list offers the sizes a designer uses first (M2, M2.5, M3, M4, M5, M6, M8, M10,
  M12), then M3.5 and M7. M2.2, M4.5, M5.5, M9 and M11 are no longer offered, but a file
  or a typed size that names one still works.
- A STEP file names each solid after its part, and its product after the part too (or
  after the document when it holds several parts), instead of after the last feature
  ("Chamfer 1") and "Solid". A part you have not named takes the document's file name
  ("bracket"), or "Untitled" before the document is saved. Two parts with the same name
  stay two solids. A STEP made by Solid and imported again therefore arrives under the
  part's name.
- The offer to recover work gives its time as your clock shows it ("from less than a
  minute ago (14:22:39)"), not in UTC.
- A mirrored or patterned hole whose copy no longer lands on the part says "Hole copy 2
  does not land on the part. Move the seed hole, change the mirror plane or the pattern,
  or delete the repeat." It used to ask you to "Pick it again", which nothing in the
  window lets you do for a copy.
- The position fields of a feature name the part it is in ("Cut 2 position in Part 1
  (mm)"), as the tree shows it, not the later feature that happens to wrap it ("Cut 2
  position in Rib 1 (Part 1, mm)"). A tool still names its cut.
- A patterned or mirrored copy is named as the copy it is, in the status and in Measure:
  "Selected the wall of Hole 1, copy 3 of Circular Pattern 1", "Axis of Hole 1, copy 2
  of Mirror 1". The original is still plain "Hole 1", and a copy of a whole body is named
  the same way ("the end of Box 1, copy 2 of Circular Pattern 1").
- Selecting a Rib's row lights the rib's three faces and nothing of the base. On this
  build the tester's bracket (Rib over a fillet, then a Hole) already did so in the
  window; a test now holds it.
- Pressing Mirror again while a Mirror is being built no longer cancels the first with
  "Feature cancelled because its document or selection changed". The press is ignored
  with "Mirror is still being built. Wait for it to finish, then press the next feature",
  and the same holds for Linear and Circular Pattern, Fillet, Chamfer, Shell and Hole
  while any of them is being built.

**Known problems**

- A working file left behind by an unclean end (`.solid.<pid>.0.saving` in the data
  folder) is not yet cleared at the next start.
- Extrude, Cut, Revolve, Sweep and Loft are not yet covered by the second-press rule
  above; what a press of one of them does to a feature being built was not checked.

## v0.31.1: the repairs for the fourth by-hand session (2026-12-02)

- Resizing a dimensioned profile keeps the part exact. In the pillow block, changing the
  base from 120 to 160 (or to 150), or raising the boss from 45 to 60, made Extrude 1
  "about 217581 mm3 ... approximate" and failed the Fillet, the slot cut, the Mirror and
  the Chamfer after it. It now reads 217,580.197 mm3 exact, and the whole part 215,555.398
  exact, which exports to STEP. The cause was an arc over the top of the profile that
  started a hair past its half turn after the edit, which the exact kernel refused. A
  freshly drawn arc of more than half a turn starting near the left of its circle was
  refused the same way and is now exact too.
- A Revolve whose profile has an edge on its axis is exact. The knob (a neck and a head
  turned about the Y axis) reads 25,564.710 mm3 exact instead of "about 25,532", and takes
  a Fillet on its top edge and a Hole down its axis. A point of the profile that the
  sketch puts on the axis, within 0.000001 mm, is now on it; one a hair off it used to
  turn the edge along the axis into a sliver the kernel could not close, or have the
  profile refused as crossing the axis. Steps, tapers, a cone's tip, a half circle (a
  ball), fillet arcs and partial angles are exact. A profile that crosses the axis is
  still refused with the reason.
- Up to Next cuts through the first wall under the drawn profile. A 20 by 10 opening in
  the 3 mm back wall takes out 600 mm3 with the outer edge chamfered or rounded. A 6 mm
  oil hole drilled from above the pillow block opens into its round bore and follows it
  when the bore changes. If another wall starts before the whole tool clears the first,
  the notice names the faces and suggests Blind or Up to Face. A cutter that just fits
  a circular opening clears it. A boss still needs a flat face.

- A pattern of cuts no longer runs out of time. The knob's twelve flutes round its
  filleted head built for 20 s of processor time and were given up at 15 ("approximate:
  the exact build timed out", every time, and after reopening); they now build exact at
  22,036.266 mm3 in about 9.5 s, and 16 and 24 flutes build exact too. Most of the time
  went to checking that each copy removes material: the whole part was measured once per
  copy, and now each copy's own piece is. The check is the same and says the same.
- A sketch of many separate holes cuts much faster: the vented cover's 6 x 4 grid of
  holes built in 3.9 s and now in 2.0 s, and the whole cover in 6.5 s instead of 8.7 s.
  A sketch of up to 256 separate outlines now builds exact (it was 32): a plate of a
  hundred holes is exact at its volume.
- An exact build that needs more than its first 5 seconds goes on in the background.
  The row says "checking exact geometry: the exact body is still being built", and the
  exact body replaces the approximate one when it is done, in the session that made the
  edit as after reopening the file. Only a build that has not finished after two minutes
  of processor time is given up; it then says so and asks you to suppress the last
  feature or make it simpler. Export to STEP builds the same way: the knob, which could
  not be exported ("No exact bodies to export"), now exports from the command line.
  A hundred blind holes at the points of a sketch, which stayed approximate in v0.31, now
  end exact after about 19 s of CPU, and a hundred through holes no longer risk running
  out of time on a busy machine.

**Known problems**

- Found by a review of this release and of v0.31 (eleven confirmed faults, all in repair):
  - **A second Quit can still lose an edit**: when the recovery copy that a held Quit asks
    for cannot be written, a second Quit ends the app and says the copy is kept.
  - **Up to Next can take a sliver out of a round wall behind the first** and call the part
    exact: 0.0018 mm3 from a sphere, where a second outline of the same cut needed more
    depth than the gap allowed. It should have been refused.
  - **A half or a quarter Revolve of a ring whose bore is a few millionths of a millimetre
    wide** loses its inner face and reads exact with a volume too small by about one part
    in ten million. A full turn is right.
  - **A Hole at a sketch point** next to the opening of a round bore can drill a notch
    though the point is in air, and a point just inside a round rim can be refused,
    depending on where round the rim it is. On a part very far from the origin, two holes
    close together can become one.
  - A Hole added after a Mirror that needed its copies combined one at a time makes the
    part approximate. A pattern that joins two pieces and leaves another loose does not
    say so. Delete with a point and a line selected in a sketch removes only the line. A
    build stopped by its watchdog says it used two minutes of processor time.
- Half a pointed cone (a Revolve of 180 degrees of a profile that comes to a point on
  its axis) stays "about": its exact surface leaves a triangle of no area at the tip, and
  the build says "the exact surface failed its triangle check". A full turn or a quarter
  turn is exact.
- In the pillow block, a centred base of 100 puts the slots past its ends, and the slot
  sketch says it "could not verify the side of Extrude 1" it stands on. At 110 and above,
  and off centre from 100, the part builds exactly.
- The knob's twelve flutes still take about 9.5 s of processor time (16 flutes 13 s, 24
  flutes 17 s, a hundred holes in a plate 12 to 17 s), longer than the first 5 s: the part
  shows "the exact body is still being built" for that time. Most of it is the kernel
  measuring the filleted head's curved faces, and joining and naming many holes.


## v0.31 "Hole positions": holes at the points of a sketch (2026-12-02)

This release has no tag of its own: it is inside `v0.31.1`. Its release check passed all 31
demo scripts and failed one of its own tests on a busy machine: a hundred holes ran out of
the 15 seconds that an exact build then had. `v0.31.1` gives the build 120 seconds.

- A Hole can drill at the points of a sketch, as the Hole Wizard's Positions do. In a
  sketch, **Point** places free-standing points; each takes dimensions and relations like
  any other point, including to the edges of the part and a snap to the centre of a round
  edge. Select the sketch and press **Hole**: one Hole drills at every point ("At the 4
  points of Sketch 2" in the panel), with the kinds and sizes a Hole has (Simple,
  Counterbore, Countersink, Tapped, metric sizes, Depth or through), one row in the tree.
- From a Hole made on a face: **Sketch points** in its panel turns it into a Hole at the
  points of a new sketch on that face, with the hole that is there as its first point, and
  opens the sketch with the Point tool. **Edit points** opens the sketch of a Hole at sketch
  points.
- The holes are where the points are when the part is built: edit a dimension and one
  hole moves, add or delete a point (Pick, then Delete) and there is one more or one fewer,
  make the part longer and each hole keeps its distances to its own edges, move a boss and
  a hole snapped to the centre of its rim stays on its axis. Ends and centres of lines,
  circles and arcs, rectangle corners and centres and construction geometry are not
  positions.
- A point that is not on the part, or a sketch on a plane that does not touch the part
  there, fails the Hole and names the point ("Hole 1: Point 2 of Sketch 2 is not on the
  part"); no hole is left out silently, and the body is passed on. A sketch with no points
  says so. Two points in one place make one hole.
- Each hole's faces are named by its point: a Measure, a dimension or a Fillet on one hole
  stays on it when another point is added or deleted, and says the face is gone when its
  own point is deleted.
- A row of drilled holes, from a sketch or from a pattern of a Hole, stays exact beyond 32
  holes: the holes are cut 32 at a time. Forty blind holes built exactly in 3.7 s of CPU
  on a quiet machine (8.8 s, on the 10-second retry, on a busy one); a hundred through
  holes in 8.2 s (12.4 s, on the 15-second retry, when busy).
- Files with such a Hole are version 30. Older files open as before.

**Known problems**

- A hundred blind holes do not finish exactly within 15 s of CPU: the body stays
  approximate (and out of STEP) and says "the exact build timed out". Through holes and
  counterbores through the part are cut 32 to an extrusion and are much faster.
- A hundred through holes need most of the last (15 s) exact allowance on a busy machine
  and may then stay approximate.
- The kernel can lose every face name of a part drilled by one extrusion of several
  circles (seen on a 140 mm plate with five holes). A Hole at sketch points now gives each
  hole its own cutter up to 32 holes; beyond 32 through holes the groups are still
  extrusions, and a Hole made from a pattern without names (an unsaved preview) too.
- More than 4096 positions in one Hole are refused.
- The rows Points and Sketch in a sketch Hole's panel are read-only; the points are moved
  in the sketch.
- Hole with a sketch on a base plane (not on the part) drills the only part in the
  document, or the part selected with the sketch.
- The other known problems of v0.30.7 stand.

## v0.30.7: the repairs for review E (2026-12-02)

This release has no tag of its own: it is inside `v0.31`.

- A Mirror or a pattern whose copy only touches the part keeps the part exact. Mirroring
  the bracket's slots about the face they pass through used to make the whole part
  approximate ("about 94204 mm3") and leave it out of STEP; it now stays exact at
  94,200.398 mm3 and says "A copy removes no additional material". The same holds for a
  picked face, a pattern whose copy lies in air against a face, a boss copy wholly inside
  the part, and a copy that meets the part along an edge only. The fault was already
  there in v0.30.5. A copy that changes the part and cannot be verified, such as a slot copy that
  meets the first slot along a line, is still shown as approximate and says so.
- "The repeated feature leaves pieces that do not touch" is said only when a copy makes a
  new loose piece. A part that was already in two pieces no longer gets it from every
  repeat; a copy left in the air beside it still does. Combine's "The bodies do not
  touch" follows the same rule.
- A Sketch Row spacing, a Linear Pattern spacing or a Circular Pattern step smaller than
  0.000001 mm (or 0.000001 degrees between copies) is refused like 0, with the reason,
  instead of stacking the copies on the original. A Sketch Ring always spaces its copies
  over the full turn and needs no such check. A file that already has such a pattern
  still opens.
- While the feature built from a sketch has failed or waits for a failed input, the
  sketch is shown, so you can see what to fix. It is hidden again when the feature builds.
- A Quit or a close held while a file is being written brings the recovery copy up to
  date at once. A second Quit still ends at once, and the copy then holds every edit made
  before the first Quit. This replaces what v0.30.6 said: that a second Quit keeps "the
  last recovery copy that was written", which could miss the newest edits.
- The reason an approximate body is approximate can be read in full in the panel.
- Every test waits for what it needs up to `tools/gate/hang-seconds`; none ends on a clock
  of its own, and the file-lock test no longer measures time: it checks that the Save
  finished, with its notice, while another process held the lock. A test reads the
  sources and fails on a wait with a literal number of seconds outside four places it
  names. A test that runs itself in a second process fails if that process ran no test.
- Four tests still hold a lock or a write for one to four seconds to stand for a slow
  disk. They never end a wait: a busy machine can only make them weaker, not fail them.
- The other known problems of v0.30.6 stand, except those repaired above.

## v0.30.6: the repairs for the third by-hand session (2026-12-02)

- Measure could give the wrong spacing between holes on a pitch circle and
  draw the guide out of sight. Picking two rims, cylindrical walls or
  counterbore seats now measures between their axes, including on patterned
  and mirrored holes. The guide joins the centres on a pair of parallel holes.
  Two lines within 1e-8 rad of each other are parallel again, as in v0.20, so
  a hair of tilt left by a fit or a placement can no longer read 0.
- Clicking a face or an edge used to report the last feature in the tree.
  Select now names the picked face or edge using the same names as Measure.
- Up to Next cuts vents and open-rim notches through the flat walls of a rounded
  shell. If a curved face could affect the limit, the refusal identifies that face.
- Mirror asks for a plane when none is picked. Choose Front, Top or Right, or
  pick a flat face or a reference plane. Repeating a feature reports copies
  that change no material or leave a loose piece.
- A reversed cut that misses the part reports that it removes no material.
  Extrude also reports a joined tool that adds nothing or does not touch.
- Closing a window with unsaved changes asks in the window: Save, Do Not Save or
  Cancel. Save closes once the file is written; a conflict or a cancelled Save As
  keeps the window open. Quit still asks by a second Quit.
- Quit or Close during a Save waits for the file, says so, and closes once it is
  written; asking again closes at once and keeps the last recovery copy that was
  written. Shutdown waits
  on facts (a confirmed write, a writer that has ended), not on three seconds.
- A Recent update and Open Recovered wait for their turn while another copy holds
  the lock, instead of giving up after a deadline; a Recent list that cannot be
  written at all is reported once. The open-elsewhere check still gives up after
  two seconds and says so (N-053). Recent has its own thread: a held list never
  delays a recovery copy or Quit, and an update still waiting at Quit is given up.

- Dimension on a support edge shows a reference size in parentheses. It follows
  the part when it changes. Existing dimensions on converted edges open as references.
  Shift-click an edge to start a distance between two things. The same holds for a
  distance or an angle between two part edges or two part corners: a sketch never
  drives its part (N-075).

- Slots and their sketch mirrors keep their distances from a resized support.
  A conflict names the dimensions involved.

- Centre keeps a Hole at the middle of its named face, or on the axis of a round
  face. Its mirrors and patterns follow. Enter X or Y or choose From two edges
  to change how it is placed. The Hole panel shows the current placement.
  A document with a centred Hole uses file version 29.

- From two edges works while rolled back. It shows the input of the Hole and
  reports a failed input when the edges cannot be picked.

- A Centre Rectangle snapped to the part keeps the centre or corner that was
  snapped on its support through later edits. Alt still places a point freely.

- Sketch Row accepts `5 8 X` and `5, 8, X` for five instances spaced 8 mm along X.
  Rectangle sizes and coordinate pairs in the path field also accept spaces or commas.
  An invalid entry leaves the sketch intact and shows how to correct it.
- Sketch Mirror accepts either sketch axis, a centreline, or a straight drawing line
  picked last. Its copies follow the originals when you edit them.
- Click the start of a Line, aim the pointer and type its length. You can also enter
  a length and a counterclockwise angle from the positive horizontal axis, such as
  `20 -45`. Return places the endpoint and leaves editable dimensions in one undo step.
- Sketch Row opens Count, Spacing and Direction fields. Sketch Ring asks for Count
  and a centre point, including the sketch origin. Shift-click the curves and centre
  or direction line, then press Apply Row or Apply Ring. Direction is chosen from
  X, Y or Line.
- The demo scripts and the exact builds in tests no longer fail because the machine is
  busy: under them the exact build keeps its CPU allowance but its wall-clock watchdog waits
  `tools/gate/hang-seconds`, and every wait in a demo driver is for a named condition. A
  person's window is unchanged. Some tests of the app still stop on a clock (see below).

- A Rib over a filleted or chamfered inside corner, against a round or drafted boss,
  or with its ends on the fillet itself, is exact: the gusset of an L bracket with a
  5 mm fillet reads 57,817.013 mm3 and exports to STEP. The part's own faces trim
  the Rib, and a Rib that would cross a notch or reach through a wall is still refused.
- A Rib that stays approximate (a bent Rib against a curved face) no longer locks the
  part: Sketch on Face and a Hole from two edges work on the flat faces and straight
  edges it did not touch, taken from the exact body below it. Mirror planes, Up to
  Face and Plane still need an exact body; the STEP file still leaves the part out.

- Click an End, hole Kind or screw Size, Plane, Axis or Direction to choose its
  value from a list. Revolve lists the loose lines of its own sketch. The Section
  Plane field and a construction plane's From use the same list as Mirror.
  While Mirror waits for its plane, **Plane ▾** lists the reference planes and
  Front, Top and Right; a face is picked in the view or with Select Other.
  Existing typed field edits still work. Still typed: a Hole's Depth "through"
  (N-077).
- Right-click and choose **Select Other** to pick a face or edge behind the
  first one. The list reads front to back. In Wireframe you can click a rear
  edge directly. Where two edges overlap on screen, Select Other offers both.
- A feature hides the sketches it uses. Select a sketch row or edit the sketch
  to see its curves again. Unused sketches stay visible.

**Known problems**

- **Some tests of the app still stop on a clock of 5 to 30 seconds**, against the rule that
  this release wrote down (N-078): the helpers behind the Save and Open tests, the tests of
  the recovery copies, one of the new lists and one of the file lock, which also asserts on
  elapsed time. On a very busy machine they can fail for no fault of the code. Found by the
  review of this release; in repair.
- The demo scripts run the app with the long watchdog, so no script shows what a person
  sees when an exact build runs out of time and the part is shown as an approximate body.
- A second Quit during a Save that hangs ends at once, as asked. Edits made after the last
  recovery copy, which is written every few seconds, are then in neither file.
- Under an approximate Rib a part takes sketch references and a Hole from two edges only
  while the Rib is its last feature. After a further feature, or under an approximate Sweep
  or Loft, they are still refused. A bent Rib against a curved face is approximate and is
  left out of STEP.
- A Shell of a pointed cone or of a tapered body takes about four seconds of CPU, and more
  than its first allowance when the machine is busy: it is shown as "about" first.
- A hidden edge picked through Select Other is not highlighted through the faces in shaded
  views. A Hole's Depth "through" is still a typed word. Features cannot be dragged to
  another place in the tree. The label of a right angle is drawn some way from its line.
- A Hole cannot be placed by a sketch point. The recovery offer gives its time in UTC. A
  STEP file's solid is named after the last feature, not the part.
- Found by the review of this release after its tag, and in repair: a Mirror of a cut
  about the face it starts on makes the whole part approximate (the bracket reads "about
  94204 mm3" for 94,200.398), although the copy removes nothing; a repeat on a part that
  was already in two pieces says "leaves pieces that do not touch"; a sketch stays hidden
  while the feature built from it has failed; a Sketch Row takes a spacing too small to
  tell its copies apart; the reason for an approximate body is cut off in the panel.
- From the fourth by-hand session, on this build (10 of the morning's 12 findings repaired,
  2 in part), all in repair or ordered (decision N-081):
  - **An ordinary edit can stop a part.** On a pillow block, changing the base's length from
    120 to 160, or the boss's height from 45 to 60, in a fully dimensioned profile makes the
    plain extrusion approximate, and the fillet, the slots and the chamfers after it fail. A
    profile drawn at that size from new is exact.
  - **A Revolve whose profile has an edge on the axis is never exact**, so a knob or a shaft
    cannot be exported to STEP.
  - **A pattern of cuts can run out of time**: twelve flutes round a knob never become
    exact; a grid of 24 holes became exact only after the file was opened again.
  - Up to Next is refused because of a chamfer or a round face that the profile never
    reaches, and cannot end in a round bore.
  - A Hole cannot go on a round face, and From two edges refuses the edges of a face that a
    rim was joined to. A mirrored Hole that no longer lands on the part says "Pick it
    again", which cannot be done.
  - In a sketch: a typed length ends the chain of a Line; the origin cannot be picked where
    a line passes over it, and a Centre Rectangle on the origin is not tied to it; a Sketch
    Row cannot be edited once applied, and Return in Count applies it at the default
    spacing; a click on a sketch axis shows the part's Position fields, where a typed value
    moves the whole part.
  - Extrude Cut from a sketch on a reference plane wants the part selected as well. The
    M4 countersink is 8.3 mm, smaller than the screw's head. The recovery offer gives its
    time in UTC, and a STEP file's solid is named after the last feature.

**Architect's grade, given on 2026-12-02 at 14:30 on this release and the split that followed
it: 72 of 100** (90 passes; decision N-046). The second grade, on v0.30.5, was 66.

| For | Points | What it lost them |
| --- | --- | --- |
| It does what it says | 17 of 25 (the tester's mark) | Up to Next and the typed length of a Line fall short of what this entry says; the third part, a knob, could not be finished |
| It tells the truth | 19 of 25 (the tester's mark) | Every number shown was right or marked "about" and no work was lost; but an ordinary resize turns later features "failed", and one failure asks for a repair that does not exist |
| A SolidWorks user needs no guide | 11 of 20 (the tester's mark) | Sketching is slow (typed lengths, the origin, rows); holes do not go where a designer puts them; patterns cannot be edited |
| The code can be kept | 17 of 20 | `app/src/main.rs` is split (N-079) and waits end on facts; about 25 pending fields of the app are still written from every area, and some modelling rules still live in `app` |
| The record is honest | 8 of 10 | Two claims of this entry were too wide and were corrected only after the review; the architect's notes carried guessed times |

## v0.30.5: the repairs for the second reviews, third part (2026-12-02)

### Opening and exchanging parts

- STEP import names omitted sheets, surfaces and broken placements. Independent solids
  still open. Opening a native file that embeds unsupported geometry identifies the item
  and refuses to drop it. Accepted STEP source survives an edit and Save byte for byte.
- Open and both command-line exporters recognize native and STEP files by their contents,
  including when a file has been renamed. If a native document named `.step` is missing
  or damaged, Open still offers its newer recovery copy.
- A STEP solid whose edge and surface trim disagree between sample points is left out,
  with the edge identified. If an auxiliary trim lacks a parameter scale, the reader
  names that unchecked trim and uses the file’s preferred 3D edge.
- A counterbore or countersink that breaks a plate edge reads back at the same area
  and volume. A cone with a vertex at its tip imports with either order of face bounds.
- Repeated placements share one geometry definition and keep their individual poses.
  If a nested map expands beyond the limit, the reader names it and keeps the independent parts.

### Files open in another window

- Closing a document releases its lock immediately, even if another process started
  while it was open. A deleted file’s number stays reserved until its lease ends.
  If another program replaces the file during Open, a hard link to the original still warns.
  After Save replaces a file, opening its new contents through a hard link still warns.
- A recovery copy and the Recent list become available as soon as their writer finishes.
  Test windows and demos use private registries. Windows in one demo still warn each other,
  even when they use different recovery folders.
- If the registry stays busy for two seconds, Open and Save proceed and the window says
  it cannot tell whether another copy of Solid has the file open.

**Known problems**

- **Quit can cut off a Save.** Shutdown waits three seconds for a file that is being written
  and then goes on; on a slow disk or a busy machine the file is not there yet. The same
  three-second rule was found to drop an update of the Recent list after one second at its
  lock. Both were found by a stress run of this release and are being repaired (decision
  N-078: a wait ends on a fact, not on a clock).
- **Measure between the axes of two holes can be wrong** on patterned and counterbored
  holes: 18.868 mm was read where 47.5 is true. It was right in v0.20. In repair.
- From the third by-hand session, all in repair: a Rib over a filleted corner is
  approximate, and the part then cannot be exported to STEP or take a sketch that refers to
  it; with Dimension as the tool, a click on an edge of the part adds a driving length on
  that edge, and the sketch then fails when the part is resized; a Hole placed with Centre
  does not stay centred; Hole From two edges never finishes while the part is rolled back;
  Up to Next refuses a shelled box with rounded corners; Mirror takes the Right plane
  without asking; an end condition, a kind and a plane are typed words, not lists.
- Two Shell tests can time out when the machine is very busy. In repair.
- v0.30.3 and v0.30.4 have no tags of their own: the release check on v0.30.3's commit
  failed on a test of the file lock, whose cause this release repairs. They are in this
  tag.

**Architect's grade, given on 2026-12-02 at 10:50 on this code before its last merge: 66 of
100** (90 passes; decision N-046). The grade of 75 under v0.14.5 was too generous in its
first and third rows: its testers had followed the tour, and this one built three parts
with design intent.

| For | Points | What it lost them |
| --- | --- | --- |
| It does what it says | 15 of 25 (the tester's mark) | Hole From two edges while rolled back; Up to Next on a rounded shell; a Rib over a fillet that blocks export and later features |
| It tells the truth | 17 of 25 | Measure between hole axes; a hidden driving dimension on a part's edge; Mirror's silent default plane. All 52 faults of four independent reviews are repaired |
| A SolidWorks user needs no guide | 10 of 20 (the tester's mark) | Two of three parts lost design intent on a plain resize; typed end conditions |
| The code can be kept | 15 of 20 (an estimate, not re-audited) | Four of the audit's five first repairs are in; the largest file is unsplit; deadlines where facts are needed |
| The record is honest | 9 of 10 | |

## v0.30.4: the repairs for the second reviews, second part (2026-12-02)

### Holes on curved faces

- A saved hole on a curved wall could show a different exact volume after
  turning the drill around a cylinder. Exact holes now start on a bounded
  flat face of the stock. A curved entry shows an approximate result and
  explains why, for simple holes, tap drills, counterbores and countersinks.

### Ribs and nearby parts

- Adding a box beside a rotated rib could put it inside the gusset. New
  shapes now clear the built extent of the rib, including after a pattern,
  mirror or union. Parts whose dimensions already give their bounds still
  allow Add as soon as the file opens.
- A rib could bridge a notch between the middle of the wall and its end.
  Rib now checks the entire strip of contact with the stock. An opening
  under the strip is reported, even if only a circular rim clips its edge.
- Two rib lines meeting the same flat wall can now enclose a gusset. Inside
  an opening, Flip rib side can fill the other part of the opening.
- Convert can add a construction edge to a rib sketch. The rib still follows
  its sketch when the supporting face moves or the document reopens.
- A sketch can attach to the sloping side of a rib and follow the line that
  made it. Exposed sides along the stock wall also keep their names when the
  bracket changes size and the file reopens.
- A slope picked on a patterned or mirrored rib remembers its particular copy.
  Removing that repeat and making a new one leaves the old pick available for repair.

## v0.30.3: the repairs for the second reviews (2026-12-02)

This release includes the repairs from `fixshell`, `fixworkers` and `fixsketch`.

### Shell walls and openings

- Shell verifies its inner surfaces against the inward normal offsets of the original faces.
  A drafted circular wall keeps its cone angle, including where the cavity ends at an apex.
  A picked cap must actually open into the cavity before the part can be called exact.

- Closed shells on a ball or ring torus now build and export as exact solids with a cavity.

**Known problems**

- A cap too narrow for the offset to reach, or a surface whose offset cannot be verified,
  can still require triangles. STEP lists the approximate body as omitted.

### Saving and recovery

- If Solid closes during Save or Save As, it retires the recovery copy after the saved
  revision is acknowledged. A failed write, a stopped worker or a missing reply leaves
  the copy available. Edits made during Save remain recoverable.

### Interrupted commands and section measurements

- A worker that stops during a job reports the failure instead of leaving the
  window waiting. The next request can start a fresh worker. If only exact
  refinement stops, the part keeps its preview and says why.
- If checking two edges for a Hole fails, the first edge can be picked again.
- Measure remembers the section cap that was visible at each click, including
  while a new offset is being prepared.

### Sketch edits and linked copies

- Trim a drawn line or arc against a converted edge. The edge keeps both of its
  ends, the cut point follows the part on rebuild, and the sketch reopens after Save.
  Trim keeps a shared part corner when drawn ends meet there. If two distinct
  part corners would have to be joined, it asks you to release a reference first.
- Use the sketch origin as the centre of a Sketch Ring and save and reopen the
  linked copies. A typed outline size that would move a shared part corner asks
  you to release the reference first.
- Turn a Sketch Row’s picked direction through vertical in one drag or angle edit.
  Its copies keep their signed spacing, even when the turn exceeds 90°. Older rows
  take their direction from their saved positions when opened.
- Replace Reference updates the sketch’s free and fixed points immediately.
  Undo and Redo on face sketches now show the tool you used, including Trim,
  Sketch Mirror, Sketch Row, Sketch Ring and Sketch Offset.

## v0.29 “Nothing lost” (2026-12-02)

- After an unexpected stop, choose **Open Recovered** in the window to resume unsaved
  work. The offer names the document and shows the age of the copy. **Save** goes to
  the original file and still checks whether another program changed it. Recovered
  untitled documents ask for a name on Save. **Discard** takes two presses.
- **Recent**, beside **Open**, lists the last ten files. A missing entry has a Remove
  button. Opening a recent file uses the usual unsaved-changes and open-elsewhere checks.
- Solid checks for edits every three seconds. A worker writes an ordinary `.solid`
  copy under the user's application data directory. Each untitled document has its
  own copy. A running window keeps ownership of its copy. A successful Save or a
  confirmed discard retires it. If storage fails, the window reports the failure
  and the worker retries while editing and saving remain available.
- On macOS the default is `~/Library/Application Support/Solid`. `SOLID_DATA_DIR` selects
  a different directory. Hidden automation
  using `--remote` keeps recovery and Recent off unless it supplies one.
  `demos/v0.29.sh` checks recovery, two windows, clean close, Recent and storage failure.

**Known limits**

An abrupt stop can lose edits made since the last completed copy. Recovery keeps
completed segments of an unfinished sketch chain as an open path. An unfinished
pointer gesture or text still being typed in a field needs to be entered again.
Recovery stores one current document per window. View, selection and undo history
start fresh when it opens.

## v0.30.2: the repairs for the reviews, second part (2026-12-02)

### Face and edge picks

- A face or edge picked on a pattern or mirror remembers which copy it belongs to. If a cut
  removes that copy, the feature reports the missing pick. An older pick that could belong
  to more than one copy may need to be picked again.
- Measure shows the length of the edge under the pointer. A pattern can use the straight
  edge that ends at a round corner. Fillet and Chamfer still follow the tangent chain.
- A sideways extrusion calls its caps the start and end. A face sketch names its support
  face in the panel, and edge names in Measure use the feature and its two sides.

### Hole placement and native files

- A Hole's X and Y use the axes and origin of the item that made its face. Making the face
  larger leaves the numbers steady when the hole stays put. **Centre** uses the current face
  centre, and **From two edges** keeps its two edge distances.
- Opening a native part leaves its bodies for the build worker, including saved STEP bodies.
  Old Hole offsets are read as saved. Saving without editing the Hole preserves its offset.
  Changing the Hole’s kind, screw size or depth keeps its resolved centre in the same undo step.

### Extrusion depth and direction

- **Depth** is a positive size on an Extrude, Cut or Union. Editing it keeps the
  current side. Use **Reverse Direction** to change sides. The feature's driving
  label shows the same positive size.
- A new cut starts with **Reverse Direction** off. The switch compares the current
  direction with the side chosen by the cut command, even after save and reopen.
  Older files keep their signed geometry and switch state. File version 28 records
  the command's default when a new cut starts on the negative side.

## v0.30.1: the repairs for the first two reviews (2026-12-02)

Two engineers who wrote none of the day's code reviewed its first eight versions (v0.15 to
v0.21 and v0.24) and confirmed 34 faults that the engineers' own tests, the demo scripts and
the release checks had all passed. The 30 below were repaired by four engineers who had not
written the code either, each fault reproduced by a failing test first, and were merged on
one branch by one of them with every side's tests kept (decision N-069). The other four
(names on copies, a Shell with the wrong wall) follow in v0.30.2.

### Files and export

- New items leave missing sketch supports and named edges and faces available for repair. Save checks that Open can read the file before replacing the previous copy.
- STL and STEP used to replace files that arrived at the destination during export.
  If another file arrives or its contents change while geometry builds or bytes are
  staged, the window and command line report the collision and preserve the other file.
- A plane whose old face name could mean either of two extrusion caps survives Save and Open. It keeps its reference for Use Pick.
- When Save finds a change on disk, choose **Overwrite**, **Save Under Another Name**,
  or **Reload** in the window. Reload asks for a second press before discarding edits.
- **Save As** warns when another copy has the destination open. Choose **Cancel** to
  keep both documents or **Save Anyway** to replace the file. A later edit to that
  destination asks you to choose it again.
- Saving through a link to a new file now reserves the target. A second copy opening
  either name gets the open-file warning.
- Open and Save As recognise hard links to a held file. Redirecting a link while an
  open warning is on screen checks the new target before opening it.
- If a feature finishes while the STL or STEP chooser is open, export rebuilds the file
  for the current document and reports the body count it wrote. A property edit still
  in its field is included when saving or exporting.
- A broken open-document lock directory used to prevent Open and Save As anywhere.
  Both go ahead, with one notice that Solid cannot check for another open copy.

### Planes and sketches on faces

- Loft and Sweep ask for unused sketches when a reference plane is selected. The selection and unsaved edits are kept.
- Duplicating a part with a boss on its own face plane brings that plane along. The copied boss follows its own stock when moved. Planes on other parts stay linked to those parts.
- Position now moves a separate part made from a sketch on a datum or another part’s face. Its sketch still follows changes to the support. Copying the boss and its support together moves each by the same 20 mm.
- Adding a primitive beside a part made on a plane or face uses the rebuilt part’s bounds, including the plane distance and changes to its support. A mirror built on a picked face also gets its full clearance.
- Removing a Hole keeps planes and sketches attached to faces that survive. When deleting an Intersect exposes two bodies, each plane follows the body that supplied its face.
- Use Pick keeps a plane sketch’s Separate body setting when attaching it directly to a face.
- Loft finds sections on a face and a datum in either order. Sweep also resolves either type of support for the profile and the path.

### History and outlines

- Opening a side of an extruded plate could turn its hole into a solid plug. The feature now reports “no closed outline” and keeps the last good picture until the contour is closed.
- Closing two pieces of an old outline into separate loops used to give the first loop the old face name. Both now receive new names, in either drawing order. A feature on the old face reports that it is gone.
- Removing a Hole used to reset the box beneath it to the default density. A density edit now applies through the part’s stock history, including rollback, feature removal and Undo. Separate Boolean tools keep their own density.
- A separate boss on a holed part could wait for its sketch after the Hole failed. Face and plane references now rebuild on the surviving stock, including across parts.
- Losing a mirror plane could hide the original box and leave later features waiting. A failed whole-body Mirror with **Keep Original**, or a failed pattern, now passes the original body on. A whole-body Mirror with Keep Original off has no surviving body.
- A Fillet above a failed Hole could stay at “Checking feature history” when its sketch was on an offset base plane. History now resolves the sketch and returns the rebuilt body or the reason it failed.
- While rolled back, Shift-selecting a tool used to end rollback and refuse Union. Union, Cut and Intersect now insert at the displayed stock in one undo step. The tool keeps its position in the part.
- Selecting the cylinder from a rolled-back Cut could show its volume while the view showed the uncut stock. The tree now marks the Cut’s tools and their inputs as rolled back, and the panel asks for Roll Forward before showing their properties.
- Export used to list a suppressed feature Mirror as failed when its Hole had failed. Suppressed mirrors and patterns now pass through the surviving body. The omission list names the failed Hole alone.

### The view, fields and Measure

- A length field used to accept an area, so `2in*3in` could silently make a part
  3,870.96 mm wide. Expressions now carry their units through arithmetic and
  parentheses. A field explains when the result has the wrong kind.
- A row along a picked edge and a partial turn around it follow the edge's
  named direction as it turns through vertical. An older row that relied on
  the former coordinate-based direction may need its spacing reversed.
- Measure now draws the shortest gap to the selected face or edge. An edge on its
  face reads 0 mm wherever you click. A pin axis outside a plate reports the
  gap to its edge and, separately, the distance to the plate's plane. Measuring
  down a bore to its cap uses the circular rim. Distances that use display
  facets for a curved boundary or surface say “about” in the status and guide.
- A combination uses one material density for its whole volume. When its inputs
  differ, the status names the first body's density and each density it discards.
  The result's panel names the first body and lets you edit the result's density.
- A fitted box at X = 1,000,000,000 mm was pickable but invisible. Drawing
  now subtracts the camera target from each placement before rounding for
  the GPU, including the highlights, sketches and handles.
- A hidden box's outline could show through its cover after zooming out and
  back. Parallel zoom keeps its original eye distance, and edges use a small
  depth-buffer adjustment in both views.
- After fitting parts a kilometre apart, the first wheel step out once zoomed
  sharply in. Fit, sketch framing and the wheel now share the same scale range.
- Picking the bore in a flange could call it a face of the last bolt Hole.
  Face, edge and axis labels now use their generating features. A rim shared
  by two features names both. A pick without known lineage identifies the
  body it lies on.
- Entering `1rad` now gives 57.296 degrees in both the field and the status.
  Typed lengths and rotations use the same display precision. The document
  keeps the full value.

## v0.28 “The tree” (2026-12-02)

- Read each part from its first feature down to its latest. Sketches sit below the
  feature that uses them, and a Cut or Union shows its tool below its own row.
  Roll Back draws a bar before the first rolled-back feature.
- Select the **Part 1** heading to name, place, colour or hide the whole part.
  Its name stays as features are added or removed. An imported STEP product keeps its
  name as the heading and starts with no features. The file stores a heading only when
  reopening would otherwise give it a different name. Shift+Delete names the part it removes.
- A face or edge pick lights the owning feature row. Select a feature row to light its
  surviving named faces. Double-click the feature or one of its faces to see its driving
  dimensions. Click a dimension, type its value and press Return. Escape puts them away.
- Right-click a face, an edge, a tree row or empty space for its commands. Right-drag
  still pans. Choose **Rename** on a row to type its name in the panel.

`demos/v0.28.sh` builds the README plate, edits its height and sketch length from the
part, runs commands from all four menus, rolls back and reopens the renamed part.
An eleven-hole plate shows twelve feature rows at one indent.

**Known problems**

- Identifying the feature under a pick needs a surviving named surface. An unnamed
  mesh or an edge with different owners can only identify the part. A feature whose
  surfaces have all been consumed still has its row and dimensions. If geometry changes
  while its face menu is open, reopen the menu on the new picture.
- Labels expose numeric feature fields and driving sketch dimensions. A depth set by
  a face or another automatic end is controlled by **End** in the panel.
## v0.30 “Habits” (2026-12-02)

- Press **Dimension** first and click a line, circle or arc for its length, diameter or
  radius. Click a point or support edge and then another item for a distance. Shift-click
  the first of two lines for their distance or angle. Type the new value and press Return.
  The tool stays ready for another dimension until Escape or another tool.
- A sketch's fixed origin and axes are available to dimensions and relations. Give a
  rectangle its width and height, then dimension from the origin to two sides to centre
  it. Old sketches gain the references in the editor and keep their geometry.
- Select an attached Extrude or Rib by its row or a face it made, then **Mirror**,
  **Linear Pattern** or **Circular Pattern**. Copies repeat the feature's addition or cut on one stock.
  Named edge and face references and reference planes still follow their inputs.
- **Reverse Direction** on an Extrude, Cut or joined extrusion switches sides using the
  existing signed depth. A negative depth in an old document already shows the switch on.
- File version 26 is used for sketch datum references and feature repeats of a Rib.
  An ordinary Rib and a screw hole still use the v0.26 format, version 25.

**Known problems**

- A plain click on the first line starts a length dimension. Use Shift-click if the first
  operand of your distance or angle is a line.
- Feature picks from generated faces use exact face names. Use the feature's row while
  the exact face names are still being built.

## v0.25.1 “A sketch that keeps up” (2026-12-02)

Edit a length in a long horizontal/vertical chain, or a diameter on a mirrored group of
circles, and press Return. On the 61-curve sketch with patterned vents, two mirrors and
an offset, dragging a boss showed 134 changes of solved position in 3.2 seconds.

| Sketch | Before, ms | After, ms | Slowest of six after, ms | Target, ms |
| --- | ---: | ---: | ---: | ---: |
| 20 lines | 5.11 | 3.25 | 4.62 | 10 |
| 61 curves from sketch tools | 88.48 | 24.49 | 29.72 | 30 |
| 200 lines sharing endpoints | 2,279.00 | 6.39 | 11.31 | 100 |
| 200 lines joined by coincidence | 21,424.22 | 9.14 | 19.15 | 300 |

Before and after are medians of six edits on a hidden release window, from the app
receiving Return to the first updated frame handed to the compositor. The paired runs
used the same four sketches on an 18-logical-CPU machine with one-minute load averages
between 16.9 and 28.6 at the start and end of the runs. To repeat,
run `CARGO_BUILD_JOBS=4 cargo test --release --offline -p solid --test sketch_latency -- --ignored --nocapture`.
Set `SOLID_SKETCH_REFERENCE=1` for the earlier path.

**Known problems**

- In an earlier run, two of six 20-line edits took 16 ms. Sketch and panel work finished within 1 ms
  on both. Waiting for the scheduled draw can cost a display frame.
- Large coupled or redundant sketches can still pause the editor. They use the general
  solver on the UI thread. A change that invalidates the previous fill needs a fresh
  triangulation. Only a converged edit enters undo.

## v0.26 “Holes and ribs” (2026-12-02)

- **Hole** has a Kind and a metric Size. Enter Simple, Counterbore, Countersink or
  Tapped and a coarse screw size from M2 to M12. The drill and seat dimensions
  remain editable. A changed preset reads “custom”. A tapped hole records the
  thread and cuts its tap drill. Counterbores and countersinks have named surfaces.
- **Rib** joins a centred wall to the selected part from one open sketch line or
  connected chain. Select the sketch and press Rib. With several bodies, Shift-select
  the stock too. Set Thickness or Flip rib side in the panel. Short ends extend
  along the sketch to the stock. The sketch follows its face or reference plane.
- Special holes and ribs use file version 25. Simple holes keep their old geometry.
  `demos/v0.26.sh` checks a six-hole bolt circle through STEP, a resized chamfered
  seat, tapped enclosure bosses and a gusset rebuilt after two bracket edits.

**Known problems**

- The metric presets await an independent check against the standards. Tapped holes
  carry a coarse thread designation without helical geometry.
- A curved contact can require the triangle backend. Rib refuses a pocket that
  changes across the wall thickness or has an open side. Draft and separate chains
  are outside this version.

## v0.23.1: repairs from the audit (2026-12-02)

- Selecting an ordinary row updates the selection and properties without planning a
  build. A missing measurement for a selected input, a repair input or a rolled-back
  view can still request geometry. In the release controller probe, row selection took
  2.55, 10.78 and 53.07 ms among 1,000, 2,000 and 4,000 boxes before the repair. It now
  takes 20.2, 20.0 and 19.1 µs. Editing one width among 4,000 took 67.15 ms before and
  3.25 ms now.
- An invalidated command asks its worker to stop. The section worker takes the latest
  waiting offset and the latest waiting mesh per body. It retains the last cut and
  reuses packed geometry if a replacement only needs new picks, measures or a cut.
  The bracket storm of 200 hovers, 50 row selections and 100 drag moves started and
  finished one replacement and 97 cuts on each build. The last cut was ready by the
  final pointer round trip on both runs. The blocked-worker tests exercise the queued
  cases directly.
- A worker that fails to start or disconnects reports that failure in the window,
  including when Hole coordinates were waiting for it.
- The panel and STEP export receive the build's state and cause from the builder.
  The text for a known cause comes from its category, even when a feature name or a
  kernel diagnosis happens to contain a word such as “fillet”.

The exact build medians under load moved from 2,448 to 2,807 ms for the flange,
2,234 to 2,519 ms for the bracket, and 369 to 402 ms for the plate. The volumes
matched on both builds. The runs include other builds on the same machine.

**Known problems**

- Edits still plan the document's recipes and take a document-wide undo snapshot.
  Sketch solving still runs on the window thread.
- Cancellation of active geometry takes effect at a checkpoint. An operation inside
  the exact kernel can overrun a checkpoint.

## v0.27 “Exchange in” (2026-12-02)

- **Import STEP** beside **Open** starts an untitled document from a `.step` or `.stp`
  file. Each accepted solid has a named tree row. Pick a cylindrical bore to measure its
  diameter, drill or round the part, or sketch on a flat face. Save as a `.solid` file to
  keep the geometry and its named picks even after the exchange file is moved.
- `solid part.step` opens the part. `solid --export-stl out.stl part.step` and
  `solid --export-step out.step part.step` convert it without a window. Units and rigid
  placements are applied during import. A failed solid is listed with the reason and
  the others still open. If all fail, the current document stays in place.
- A document containing imported geometry needs at least file version 24. Opening a native file
  with unfamiliar fields now reports how many, shows up to three names and explains
  that Save will drop them. Archived pattern previews stay quiet.

`demos/v0.27.sh` reads back the five exchange samples, measures a bracket bore and
saves a drilled, filleted bracket. It checks the section, named picks, edited volume,
inch units, partial imports and refusal of a broken file.

**Known problems**

- Compatibility has been checked with Solid's exchange files and hand-authored AP203,
  AP214 and AP242 files. Files written by SolidWorks, Fusion, Onshape and FreeCAD still
  need a by-hand check.
- Import reads closed advanced B-reps. Offset surfaces, faceted or open surface bodies,
  assembly occurrences and non-rigid placements require a different export from the
  originating system. Colour, annotations and design history are outside this exchange.
- A spline trim that crosses its parameter seam, or a revolution with an unbounded
  radial generating line, can be refused. For swept surfaces or surfaces with implicit
  uniform knots, export with the 3D curve as the preferred trim. The refusal identifies
  the solid and boundary.

## v0.22 “Sketch on the part” (2026-12-02)

- In **Edit Sketch** on a flat face, click a support edge and press **Convert**. Shift-click
  for more edges, or click inside a face for its boundary. The teal lines, arcs and circles
  follow the part. Join drawn lines to their ends to close an outline.
- While drawing, snap to a corner, an edge or the centre of a round rim to keep a relation
  to it. Where projected edges overlap, the boundary of the sketch face takes priority,
  followed by the edge nearest the viewer along the sketch normal. Hold Alt for a free point. To dimension from a straight edge, pick it, Shift-click
  a sketch point, circle or parallel line, then press **Dimension** and edit **Value**.
- If an edge disappears, the sketch names it and what uses the sketch waits. Select the
  reference and use **Replace Reference** to pick again, or **Release Reference** to
  keep the geometry at its current position. A conflicting dimension is named in the tree.
- For a **Hole**, choose **From two edges**, then pick two straight edges of its face.
  Edit **Edge 1** and **Edge 2** to set the distances, or **Use X and Y** to keep the current
  centre and return to face coordinates. With X and Y, an intermediate point outside the face
  stays in the fields until the second coordinate puts it on the face. Escape cancels it.
- **Use Pick** on a failed Hole projects its last centre onto the new face, even if the
  original face's owner was removed. The status says whether it kept the centre or used
  the click. Documents with part references use file version 23.

`demos/v0.22.sh` resizes a flush boss and a bracket with a 7 mm bore, checks the two
ways of positioning the bore, repairs and releases a missing reference, checks a conflicting
dimension, and repairs the bore of a flange.

**Known problems**

- Part references need a named edge on an exact support body. A circle seen obliquely,
  an edge seen end-on, a silhouette or a freeform curve cannot be converted. A corner
  needs distinguishable incident faces. A sketch on a base plane cannot reference a body.
- The last successful sketch shape is available during the session. Opening a file whose
  reference is already missing shows its saved sketch coordinates until it can be solved again.

## v0.23 "Up to" (2026-12-02)

- **End and Depth on the result.** After **Extrude Cut**, the status gives its Blind
  depth and the Cut panel shows **End** and **Depth**. The Union made by **Extrude**
  has the same fields. Enter a depth to choose Blind. **Both sides** keeps its total
  depth centred on the sketch.
- **Through All** cuts in the chosen direction as the part grows. With **Both sides**,
  it cuts through in both directions.
- **Up to Face** ends a cut or boss at the picked named flat face's plane. Pick the
  face on the stock and enter **Up to Face** in **End**. The end follows the face as
  it moves and names it if it goes away.
- **Up to Next** cuts to the first exit from material or joins up to the first
  contact with material. It gives a reason when the boundary cannot be verified.
- Files with a non-Blind End use version 22. Blind extrusions keep the previous
  file representation.

`demos/v0.23.sh` checks five vents after thickening the wall, a 2 mm blind groove,
a boss that stays level with the rim of a growing enclosure, and a bore that stops
after its first wall. It checks exact volumes, a missing face, undo, redo and reopen.

**Known problems**

- Up to Next needs an exact body with flat faces and one perpendicular boundary
  across the profile's full bounding rectangle. It refuses stepped or partial
  boundaries and bodies with curved faces.
- Up to Face and Up to Next take one direction. Use Blind or Through All for
  Both sides. Non-Blind ends need a straight extrusion without draft.
- A new Cut starts Blind and must reach material at that depth before its End can
  be edited. The nested extrusion row retains its original Blind parameters.

## v0.25 “Sketch more” (2026-12-02)

- **Circle** takes a diameter in the toolbar. Pick a circle and press **Dimension** for a
  driving Ø dimension with arrows on both sides. Arcs and saved circle radius dimensions
  keep their R labels and values.
- **Centre Rectangle** starts at the centre. Click a corner or enter width and height in
  **Size**, for example `100 x 70`. Editing a side length keeps the centre at the midpoint
  of the construction diagonal. **Midpoint** also works on a Shift-picked point and line.
- In **Pick**, Shift-click drawing curves and a centreline, then press **Sketch Mirror**.
  For a row, pick the curves, press **Sketch Row**, type `5, 12mm, Y` in **Size** and press
  Return. Use X, Y, or Line with the direction line picked last. **Sketch Ring** takes the
  picked curves, a centre point and a count. Counts include the seed. Moving or resizing
  the seed updates its copies.
- **Offset** takes a picked circle or a connected chain of lines and arcs. Shift-pick the
  sides of a chain, press **Offset**, type the distance and press Return. A positive value
  offsets a loop outwards or an open path to its left, walking from its first free endpoint
  in point-ID order. A negative value selects the other side.
- **Trim** removes the clicked piece between crossings or between a crossing and an endpoint.
  Lines, circles and arcs split at shared points. The longest surviving piece keeps the
  original curve ID and its side-face name. A tie goes to the first piece along the stored
  curve direction. Corner angles and tangent contacts follow their surviving pieces. The
  status counts removed dimensions and relations. Each tool takes one named undo step.
- New sketch relations and construction guides select the new file format. A document
  using only older features keeps the format those features require.

`demos/v0.25.sh` builds a five-vent plate, four mirrored bosses, a concentric groove and a
trimmed keyhole. It undoes each document to empty, redoes it, saves and reopens it, then
checks the exact volume.

**Known problems**

- Sketch patterns keep the count entered at creation. There is no single spacing field for
  an existing row. Copies remain tied by sketch relations and dimensions.
- Trim needs distinct crossings. Tangencies and overlapping edges supply no cut. Offset
  uses the intersections of adjacent sides and can refuse tight corners or a collapsing arc.
- Drawing, dimensions and properties share one inspection of each solved sketch. The solve
  and the first inspection still run on the UI thread. A heavily constrained sketch can
  still stall the window.

## v0.16: History (2026-12-02)

- When a hole, round, chamfer, shell or feature repeat fails, the next feature uses the
  body the failed feature would have changed. A Cut or Union with a failed tool also
  passes its stock on. Select the failed row to read the reason. Later features that
  still have their faces build. A feature that needs a missing face gives its own
  reason. Rows wait when their input has no body. If an edit breaks a later feature,
  the status names the edit first, then says what failed and what still built.
- To cut a groove before an existing hole, select the Hole row and press **Roll Back**.
  Pick the displayed plate, start a sketch on its face and make the cut. **Roll Forward**
  shows the groove, the hole and the later features. The grey rows and the message under
  the tree show how far back you are. Undo and Redo include the inserted cut.
- The volume, mass and STL describe the body on screen. STEP writes the surviving exact
  body. Both exports name failed features left out, including on the command line. Roll forward
  to export the complete history. Saving at any point saves all the features, including failed ones.

**Known problems**

- You can look at the stock immediately before a feature pattern or feature mirror. To
  insert an operation there, choose the slot before its seed or after the repeat. The
  current file records the repeat's immediate input as its seed.
- A part with a failed feature can take longer to settle because the worker checks
  intermediate bodies to find which later features still build. Other limitations from
  v0.14.5 still apply.

## v0.21 "Enclosure" (2026-12-02)

- **Exact Shell.** Open the top of a rounded extrusion or a filleted box to make an
  enclosure. A 6 mm corner with a 2 mm wall has a true 4 mm inner radius. Bosses, holes,
  vents, notches and a bottom chamfer can follow on the exact solid.
- **Several openings.** Shift-click flat faces of one part, then press **Shell**. The
  openings survive Save and Open. A document with several openings uses file version 20.
- The floor and inner walls reference the faces they came from. The rim keeps its cap name.
  An offset the kernel refuses shows its reason beside the triangle result.

`demos/v0.21.sh` builds the enclosure, checks its volume after each feature and two edits,
and checks that both command-line STLs are closed. An independent STEP reader measures each
exported solid. The demo also reopens two- and three-opening parts and checks a narrow neck
that still requires triangles.

**Known problems**

- A neck narrower than two walls can split the cavity. The exact kernel can refuse that
  offset even when the triangle engine builds both chambers. Only flat faces can be opened.
- An offset junction without two identifiable supporting faces can still lack a stable pick.
- Walls have one thickness and run inward.

## v0.24 “Planes” (2026-12-02)

- **Plane** creates a reference plane. With no face selected it starts on Top. Use **From**
  to choose Front, Top or Right and **Distance** to move it. Pick one named flat face for an
  offset from that face, or Shift-pick a second parallel face to start halfway between them.
  Negative distance moves inwards from a picked face.
- Pick the border in the view or the row in the tree. The plane has a name and a visibility
  checkbox. It follows the faces below its features. If a face goes away, the plane names it.
  Select the Plane row, pick its replacement and press **Use Pick**. The app refuses a
  replacement whose body already depends on that plane.
- **Sketch on Face** also starts a sketch on the selected Plane. Extrude on a face-backed
  plane joins its support unless **Separate body** is checked. On an offset from a base plane,
  Extrude makes an independent part. Shift-select a body and a Plane for **Mirror**, or select
  the Plane and choose **Section**, then **On Face** to cut at its current position.
- Files with a Plane use version 19. The named face mirrors and picked-axis circular patterns
  introduced in v0.20 now write version 18. The app also reads those records saved as version 15
  by the original v0.20 build.

`demos/v0.24.sh` builds an angle bracket with two gussets, then extends it from 80 to 120 mm.
The gussets stay 10 mm from the ends. The script also covers a sketch at Top plus 20 mm,
Section on a Plane, a lost face and its repair, Undo, Redo and reopening.

**Known problems**

- A face-backed plane needs a named flat face on exact geometry. A midway plane uses the
  first face's orientation and joins a new extrusion to the first face's body by default.
  Repairing a lost midway reference asks for both faces.
- Section takes the selected plane's current position. Use **On Face** again to take its
  new position after an edit.

## v0.20 “Measure and mirror” (2026-12-02)

- **Mirror on a face.** Select a flat face and press **Mirror**. Edit the part and the
  mirror follows the named face. Enter Front, Top or Right in **Plane** to switch back to
  a standard plane. The offset is measured along the picked face's outward normal.
- **Circular Pattern on an axis.** Pick a cylindrical wall or a straight edge and press
  **Circular Pattern**. The pattern follows the named axis. Enter X, Y or Z in **Axis**
  to use a standard axis again.
- **Start from the selection.** A Hole, Cut or existing feature repeat starts in feature
  mode. Other selections start in whole-body mode. Use **Whole body** to switch modes
  for a repeatable seed.
- **Measure bores and edges.** Pick a cylindrical wall or circular rim for its diameter
  and axis. A second pick measures from that axis to another axis, a face, an edge or a
  point. Two straight edges give their shortest distance and, for non-parallel
  edges, their angle. Point-to-edge measurements give the shortest distance to the
  edge. Point and flat-face measurements keep their usual readouts.
- **Mass.** Enter **Density (g/cm³)** in the body's properties. It starts at 1. The mass
  appears under the volume in grams, or kilograms above 1,000 g. Density is saved with
  the item. A density other than 1 uses file version 18.
- A position heading names the selected item and, when it is nested, its parent frame.

`demos/v0.20.sh` checks a moving mirror plane, six bores following a moved boss, 7 mm
diameter, 15 and 20 mm offsets on a bracket wall, density and mass, and save and reopen.

**Known problems**

- Picked repeats require exact geometry with a unique name. If the reference is gone
  or split, use a standard plane or axis, or recreate the feature with a different pick.
  Files containing the new picked repeats require v0.20 or later.
- The extra Measure geometry comes from the exact body. Triangle-only bodies retain
  point and flat-face measurements, and diameter and axis are available for circular
  rims and cylindrical walls.

## v0.18: Exchange (2026-12-02)

- Click **Export STEP** beside **Export STL** to save the visible exact bodies to a
  millimetre STEP file. Cylinders, cones, spheres, tori and spline faces keep their
  geometry. Each solid takes its tree item's name, position and rotation.
- The same export runs without a window with `solid --export-step out.step part.solid`.
  The result counts the closed solids written. A tree item with disconnected pieces
  produces one named solid per piece.
- Preparation and writing run on workers. The status and CLI name each approximate
  or failed part left out and give its build reason. If no exact part remains, the
  export stops and preserves any existing output.

**Known problems**

- The test reader checks the shells and independently measures the files. Opening
  these files in SolidWorks, Fusion and FreeCAD remains to be checked.
- The curved sweep and square-to-round loft in the handle-and-funnel sample are
  approximate. Only its drafted extrusion exports. STEP import, colours and assembly
  structure are outside this version.

## v0.17 “Outlines” (2026-12-02)

A finished plate can have a different end without picking its fillet and hole again.

- In **Edit Sketch**, **Pick** a side and press **Delete**. The other sides and their shared
  points stay. The status names the curve and counts the dimensions and relations removed
  with it. **Undo** restores them together.
- Open ends are orange squares. Use **Line** from one end, place the new corners, then
  click the other end. Closing the chain fills it and rebuilds the part. **Escape** keeps
  completed segments so the next side can be drawn in a separate gesture. An open profile
  reports the sketch's name and leaves the last good body in view.
- A circle or a closed chain of lines and arcs makes an outline. A loop inside another cuts
  a hole. A magenta square marks a branch. A spur can meet a closed ring and the ring still
  fills. A chord that leaves two possible ways around the same curves makes that region
  ambiguous. Centrelines stay construction geometry and an open chain can still drive Sweep.
- A second island gets its own top and bottom. Features on the first keep their picks.
  A feature on a deleted side names the missing face or edge. Select the failed feature,
  click the replacement on its input body and press **Use Pick**.

**Known problems**

- Trim, Split and Offset are still later work. Crossing lines acquire a joint only where
  the drawing has a shared endpoint.
- Older files did not record whether a lone loose line was a path or a centreline. It opens
  as construction and remains available to Sweep. Loose closed rails, loose circles and
  explicitly listed legacy loops keep the bodies the older files described.
- A file reopened with an already-open profile can show the sketch and its failure. The
  previous body was held in memory during editing. Saving stores the drawing and picks.

## v0.15 “On the face” (2026-12-02)

- **Sketch on Face** remembers a named flat face. Make a plate thinner, wider or turn it, and a
  boss or pocket sketched on it follows. The sketch keeps its coordinates along the face. A cut
  can split the face into coplanar pieces and the sketch still has its plane.
- **Finish Sketch**, then **Extrude** joins the boss to its support. **Extrude Cut** cuts into
  the support. For an independent solid, check **Separate body** in the sketch's properties
  before Extrude. Shift-click still lets you choose a body explicitly.
- If the supporting face disappears, the sketch names it and its feature waits. Select the
  sketch in the tree, click a replacement flat face, then **Use Pick**. The same command
  attaches a fixed sketch from an older file. Only documents with attached sketches use
  file version 16.
- **Known problems.** A triangle-built body or a face without a lasting name can only start
  a fixed-plane sketch. With a changed composite support, the previous picture can remain
  until exact geometry supplies its plane. With exact evaluation disabled, a saved sketch
  on a composite can report that its face could not be verified.

## v0.19 "Everyday" (2026-12-02)

- **True elevations.** Front, Back, Top, Bottom, Right and Left start as parallel views, and
  orbit stays parallel. Use **Perspective** next to **Iso** to switch the model projection.
  Wheel zoom stays centred on the pointer. Sketch editing keeps its usual view.
- **Units and expressions in fields.** Enter `1in + 2mm`, `1.2cm`, `2ft` or `2*(3+4)`.
  Angles accept `deg` and `rad`. Lengths and angles return to millimetres and degrees after
  Return. Counts accept whole results such as `2+2`. A refusal names an unknown suffix.
- **Open a file that another copy already has open.** The window offers **Open Anyway** and
  **Cancel**, including from a command-line path. Save still checks for changes on disk.
- **Pattern along an edge.** Pick one straight edge of the seed and press **Linear Pattern**.
  It works on a body, a hole or a cut. The pattern follows the named edge when you edit the
  seed. Edit **Direction** to X, Y or Z to switch back to an axis. Negative spacing reverses a
  row. The new file version is used when a document contains an edge-directed pattern.

`demos/v0.19.sh` checks the elevations on frames, the Perspective button, typed units and
expressions, both answers to the open warning, and four bores following a slanted edge.

**Known problems**

- Edge directions need an exact input and a unique name. The worker can keep the previous
  picture while it resolves a changed edge. If the edge is gone or split, choose an axis or
  recreate the pattern with another edge.
- The open warning covers canonical paths in the same temporary directory, including symlinks.
  Hard links with different names and copies using different temporary directories can bypass it.
  OS locks are released when a process exits. Save's disk-version check still applies.
- The known problems under v0.14.5 still apply.

## v0.14.5: Delete acts on what was clicked (2026-12-01)

The tester who found that Delete removed the whole part rechecked v0.14.4: all eight of their
findings were gone or had become repairable, and one new thing followed from the change to
Delete. 990 tests; all fourteen demo scripts pass on a release build.

- **Delete after a click on the part acts on the feature that made the face or edge you
  clicked.** Click the boss, press Delete: the boss goes and the plate stays. Click the
  plate's own face: refused, with what is built on it and how to remove the whole part. In
  v0.14.4 either click removed the last feature in the tree. When what was clicked cannot be
  told (a body built from triangles, a face with no name, picks with different owners),
  Delete says to select the feature in the tree.
- **A face that is whole is no longer reported as split** when a fillet or chamfer on its
  border, below the feature, is deleted, suppressed or added.
- **A repair says what it did**: "Updated Hole 3", and when the new pick is on another face,
  "It moved from the top of Extrude 1 to the side of Extrude 1 along Line 1".
- A refused Delete names what to remove first ("Remove Mirror 1 first"). Undo of a whole
  part's deletion names the part and counts its items. A failure with features waiting on it
  is summed up in the status ("Hole 1 failed. 7 features wait for it"); each row and the
  selected item still give the detail.
- Empty fields are empty (a failed Hole's `X` and `Y` showed "Your text here"). The last
  picture stays on screen while the body a failed feature works on is being prepared.

**Known problems**

- This build was checked by its engineers, the demo scripts and the tests. The last look by
  someone who did not write the code was at v0.14.4.
- The known problems listed under v0.14.4 still apply.

**Architect's grade, given on 2026-12-02: 75 of 100** (90 passes; decision N-046). It is the
first grade, and it rests on the three reviews, the by-hand sessions and an audit of the code
at this tag by an engineer who wrote none of it.

| For | Points | What it lost them |
| --- | --- | --- |
| It does what it says | 22 of 25 | Nobody has pressed Open, Save or Replace inside the system's file panel. Nobody but its authors has tried v0.14.5. The README said parts are resized with handles; they are resized with numbers. |
| It tells the truth | 21 of 25 | A boss is left in the air when its plate is made thinner (the Union says so, and that is all). Save drops fields it does not know without a word. Opening an older file can build geometry to move a hole's anchor. |
| A SolidWorks user needs no guide | 12 of 20 | The last tester's verdict: close, but not without a guide. The known problems above are why. |
| The code can be kept | 13 of 20 | The audit's mark. A sketch of 200 lines takes 46 to 480 ms a solve on the UI thread; selecting a row prepares every part's recipe again; rules of modelling live in the window's code; work that is already obsolete can keep a worker busy; two files are every engineer's meeting point. |
| The record is honest | 7 of 10 | Seven statements in `docs/ARCHITECTURE.md` and two in the README were no longer true. They are corrected with this grade. |

v0.15 to v0.19 are aimed at the third row and the first fault of the second. The audit's
repairs are aimed at the fourth: the small ones are in work now, the large ones follow when
the five versions have landed.

## v0.14.4: Delete removes the feature, and repairs that work (2026-12-01)

A third by-hand session, on v0.14.3, said: fillets and chamfers stay on their edges as
promised; holes, Shell and anything after a failure are fragile; and the first thing that
will trip a person is Delete. 972 tests; all fourteen demo scripts pass on a release build.

**Delete**

- **Delete removes the feature that is selected, not the part.** Select "Chamfer 1", press
  Delete, and the chamfer goes; the part stays. This works on a feature in the middle of the
  tree too. Deleting a Cut or a Union keeps the body and removes the tools with their
  sketches; deleting an Intersect, or a pattern or mirror of a whole body, leaves its inputs
  as separate bodies. Before, Delete on the last feature removed the whole part.
- **Shift+Delete removes the whole part**, from any of its rows (the key, or the Delete
  button with Shift held).
- Every undo step has a name ("Undo deletion of Chamfer 1").

**Features that hold when the part changes**

- **A hole stays where it was put.** It used to keep its offset from the middle of its face,
  so a hole at X -40 slid to -90 when the plate grew to one side. Its place is now fixed in
  the part and follows its face only along the face's normal; `X` and `Y` in the panel are
  still measured from the middle of the face and so change when the face grows. Documents
  with such holes write file version 14; older files open to the holes they had.
- **A Shell that built at 160 mm builds at 200 mm.** The pick was replaced by the middle of
  the face's first triangle, which on a rounded plate was a sliver at the rim.
- **A failed feature can be repaired wherever it is in the tree.** Select it (failed or
  suppressed): the view shows the body it works on, and **Use Pick**, `X`, `Y` and `Centre`
  are there. Use Pick on a Hole chooses the face and leaves the hole in its place when that
  place is on the piece picked. A face that a cut has split asks for a pick.
- **A feature says why it really failed.** Features above a failed one read "(waiting)" and
  name it ("Fillet 1 waits for Mirror 1, which failed: ..."); only the one that failed by
  itself reads "(failed)". Repairing that one brings the others back.

**Smaller things**

- **A cut's size is a Depth**, a positive number that always cuts into the body. Typing 3
  where a cut's tool read -10 used to put the cutter in the air above the part.
- **A combination that changes nothing, or falls apart, says so**: "The cut removes no
  material", "The tool adds no material", "The bodies do not touch" (a boss left above a
  plate that was made thinner).
- A new row of holes starts on the body: its first axis and spacing are chosen from where
  the hole is and how far its face extends.
- **Escape in the Line tool keeps what was drawn**, as an open path.
- A face or edge a command has used is no longer lit afterwards. A suppressed Shell does not
  read "(failed)". Refusals say "a part of its own" where they said "a body that is not part
  of another", and "The circle is too small to draw".

**Known problems**

- One side of a rectangle cannot be deleted by itself: the whole outline goes. An outline
  drawn again in its place is a new one, so a feature on the old one fails and is repaired
  with Use Pick.
- A feature above a failed one waits; it is not built on the last good body below.
- A sketch on a face does not follow its face (a boss can be left above a plate made
  thinner; the Union now says that its bodies do not touch).
- A shell of a body made of several features comes from the triangle engine and reads
  "about".
- A second copy of Solid opens a file the first has open without a warning. Fields take no
  units or arithmetic. Pressing Open, Save or Replace inside the system's own file panel is
  still unchecked.

## v0.14.3: the exact result is quick again (2026-12-01)

Three rounds of added checks and names had made the exact build four to six times slower than
in v0.6, which nobody had measured as a whole. 954 tests; all fourteen demo scripts pass on a
release build.

- **The exact result arrives in under a second again on the samples.** A cold exact build on
  an idle machine: flange 0.93 s (3.0 s in v0.14.2, 0.63 s in v0.6), bracket 0.93 s (2.7 s,
  0.67 s), plate 0.19 s (0.62 s, 0.12 s). No check was weakened: the boolean and finish
  checks were measuring the same bodies again and again and now reuse what is already
  measured. The exported STLs are byte for byte what v0.14.2 wrote. In the window the exact
  body takes a little longer than these figures (about 1.3 to 1.5 s on the bracket and the
  flange), because it also carries the names of its faces and edges.
- **A build that runs out of time is tried again.** After 200 ms of quiet the exact build
  gets 5 seconds of processor time, then 10, then 15, and the row reads "checking exact
  geometry again" meanwhile. Only after the third attempt does a body settle as
  "approximate: the exact build timed out". Time spent waiting for a processor behind other
  programs no longer counts against the build.

**Known problems**

- A kernel operation that never returns still keeps one thread busy until Solid quits.
- At the panel's default width a long reason is cut at the end of its row; the status bar
  has the whole text.
- A sketch on a face does not follow its face. A second copy of Solid opens a file the first
  has open without a warning. Pressing Open, Save or Replace inside the system's own file
  panel is still unchecked.

## v0.14.2: more parts end exact, and names that hold (2026-12-01)

The kernel engineer's share of the second by-hand session and of the third review: why so
many ordinary parts stayed "about", and fourteen faults in names and in the exact path's
checks. With it every confirmed finding of all three reviews and both by-hand sessions is
closed, except those listed below. 950 tests; all fourteen demo scripts pass on a release
build.

**More parts end exact**

- **A plate, a boss joined to it, a fillet: exact.** A Fillet or Chamfer on a Union or a Cut
  is built by the kernel and accepted only if the volume it changes is no more than the
  picked edges can account for. Before, every such part fell back to triangles for good.
- **The limits of eight are 32**: boolean tools, holes in one sketch, hole entries and
  pattern copies. A bolt circle of 32 is exact in one to two seconds; at 33 the body is
  approximate and says so.
- **A body that is "about" says why**, in the row where "checking exact geometry" appears:
  "approximate: a ball inside a combination is built from triangles", "approximate: the
  exact build timed out".
- On a body the triangle engine built, a fillet at a boss's foot no longer cuts a ledge into
  the plate (an 80 mm edge picked as 70 mm and a chamfer stopped short).

**Names that hold**

- **A file Solid wrote always reopens.** Files of every version from 1 to 13, with every kind
  of item, gain a named Fillet and reopen in a fresh process. Naming a pick on an early file
  whose items include id zero used to write a file that was refused. A name the reader
  cannot use falls back to the stored point, with a notice.
- **A pick is found again only close to where it was.** A Chamfer pressed just before the
  exact body arrived could land 17 mm away; it is now refused with "The edge is no longer at
  the stored point. Pick it again".
- **A face's name says which outline of the sketch made it.** A Hole no longer moves to
  another outline when its own is deleted, and resizing a different body in a Union no
  longer takes the name from an untouched face.
- A Hole on a loft's end follows its section; a loft's sides stay point picks. Duplicate
  never hands out a deleted line's id again. A Hole saved with `SOLID_ENGINE=mesh` opens to
  the same hole without it.
- **A failed feature can be repaired in place.** An off-face Hole keeps `X`, `Y` and
  `Centre`. For a face that was split, or any lost pick: Suppress the feature, pick the
  piece you want on the body below, and press **Use Pick**. One undo step.
- A message about a missing face or edge uses the document's current names, and calls an
  item that is gone by its last name with "(removed)".

**Checks and labels**

- An intersection is accepted only if it also lies inside both of its inputs (two cylinders
  0.1 mm across were certified as the whole of the first).
- A 1 mm pocket in a 4 m block is cut; "would not remove any material" is judged against the
  cut, not the block.
- A picked face's or edge's readout says "about" when it comes from triangles.

**Known problems**

- **The exact result takes longer than it did in v0.6**: about 3 s on the bracket and flange
  samples and 0.7 s on the plate, against 0.7 s and 0.1 s. The preview is as fast as ever.
  The checks and names added since are the suspects; being worked on (v0.14.3).
- On a busy or slower machine such a build can pass the five-second limit and leave the body
  "approximate: the exact build timed out" until the next edit.
- At the panel's default width a long reason is cut at the end of its row; the status bar
  has the whole text.
- A sketch on a face still does not follow its face. A second copy of Solid opens a file the
  first has open without a warning. Pressing Open, Save or Replace inside the system's own
  file panel is still unchecked.

## v0.14.1: a panel that holds still, files that always reopen (2026-12-01)

A second by-hand session (on v0.6.3) and a third independent review (of v0.14 and the day's
fixes, twenty-one confirmed faults) came back. This release has what they found in the
properties panel, the swap from preview to exact, patterns, messages and STL export. The
findings in names and in the kernel follow in v0.14.2. 910 tests; all fourteen demo scripts
pass on a release build.

**Nothing moves under the hand**

- **The properties panel holds still when the exact body arrives.** Sizes, mass properties
  and the build state have fixed rows of their own. Before, every field below them jumped up
  by 20 to 40 points, and a number typed into what had been Position X changed Position Y.
- **A measurement survives the swap**: its numbers are worked out again on the exact body
  and it is cleared only when a picked point can no longer be found.
- **A click on a body between an edit and its next picture is kept** and applied when the
  picture arrives, where it used to be refused with "Wait for the body to rebuild".
- **Escape cancels a Move or Rotate drag** and puts the body back.
- **Only a person's action cancels a "press again to discard" warning.** A build finishing in
  the background no longer does.

**Files**

- **A file Solid wrote always reopens.** A pattern nested in a Union whose seed was removed
  could be saved as a file that was then refused ("invalid retained pattern preview"). The
  document no longer keeps a pattern's last good recipe at all: nothing a build produces is
  stored, and a build no longer changes what will be saved. Files that hold such a recipe
  open, and the recipe is ignored.
- **A feature that fails shows the body below it**, by every road: when it is made, after
  undo and redo, and after the file is opened again (a failed Fillet used to open as an
  empty view).

**Patterns, holes and messages**

- A status about a pattern's copies comes from where the holes really are ("all copies
  coincide" appeared beside six distinct bores). Copies that add or remove nothing say so,
  with what to change.
- A part that only touches the mirror plane counts as lying on one side of it.
- **A refused Delete says what uses the item and what to do**: "Sketch 1 is used by Extrude
  1. Delete Extrude 1 to remove both", "Remove Feature takes Fillet 1 off and keeps Box 1".
- Escape right after pressing a feature command says "Hole cancelled". A status names a part
  by the item at the top of its tree.
- **The object list shows whole names in deep trees.** `Centre` in the Hole panel looks like
  the button it is.

**STL**

- A gap that 32-bit rounding closes is refused whatever the shapes of the two faces (a
  smaller face landing inside a larger one got through). Parts that already touch along an
  edge or a face are no longer refused after being turned by a quarter or a full turn.

**Known problems**

- Still in this build, fixed in v0.14.2: saving after adding a Fillet, Chamfer, Shell or
  Hole to a part from an early file whose items include id zero writes a file that will not
  reopen; a Chamfer or Fillet pressed just before the exact body arrives can land on a
  distant edge; a Hole can move to another outline of the same sketch when its own outline
  is deleted; a Hole or Fillet on a Loft can end up on the wrong end; a 1 mm pocket in a
  very large block is refused as removing nothing; the other names findings of the third
  review (`docs/notes/2026-12-01/review-v0.14-and-fixes.md`).
- A fillet on a plate with a joined boss, a pattern of more than eight and a boolean with
  more than eight tools still read "about", with no reason shown (v0.14.2).
- On a busy machine an exact build can run past its five-second limit and leave the body
  "about" until the next edit.
- A second copy of Solid opens a file the first already has open without a warning (Save in
  the second is refused).

## v0.14 "Names" (2026-12-01)

- Fillet, Chamfer, Shell and Hole remember the faces and edges they were put on. Stretch a
  60 mm plate to 200 mm and its fillet stays on the short end. Enlarge a hole and its rim
  keeps its chamfer. A blind hole follows its face when the plate gets thicker or turns.
- Removing a picked edge keeps the last good part on screen. The failed feature names the
  missing edge, including the sketch line that made its side. If a cut divides a face into
  two possible pieces, the feature asks for another pick.
- A pick made while the preview is on screen gets its name when the finishing command
  succeeds. Undo takes back the whole command in one step. Saving a named finish uses file
  version 13. Older parts keep their original point picks and can still be edited.

**Known problems**

- A sketch placed on a face keeps the plane it had when it was made. Moving the face later
  still leaves the sketch behind.
- A mesh-only input, indistinguishable pattern copies, a side of a tapered rectangular loft,
  or a face with several possible origins can still give a new feature a point pick. Such a
  pick can move to another edge after a large edit. The properties of a saved named finish
  report a failure if its input can no longer verify the name.
- After an edit that moves a named part, the last good picture can stay on screen until the
  exact worker finds it. Opening a named part for the first time can show “building” for
  this interval.

## v0.6.3: Sketch Fillet with dimensions, and features that repeat (2026-12-01)

The last of what the two reviews and the by-hand session found, in sketches, patterns and
holes. With it every confirmed finding of both reviews is closed. 844 tests; all thirteen
demo scripts pass on a release build.

**Sketching**

- **Sketch Fillet and dimensions work together, in either order.** A rounded corner keeps its
  corner: it stays as a construction point where the two sides would meet, and every
  dimension and relation that was on it stays on it. A rectangle dimensioned 90 by 60 is
  still 90 by 60 overall after its corners are rounded, and the radius can be changed
  afterwards. To dimension the overall width of a rounded rectangle, pick two kept corners
  (or the rounded side) and press Dimension.
- Rounding many corners at once costs one solve of the sketch, not one per corner (the
  corners of 32 rectangles: 15.7 s before, 0.29 s now).
- A second radius dimension on an arc that Equal already ties to a driving radius is refused
  as redundant. An arc tied by Equal that is not part of a corner resizes with the rest.
- Sketch Fillet pressed with nothing picked switches to Pick. Escape in a sketch cancels
  what is in progress, then clears the picks, then returns to Pick; it never finishes the
  sketch.

**Features that repeat**

- **A pattern or a mirror of a patterned feature repeats those features** on the same body,
  with the `Whole body` box to copy the part instead. Mirror starts with the box off when the
  part lies on both sides of the plane (it used to fill every hole that was not symmetric)
  and on when the part lies on one side.
- **Remove Feature on the feature a pattern repeats is refused**, naming the pattern. Before,
  the pattern silently went on to copy the whole part. Suppressing the repeated feature
  suppresses its copies. A Cut or a Union can be suppressed.
- **A hole stays on the face it was drilled on**: `X`, `Y`, `Centre` and the drill decide the
  face in one way. A hole copied onto a slanted face is open at its entry. Three equal bores
  give the same answer to the same fillet.
- A pattern that fails keeps showing its last good body after undo, redo and reopening the
  file. A circular pattern whose copies all land on the seed says so.
- **The properties panel shows "Building Hole" (or the command in flight) and takes no typing
  for the item that was selected before.** A new hole's status reads "Preparing Hole 2
  coordinates" until its `X`, `Y` and `Centre` can be used.
- After Finish Sketch on a face of a body the status says how to get a boss or a cut
  ("Extrude makes a separate body. Shift-click a body first to add or cut").
- An STL of two surfaces that 32-bit rounding would bring together is refused, with the
  advice to move the model closer to the origin.
- `samples/bracket.solid`: its bore is centred on its boss.

**Files**

- A document writes file version 11 when it suppresses a Cut or a Union or keeps a failed
  pattern's last good row, and version 12 when it has kept corners or a pattern of patterned
  features. Other documents still write version 10. Every older version opens.

**Known problems**

- On a large part a new hole's `X` and `Y` take a few seconds to become usable (3 to 4 s on
  the bracket sample): they wait for the exact body.
- A boss sketched on a face is a separate body unless the body is Shift-clicked before
  Extrude; a hole drilled in the boss before the Union stops at the plate.
- The standard views are in perspective outside a sketch. Fields take no units or arithmetic
  ("12mm", "3+4").
- A feature still remembers its edge or face as a point (v0.14 gives them names).
- Pressing Open, Save or Replace inside the system's own file panel is still unchecked.

## v0.6.2: the exact path, checked against itself (2026-12-01)

The independent review of v0.6 found places where the exact kernel's answer was accepted
without being checked: an export enclosing twice the body's volume, an intersection larger
than its inputs, a shell that came back after its cavity had closed. Fourteen of its findings
are fixed here. 808 tests; all thirteen demo scripts pass on a release build.

**An exact body is never wrong in silence**

- **The triangles of an exact body are checked against it.** A result is shown, measured and
  exported as exact only if its triangles are closed and enclose the exact volume, within the
  body's surface area times the 0.05 mm chord. A result that fails keeps its preview. The
  fault that showed this, a shell on a tapered body exporting 157.5 mm3 for a body of 78.7,
  is fixed.
- **A boolean's result is checked against its inputs.** An intersection is no larger than
  either part, a cut no larger than its base, a union between its largest part and their sum.
- **A shell cannot reopen.** Once a thickness closes the cavity, every larger one is refused
  too ("The wall is too thick to leave a cavity. Reduce its thickness").
- **Extrude Cut looks for the material under the sketch's own outline**, not at the middle of
  the whole body, and refuses a cut that would remove nothing ("Extrude Cut would not remove
  any material. Move the sketch onto the body").
- **One chord rule for every exact face.** A cylinder of 5 m radius exports with 704 sides
  instead of 72: the facets were up to 4.76 mm inside the surface and are now within 0.05 mm.

**Faces and numbers say what they are**

- **A flat face is a flat face on every plane.** A part sketched on the Right plane, or
  extruded the other way, takes a Hole, a Shell pick and a Sketch on Face again, and Centre
  works on it. Before, such a face was called "Curved" once the exact result arrived.
- **Only the kernel's numbers look exact.** Three decimals without "about" appear only for a
  body the kernel built and that passed the checks. Everything measured from triangles reads
  "about", and an export says which bodies came from the triangle engine.
- A size reads as precisely as a volume (a 99999.999 mm box is no longer shown as 100000).
- A sketch whose circle crosses its rectangle's side shows its real area and fill, and
  extrudes with the circle's centre inside or outside the rectangle.

**Time, memory and limits**

- One kernel operation that times out no longer makes every later body wait five seconds,
  and a body with no preview that fails for that reason says "Exact geometry timed out. Try
  the build again". Visible bodies are refined before hidden ones.
- A failed build frees what it cached.
- A plate with eight holes is exact (the limit of eight tools counted the plate itself). A
  rectangle drawn in a sketch lofts exactly, as a literal one does.

**Known problems**

- Still in this build, fixed in v0.6.3: Sketch Fillet on a dimensioned rectangle is refused,
  and a rounded one refuses a radius change once a side is dimensioned; a Mirror of a part
  that lies on both sides of the plane fills the holes that are not symmetric; typing right
  after pressing Hole can change the previous feature; Remove Feature on the hole a pattern
  repeats turns the pattern into copies of the whole part; an STL of two bodies that 32-bit
  rounding brings together is still written.
- The exact path does not claim exactness for features below 0.05 mm, patterns of more than
  eight, more than eight tools in one boolean, combinations containing a ball, a pointed cone
  or a torus, curved sweeps and the square-to-circle loft: those bodies come from the
  triangle engine and say "about".
- A kernel operation that never returns keeps one thread busy until Solid quits.
- A feature still remembers its edge or face as a point (v0.14 gives them names).

## v0.6.1: fixes in saving, the view and the swap to exact (2026-12-01)

Two independent reviews (nineteen confirmed faults in v0.11 to v0.12.1, twenty in v0.6) and a
by-hand session on v0.13 came back the same afternoon. This release has what they found in
saving and export, in the view, the section and Measure, and in the moment the exact result
replaces the preview. The rest follows in v0.6.2. 785 tests; all thirteen demo scripts pass on
a release build.

**Your work is safer**

- **Save never replaces a file this document did not read or write.** If a file has appeared
  under the name a new document was started with, or the file was changed on disk by another
  program or a second copy of Solid, Save refuses, says so and keeps the document modified.
  Save As is the way out.
- **A "press again to discard" warning is cancelled by anything else.** After New, Open, Quit
  or closing the window with unsaved changes, only an immediate repeat confirms. Before, Escape
  during On Face left the warning armed and the next New threw the document away.
- **Export STL goes through the same writer as Save**: a link stays a link, a file keeps its
  permissions, a read-only file is refused. The file is written off the UI thread.
- **An STL is refused only when 32-bit rounding really changes the body** (its size or volume
  by more than 0.1 percent, or a surface that is no longer closed), and each refusal names its
  own cause. A part with hair-thin features, which was refused as "too far from the origin",
  now exports.

**Looking and measuring**

- **Dragging the section plane is smooth.** On a plate with 32 bores the cap went from two
  million triangles to 66,000, and the work per drag step on the UI thread from 250 ms to
  under 0.1 ms. Escape during the drag puts the plane back.
- **Measure's label says what its number is**: "10 mm gap", "12.146 mm to face", or a plain
  distance, drawn square to the face where that is what it measures, with the line between
  the two picks as a fainter guide.
- Zooming far into a sketch on a face no longer stops the drawing tools. Pick's reach is
  measured on the screen at any orbit angle. A dimension of -90 degrees draws a quarter turn.
- Where a Move or Rotate handle overlaps the section arrow, the one drawn in front is the one
  grabbed. On Face ends when another tool or command is chosen.
- Axis and grid lines keep an even weight at any angle (the green axis looked dashed).
- A sketch with hundreds of angle dimensions no longer slows a drag.

**When the exact result replaces the preview**

- **Fillet and Chamfer act on every edge only when the body itself is selected.** A picked
  edge that cannot be found on the new body is reported, never silently dropped.
- Two picks that become the same edge or face are one pick.
- A command pressed just before the replacement is no longer lost (a Hole could vanish), and
  a result that cannot be applied says why.
- Nothing is replaced under a held button: a click that started on the preview selects what
  was pressed, and a result that arrives during a drag is shown after release.
- A measurement is cleared, with a word in the status, when the body under it is replaced.
- The replacement itself does its work off the UI thread.

**Known problems**

- Still in this build, fixed in v0.6.2: Sketch Fillet on a dimensioned rectangle is refused,
  and a rounded one refuses a radius change once a side is dimensioned; a Mirror of a part
  that lies on both sides of the plane fills the holes that are not symmetric; typing right
  after pressing Hole can change the previous feature; a flat face of a part sketched on the
  Right plane can be called "Curved" and refuse a Hole once the exact result is in; the
  kernel findings of the v0.6 review (`docs/notes/2026-12-01/review-v0.6.md`).
- Pressing Open, Save or Replace inside the system's own file panel is still unchecked.

## v0.6 Exact (2026-12-01)

Edit a size or a sketch and the usual mesh appears first. After 200 ms of quiet, a second worker builds the exact body. The measure line says “checking exact geometry” until it settles. The picture, selectable parts and properties update together. Keep editing and the worker drops the superseded result.

- A cylinder of radius 3 mm and height 20 mm reads 565.487 mm³. Rounding all twelve edges of a 20 × 12 × 16 mm box at 1 mm gives 3800.136 mm³. A 1 mm shell with its top open leaves 1068 mm³. Exact volume, area and centre show up to three decimal places.
- A cylinder wall is one selectable face with two rims. Shaded Edges leaves smooth joins clear. A circular hole crossing the side of a rectangular sketch extrudes as a notch. A hole that only touches from inside explains how to fix the zero-thickness wall.
- A preview stays on screen if the exact operation fails or times out. Set `SOLID_ENGINE=mesh` to keep using the previous engine everywhere. An interactive STL export started during refinement identifies the preview it used.

**Known problems**

- Combinations containing a ball, a pointed cone or a torus, and patterns or combinations with more than eight copies or tools, use the mesh result. So do curved sweeps, square-to-circle lofts, noncircular drafts, shells on composite bodies and fillets or chamfers directly on a union.
- A saved pick is still a point. A large edit can move a finish to a different edge. If a kernel operation loops forever, its thread can stay busy until Solid quits. The caller gives up after five seconds.

## v0.13: Icons (2026-12-01)

- **Find a toolbar command by its icon.** All 70 buttons have a slate-blue icon above
  the command name in modeling and sketch mode, including the six standard views
  and On Face in the Section strip. Select, Move, Rotate, Measure, the current
  sketch tool, Section, On Face and the display mode light up when active.
- **Keep the space for the model.** The command rows still take 120 points in either
  mode. The buttons keep the same names for keyboard and accessibility tools.
- **Move stays put at the horizon.** A drag that starts on the horizon in Front view
  could send the selected body toward the eye. That drag now stays still.

Checked on a hidden release window at 1× and 2×. 714 tests and all twelve demo scripts pass.
The v0.12 demo now reads the first-row buttons at y=3, the top of their taller button faces.

**Known problems**

- At 1×, closely related icons such as Shell and Hole are easier to tell apart by
  their labels.
- The known problems listed under v0.10.6 still apply.

## v0.12.1: the file panels and Quit, checked (2026-12-01)

Open, Save As, Export STL and Quit had never been checked by anyone, because each goes through
macOS itself. An engineer drove them through AppKit on a release build and fixed two faults.
713 tests; all twelve demo scripts pass on a release build.

- **The application menu reads "Quit Solid".** It read "Quit Target".
- **A name typed without its extension no longer overwrites a file the panel never showed.**
  Typing `bracket` in Save As or Export STL where `bracket.solid` or `bracket.stl` already
  exists now keeps that file and asks for the full name.
- **Checked and working**: Cmd-Q, the menu's Quit and the window's close button, each with and
  without unsaved changes, and while an Open or a slow Save is still under way (nothing is
  lost; the first request with unsaved changes warns, the second quits). Each file panel
  comes up, and Cancel leaves the document, the title and the disk as they were. A chosen
  file opens, saves and exports correctly, and the exported STL is byte for byte what
  `solid --export-stl` writes.
- `demos/manual/dialogs.sh` repeats the check. It is not part of the regression net, because
  the system's panels can flash on screen while it runs.

**Known problems**

- **Not checked: pressing Open, Save or Replace inside the system's own panel.** The check
  answered the panel through the reply path Makepad uses for a hosted app, and pressed Cancel
  for real. A person should click through each once.
- Not checked: a real keyboard and mouse, the menu being tracked by hand.
- On a disk that has no hard links, a name typed without its extension is refused: type the
  full name.

## v0.12 "Views and dimensions" (2026-12-01)

`demos/v0.12.sh` checks a sketch over a 12 mm through-hole, a rectangle's witness lines and
arrowheads, eight driving dimensions, all six standard views, a section dragged through the
plate and placed on the boss's 25° face, and a measured boss height of 12 mm. The hole and the
sketch circle agree at all 48 sampled angles on the frame. After reopening, the view operations
leave the title clean and the undo history empty. Saving writes the same bytes. All eleven
demo scripts and 696 tests pass on the release build.

**What you can now do**

- Sketch in parallel projection. A face-on sketch keeps its old scale and pointer positions
  while geometry above and below it lines up. Orbit still works in the sketch. Finish Sketch
  restores the perspective view you were using.
- Choose **Front**, **Back**, **Top**, **Bottom**, **Right** or **Left**. The first toolbar
  row fits at the starting 1320-point width.
- With **Section** on, drag the teal arrow through the part. The cap and **Section Offset**
  follow as you drag. **On Face** briefly shows the whole body so you can pick a flat face.
  **Section Plane** reads **Face** afterwards, and the offset is measured along that face's
  normal. **Flip** still changes which side is kept.
- Read lengths and distances with witness lines and arrows, radii with a leader, and angles
  with an arc. Click the same dimension number to edit it.
- With **Measure**, a flat face as the second pick adds the perpendicular distance from the
  first point. For two nonparallel flat faces the view label gives that square distance. The
  status still gives the distance between picks and its X, Y and Z components. The magenta
  guide continues to join the two picked points.

**Known problems**

- Geometry clipped away in a section can leave finished sketch outlines visible in front of
  the cut. The cap still follows the mesh on curved surfaces.
- A section arrow seen end-on reads as a small grip. Drag it up or down, or orbit to expose
  its shaft.
- Dimension strokes get close to their labels in a crowded or zoomed-out view. A zero-degree
  angle has no arc. For lines that meet far outside the sketch, the angle arc appears beside
  its label with the same turn.
- Section dragging was checked on the demo meshes. Large, dense meshes and a high-density
  display were outside the window check.

## v0.11 "Repeat and place" (2026-12-01)

**What you can now do**

1. Drill one **Hole** in a plate, select it and press **Linear Pattern**. The three
   starting instances share one plate. Set **Count** to four or five and edit **Spacing**.
   A **Circular Pattern** of a Cut makes a bolt circle by repeating its cutting tools.
   A Cut or Union uses its first input as the base and repeats each subsequent tool.
2. Tick **Whole body** to copy the complete part. The box starts clear for patterns of a
   Hole or Cut and ticked for patterns of a Union and for Mirror. In feature mode,
   **Keep Original** on a Mirror controls whether the original feature stays on the base.
   Changing either switch is one undo step. If a hole copy misses the body, the tree marks
   the repeat as failed, the reason names the copy and the last good body stays visible.
3. Select the Hole, including one under a pattern. Its **X** and **Y** fields follow the
   horizontal and vertical axes of a sketch on that face. Zero is halfway across the
   picked face's extent in each direction. Type either offset, or press **Centre** to set
   both to zero. A point outside the face is refused. The other holes in a pattern follow.
4. In a sketch, use **Pick** and Shift-click the corners to round. **Sketch Fillet** uses
   one radius and adds an Equal relation for each additional arc. Edit **Value** to resize
   them together. A corner that cannot be trimmed refuses the whole selection in one go.

The writer uses file version **10**. Versions 1 through 9 still open. Patterns and mirrors
from those files retain their whole-body geometry. The hidden-window demo is
`demos/v0.11.sh`. It also checks the positions of all five bores in the exported plate.

**Known problems**

- A face is still remembered by its point and normal. A large edit to the input can
  move or remove the supporting face. If the face cannot be found, its offsets are unavailable.
- The midpoint of a concave face or an annulus can lie outside its material. **Centre**
  refuses that position. A feature row's initial pitch can also miss a narrow or irregular
  part. Edit the axis, spacing or hole position to bring the copies onto it.
- The mesh backend still facets round surfaces. The document's existing 4,096-instance
  budget counts repeated source subtrees conservatively, including for feature repeats.

## v0.10.6: outlines that touch (2026-12-01)

The first thing on the by-hand sessions' list of what still trips people: outlines that only
touch were refused as "overlapping". 682 tests; all ten demo scripts pass on a release build.

- **Outlines that touch at a point from outside fill and extrude**: two tangent circles, a
  circle tangent to a rectangle from outside, a corner of one outline on a side of another, an
  outline that touches itself at a point.
- **What still cannot be built says why, in its own words**: "The hole touches the edge" (a
  hole tangent to its plate's side from inside), "Two holes touch", "Two outlines share a
  side". Outlines that really cross or lie on top of each other are refused as before ("Two
  outlines overlap").

**Known problems**

- **A hole that touches its plate's edge is still refused.** The mesh engine cannot close that
  body (the wall has no thickness along one line); it leaves the model open, and a fillet or
  shell on it then fails. Move the hole a hair inside, or wait for the exact kernel.
- Seen on the window after the tag, by hand: the README's tour works as written, the four
  samples open and look right, touching outlines extrude to the exact volume, a hole touching
  the edge is named as the cause, Select in a sketch stops drawing, and a 6 mm fillet on the
  bracket is refused with the good body kept. From that session, not fixed:
  - **A fillet or chamfer can move to a different edge after a large edit below it.** On the
    README's own tour, a fillet on the block's short end edge sits on the long top edge after
    the sketch's side is changed from 40 to 60. A feature remembers its edge as a point
    (decision N-019); lasting names come with the exact kernel.
  - When a fillet does not fit, the features above it also read "(failed)" with its reason.
  - A sketch whose hole touches the edge still gets an "Extrude 1 (failed)" row when Extrude
    is pressed, instead of being refused before anything is added.
  - Measuring two points on one face: the label is right, but the status bar still ends
    "Faces parallel, 0 mm apart". Measure's status can name the first pick where it means the
    second.
  - Clicking a face or an edge says "Selected Extrude 1" on the left of the status bar; what
    was picked is only on the right.
- Everything listed under v0.10.5, v0.10.4 and v0.10.3 still applies.

## v0.10.5: three fixes from the last by-hand check (2026-12-01)

An engineer checked v0.10.4 by hand on a hidden window: its six fixes behave, the README's tour
works as written, the four samples open and look right. They also found three things, fixed
here with tests (667 in all). All ten demo scripts pass on a release build.

- **A fillet or chamfer that does not fit is refused, never built wrong.** On
  `samples/bracket.solid`, raising the boss fillet from 4 to 5, 6 or 7 mm built a disc under the
  plate without a word. Now any fillet or chamfer whose result would stick out of the box around
  the body it was made on is refused ("A 6 mm fillet does not fit here"): the row reads
  "(failed)", the last good body stays, Undo takes it back.
- **Select in a sketch stops drawing**: the top row's Select switches to the sketch's Pick tool
  (before, the drawing tool stayed active and two more clicks drew a second rectangle).
- A measurement between two points on the same face shows their distance, not "0 mm apart".

**Known problems**

- **Not seen on the window**: written blind in ten minutes and checked by unit tests, the demo
  scripts and a command-line build of the bracket at 6 mm (refused, as it should be).
- Confirmed on the window for v0.10.4 by the same session: the remote control's quit on unsaved
  changes; window close asking twice; Save with a path or an unclosed outline in progress; a
  measurement cleared by Delete and Undo; a read-only file refused with its mode kept; Fix on
  several points. Not tried, because injected input is not an honest stand-in: Cmd-Q and the
  menu's Quit.
- Small things from that session, not fixed: after Save the status shows the whole path (Open
  shows the name); a third pattern copy that lands off the part changes nothing and says
  nothing; a path's segments are dashed like a centreline's.
- Everything listed under v0.10.4 and v0.10.3 still applies.

## v0.10.4: six fixes from the third review (2026-12-01)

A third independent review read the last three hours of code and confirmed sixteen faults. The
six that a person can reach in an ordinary session are fixed here, each with a test (665 tests
in all). All ten demo scripts pass on a release build, and none was changed.

- **Quit asks before it discards.** Cmd-Q and the menu's Quit go through the same guard as
  closing the window ("This document has unsaved changes. Close again to discard them"), and
  both are refused while a file is being saved or opened. (The remote control's `quit`, which
  the demo scripts use, still ends the app at once, after any write in flight.)
- **Save never leaves out what you have drawn and then calls the document saved.** A path in
  progress is committed first, as Finish Sketch does. An outline that is not closed yet is not
  in the file: the status says so and the title keeps its `*`.
- **A measurement is cleared when the document changes** (it could show the size of a body that
  had been deleted).
- **Save keeps a file's permissions and refuses a read-only file** ("part.solid is read-only").
- **Open asks again** if a feature finished building while the file chooser was up.
- Fix on several points does not add a second Fix to one that has it.

**Known problems**

- **Not seen on the window**: written blind in the last hour and checked by unit tests and the
  ten demo scripts. Cmd-Q with unsaved changes, quitting during a save and the cleared
  measurement guide need a person at the real window.
- The review's other ten findings are open:
  - The same file open in two windows: the last one to save wins, without a word.
  - Opening something that never delivers (a named pipe) leaves the window on "Opening ..."
    with no way to cancel.
  - A Loft between very different outlines (a square to a C shape) can pass through itself and
    still builds and exports. Reversing the order of two Loft picks can change the volume
    slightly (715 against 723 mm3 in the review's case).
  - Two points joined by a zero distance, instead of Coincident, read 225 degrees at a 45
    degree corner.
  - A primitive under a Mirror grows below the ground when made taller.
  - Sweep refuses two separate profiles along one path that could not collide.
  - A pattern counts a Loft's section sketches against the 4,096 body limit.
  - Adding a primitive beside a Sweep with a very long path waits for the path to be checked.
  - Save prepares its text and Export STL writes its file before the window can show progress.
  - A Loft through very many sections with many corners can use a great deal of memory
    (suspected, not measured).
- Everything listed under v0.10.3 as "what a stakeholder will still trip over" still applies.

## v0.10.3: what the first by-hand sessions found (2026-12-01)

The fixes for what two people tripped over when they used v0.10.1 by hand, and the sketch
solver's relation fixes, checked on a hidden window of a release build: the README's five-minute
tour works as written, and all ten demo scripts pass (one had an expected position brought up to
date: the Section strip now sits under the toolbar rows).

- **The app starts in Select**, not Move.
- **A refused command in a sketch keeps what you picked and the panel as it was** (Dimension,
  relations, Sketch Fillet), so a value typed next goes where you meant it.
- **The sketch view stays put** after a dimension change, a relation or a drag. It is framed once,
  when you enter the sketch; Fit frames it again.
- **Sketch Fillets share one radius**: the first corner gets one from the shorter side, the next
  corners reuse it. Changing a fillet's radius keeps the rectangle's size.
- **A point dropped on the sketch's origin is held there** (a Fix you can remove; hold Alt to place
  it free). A later dimension change leaves it there.
- **A click on a point under a relation mark picks the point.** Order: dimension label, point,
  curve, mark.
- **Extrude onto a body selects the new Extrude**, so its Height is in the panel ("Union 1 made
  from Extrude 2. Change Height on the right"). After Extrude Cut the Cut stays selected and the
  status names the Extrude to select.
- The active sketch tool is shown as pressed; Undo and Redo say what they undo ("Undo deletion of
  Sketch 2"); Open says "Opened plate.solid"; a point-to-line distance is named after its point and
  line ("Distance Point 5 to Line 4"); the length shown while drawing is the segment's.
- The Section strip sits under the toolbar rows instead of pushing them down.
- A Box, Cylinder or Cone standing on the ground stays on it when its Height changes.
- Equal follows the order of your picks (the first picked keeps its size); Tangent and Equal move
  a circle rather than resize it.
- When an edit leaves two outlines overlapping or touching, the status and the sketch's state say
  "Two outlines overlap: Extrude will refuse this sketch".
- The Top view no longer draws the Y axis as a slanted line from the origin to the edge (an axis
  seen end-on is not drawn).
- The properties panel's scroll bar can be seen (it was drawn in nearly the panel's colour).
- Confirmed on the window from v0.10.2: centrelines dashed, also on the sketch's axis; the `Marks`
  check box; a selection restored by Undo of a Delete; "28 mm apart" for two parallel faces;
  opening a file given on the command line and Save of a document with a path.

`samples/` has four parts to open first: `bracket.solid` (built by hand on this build: a plate
with rounded corners, a boss with a hole, four bolt holes from a pattern and a mirror, a fillet
and a chamfer), `plate.solid`, `flange.solid` and `handle-and-funnel.solid`.

**Known problems**

- Things a person trips over:
  - Sketch Fillet makes one radius dimension per corner: changing the radius of four rounded
    corners means changing four values.
  - A circle that touches a side of the outline it sits in, or another circle (Tangent), counts as
    overlapping, and Extrude refuses the sketch. The status says so, but a SolidWorks user expects
    it to extrude.
  - Fillet refuses a picked face (pick its edges instead); its refusal ends with "Choose a body that
    is not part of another", which reads oddly when the body is not part of another.
  - A Hole goes where you click and cannot be moved afterwards; there is no way to place it at a
    typed position.
  - The sketch view is in perspective, so a body under the sketch does not line up with it.
  - The world axes are drawn over bodies (the Y axis shows through a boss).
  - Clicking a side of a rectangle says "Selected outline" although the side alone is picked.
  - "Opening ..." and "Saving ..." are on screen too briefly to see on small files (not checked on a
    slow disk).
- Missing, and a SolidWorks user will look for them: one fillet feature for several sketch corners;
  a pattern of a hole or cut (today: pattern a body, then Cut); moving a Hole after it is made; a
  section plane that can be picked or dragged; dimension lines and arrows (a dimension is a number
  on the sketch); measuring from a point to a face.
- Of the v0.10.2 by-hand list, fixed here: refusals clearing the picks, the view zooming by itself,
  the origin not holding a point, marks taking a point's click, fillets starting with different
  radii, starting in Move, the Union without a Height after Extrude onto a body, Tangent and Equal
  resizing circles, "Distance to line 2", the Section strip pushing the rows down, a cylinder made
  taller leaving the ground, the slanted Y axis in Top. Still true: the sketch view in perspective.
- Not checked on the window: the circular pattern notice for a body on the axis, Finish Sketch
  with a chain in progress, Sweep's refusals by hand (the v0.10 demo checks one), the move handle's
  placement, Opening and Saving on a slow disk.

## v0.10.2: a polish round (2026-12-01)

Fourteen fixes to things listed as known problems in earlier entries, and to the worst thing
the first by-hand session found. All ten demo scripts pass on a release build (three of them
had expected texts brought up to date: the statuses and names below).

- **A sketch edit moves what it is about and leaves the rest where it is.** Changing a sketch
  fillet's radius no longer shrinks the whole sketch (a 100 by 60 rectangle with four rounded
  corners stays 100 by 60). Changing a length, a distance, a radius or an angle first tries to
  keep every other point where it is.
- A centreline or a path is drawn dashed in dark grey and can be seen and picked on the
  sketch's own axis.
- A `Marks` check box in the sketch tools hides and shows the relation marks.
- A sketch whose outlines overlap says so in its properties and when you finish it, instead of
  "area 0 mm2".
- Statuses say what happened: "Removed Length 1", "Corner rounded at 8 mm. Change Value to
  resize it", "That would shrink Circle 1 to nothing".
- Patterns are named "Linear Pattern 1" and "Circular Pattern 1" (older files keep their names).
  The notice for a circular pattern of a body sitting on the axis says what really happens.
- Undo and Redo restore the selection: after Undo of a Delete, what came back is selected.
- The properties panel shows its scroll bar.
- Opening and saving read and write the file off the UI thread; the window says "Opening ..."
  or "Saving ..." and refuses edits until it is done.
- The measurement label shows the gap between two parallel faces ("2 mm apart").
- Finish Sketch never silently drops a chain in progress; a click on a middle corner of the
  chain is refused; Sweep says whether a sketch has no path or more than one.

**Known problems**

- **Not seen on the window yet**: these were written blind and checked by 617 unit tests and
  the ten demo scripts. The dashed look, the scroll bar, the "Opening ..." state and the
  selection after Undo have not been looked at on a frame.
- From two by-hand sessions on v0.10.1, not fixed in this release (the next one takes the
  first six):
  - A refused command in a sketch clears the picks, so the panel changes under the cursor and
    a typed value can move the sketch.
  - The sketch view zooms and recentres by itself after a dimension change.
  - A point dropped on the sketch's origin is not held there.
  - A relation mark lying on a point takes the click meant for the point.
  - Every Sketch Fillet starts with a different radius.
  - The app starts with Move active, not Select.
  - After Extrude onto a body the panel shows the Union, which has no Height.
  - A hand-added Tangent or Equal can resize a circle instead of moving it.
  - "Distance to line 2" reads like a reference to Line 2.
  - The Section strip pushes the toolbar rows down.
  - A cylinder made taller leaves the ground.
  - The Top view draws the Y axis as a slanted line.
  - The sketch view is in perspective, so a body under the sketch does not line up with it.
- Missing, and a SolidWorks user will look for them: a pattern of a hole or cut (today: pattern
  a body, then Cut); moving a Hole after it is made; a section plane that can be picked or
  dragged; dimension lines and arrows; measuring from a point to a face.

## v0.10.1: the second review's fixes (2026-12-01)

A second independent review tried to break v0.7.1's fixes and the code written after them. It
confirmed 20 faults, none on a demo path. Seventeen are fixed here, each with a test (601 tests
in all). All ten demo scripts pass on a release build.

**Fixed: files**
- A sketch far from the origin in an older file opens again (v0.8 had started refusing it).
- Save writes through a symlink instead of replacing the link with a second file.
- No command can make a document that Save then refuses: every command that adds a level of
  nesting checks the 2,048 level limit before it changes anything.
- Save works for a file name of any legal length.

**Fixed: wrong geometry without a word**
- Retyping an outline's corners starting from another corner, or the other way round, keeps
  every dimension on the side it was on.
- Shell opens the region you picked also when it touches another at a corner.
- A blind hole removes nothing behind the face it starts on.
- Extrude Cut finds the material under a sketch on a slanted, moved ledge; the search runs on
  the worker, not in the button press.
- An outline that runs over itself is refused, like two overlapping outlines.
- An STL squashed by rounding far from the origin is refused, not only one that loses triangles.

**Fixed: hangs**
- Nested patterns can no longer ask for millions of copies: a document holds at most 4,096
  patterned or mirrored bodies, checked when a pattern is made, edited or opened, and nothing
  proportional to the copies runs before the worker is asked.
- A rebuild that has been overtaken stops inside a body too.

**Fixed: behaviour**
- The angle at a corner made by snapping two lines together is the corner's inside angle.
- A dimension is refused as redundant only when it really constrains nothing.
- Revolve with several centrelines uses the first one that works and says which.
- Alt (free placement) holds through Return and while dragging a point.
- A build finishing no longer throws away what you are typing in a field, or a newer
  measurement.

**Known problems**
- Not walked by hand on the window: checked by unit tests and the ten demo scripts. The first
  merge of these fixes broke dragging a sketch point; the demo of v0.5 caught it and it was
  fixed before this tag.
- Left as they are: an STL export and a save of another document racing for the same file
  name; a hole of 0.002 mm placed within a hair of a circular edge can be counted as material;
  a document moved away on disk while it is open is no longer recognised by its alias.
- The spacing of a new Linear Pattern is rounded up to a whole millimetre (by design).

## v0.10 "Sweep, loft and draft" (2026-12-01)

The demo script of `docs/ROADMAP.md` passes on a release build: `demos/v0.10.sh` sweeps a circle
of radius 2 along a path drawn with the new Path tool (a 20 mm line, a quarter arc of radius 10, a
20 mm line) into a bent handle (about 699 mm3), lofts a 20 by 20 square into a circle of radius 4
40 mm above it (about 7922 mm3), extrudes a circle of radius 10 20 high with a 5 degree draft
(about 5240 mm3; 45 degrees is refused and the last good body stays), lengthens the path's last
leg to 30 and the handle follows (about 825 mm3), undoes and redoes, saves, exports STL and
reopens the file on a hidden window (three runs in a row). The eight earlier demo scripts pass
unchanged.

**What you can now do**

The sketch tools row gains **Path** after Slot; the feature row gains **Sweep** and **Loft** after
Revolve; an Extrude gains a **Draft** field between Height and Both sides.

1. **Path.** Click the corners of an open chain of lines; press **Arc** (or A) for an arc (its end,
   then a point it passes through), as with Line. **Return**, or a second click on the last
   corner, finishes the path; a click on its first corner closes it into a loop (never filled).
   Backspace takes back the last click. Horizontal, vertical, tangent and coincident relations
   appear by themselves as with Line ("Path added: 1 horizontal, 1 vertical, 2 tangent"), and the
   path's dimensions drive it like any other sketch geometry. Finish Sketch says "Sketch 2: 1
   path, no closed outline".
2. **Sweep.** Draw a closed profile in one sketch and a path in another, select both (either
   order) and press **Sweep**: "Sweep 1: Sketch 1 along Sketch 2". The profile is carried to the
   path's start and turned square to it; corners are mitred, arcs followed. Refused with the
   reason: no path or more than one ("The path sketch needs exactly one connected path of loose
   lines or arcs."), a corner too sharp for the profile, a path that crosses itself.
3. **Loft.** Select two or more sketches on parallel planes, each with one closed outline, in any
   order, and press **Loft**: "Loft 1: 3 sections: Sketch 9, Sketch 7, Sketch 8" (the stored
   order, along the planes). Different shapes work: outlines are matched from the point straight
   right of each middle at equal fractions of their perimeters, so a square's corners meet a
   circle at 45 degrees, and joined by straight lines. Refused: sections on one plane, planes not
   parallel, a section without exactly one closed outline ("Each loft section needs exactly one
   closed outline."), a sketch already used by another feature.
4. **Draft.** Type an angle in the Extrude's Draft field: positive narrows the far end, negative
   widens it, with Both sides one continuous taper. A draft that closes the outline before the full
   height marks the row "(failed)" with the reason ("This draft closes or crosses an outline before
   the full height. Use a smaller angle or height."); the last good body stays on screen and Undo
   restores the angle.
5. **Features on them.** The sketches sit under the Sweep or Loft in the tree; Edit Sketch on
   one rebuilds the body. A sweep's end rims and a loft's straight edges and rims can be picked and
   filleted; their end caps and the drafted boss's flat faces are offered for Shell, Hole and
   Sketch on Face (the boss shells with its top open). A loft's side is one curved face. Files are
   written as version 9; files of every earlier version open.

**Fixed on the window** (with tests)
- The loft was twisted: the platform's loft started a square at a corner and a circle at 0
  degrees, so each side of the funnel turned 45 degrees from bottom to top, and every one of its
  straight rulings was drawn as a sharp black edge (the side looked striped). The engine now builds
  the loft itself: untwisted, the sections' corners kept, in-between rings so the side shades
  smoothly. The funnel's volume changes from 7333 to 7922 mm3 (the true ruled surface: 7924.2 for
  a perfect circle).

**Known problems**
- A path is drawn thin and grey, like a centreline (both are loose lines of the sketch). A leg on
  the sketch's own axis is hidden by the axis line: the handle's first leg on Front cannot be seen
  until it is swept.
- Finish Sketch drops a path still being drawn (as for Line): press Return first. A click on an
  earlier corner of the path being drawn (not the first) is taken as another corner.
- When a path is refused at its start ("Draw at least one line or arc for the path."), its first
  corner stays and the next click draws on from it.
- Finish Sketch on a sketch with both an outline and paths mentions only the outline.
- Loft has no way to choose where outlines are matched: two outlines turned against each other (a
  square and a square turned 45 degrees) give a twisted loft. A square's corners show as edges
  part way up a loft's side (drawn where the side turns by more than 30 degrees).
- Sweep, loft and drafted bodies are meshes: their volumes are "about" (a circle is a 72-sided
  polygon: the handle's exact 700.05 reads 699).
- Two clicks on one row of the object list within the double-click time edit that sketch, also
  when the second has Shift held (seen only with injected clicks).
- Not checked on the window: double-clicking a sketch under a feature, draft angles beyond 80
  degrees, UI latency on long paths, the Open, Save As and Export STL buttons (native dialogs;
  export was checked through `solid --export-stl`), a real pointer and keyboard (all input was
  injected through the remote control).

## v0.9 "Look inside" (2026-12-01)

The demo script of `docs/ROADMAP.md` passes on a release build: `demos/v0.9.sh` opens the v0.4
bracket (fillet, chamfer, a pocket 4 deep, a hole 6 through) beside a box shelled with 2 mm walls
and cuts both by a section plane: Front through the middle of everything, Top at 8 mm (the cap of
the bracket with the pocket and the hole in it, the box's walls), flipped, Right at -50 mm (the
bracket gone, the box in half), each checked on the frame (the caps' colour where the cut is, no
bracket where it was cut away). It switches to wireframe and back, measures the pocket's depth
("Faces parallel, 4 mm apart") and the wall's thickness ("Face angle 180°. Faces parallel, 2 mm
apart"), checks the area and centre of mass of the L, the box and the shell against the hand
calculation, and shows that none of it touched the document: not modified, nothing to undo, saved
byte for byte as opened, the same STL as before (three runs in a row). The eight earlier demo
scripts pass unchanged.

**What you can now do**

The toolbar's first row gains **Measure** after Rotate, and **Section**, **Shaded Edges**,
**Shaded** and **Wireframe** after Iso. None of them changes the document or its history.

1. **Section view.** Press **Section**: every body is cut by a plane and the cut is closed by a
   flat cap in a darker shade of the body's colour, outlined like an edge, so a shell's walls and
   a pocket or hole read at a glance. A strip under the toolbar sets the plane: **Section Plane**
   Front, Top or Right (anything else is refused with the reason), **Section Offset** in mm
   ("2,5" works; a non-number is refused), **Flip** to keep the other side. The section starts
   through the middle of the bodies, stays on through edits, lifts while you sketch and comes
   back when you finish. Press Section again to turn it off; New and Open turn it off.
2. **Display modes.** **Shaded Edges** (as before), **Shaded** (no edge lines) and **Wireframe**
   (edges only, with the outline of curved faces, so a sphere or a torus shows as its outline).
   Selection, hover and picked faces and edges show in every mode; the active mode's button is lit.
3. **Measure.** Press **Measure** and click two points on any body, also through a section and
   on a cap. The status gives the distance and its X, Y and Z parts; for two faces their angle,
   and for parallel faces the gap between them ("Faces parallel, 4 mm apart"); an edge adds its
   length. A magenta line with marks at both ends joins the points, drawn over the bodies, with
   the distance beside it. A third click starts again; Escape or another tool clears it; in a
   sketch Measure says "Finish the sketch first". To measure a wall, click its inside through a
   section, turn the view and click its outside.
4. **Area and centre of mass.** Under the size and volume of the selected body:
   "area 7432 mm2, centre (-50, 7.644, 0)", in world coordinates, also for moved, rotated and
   nested bodies. It hides while the body rebuilds.

**Fixed on the window** (each with a test where the logic is not a shader)
- Wireframe showed only sharp edges: a sphere or a torus vanished and a cylinder kept only its
  two circles. It now draws the outline of curved faces too.
- The cap had no outline, so the cut ran into the faces around it as an unbordered dark patch;
  the cut is now outlined like the body's edges (also in wireframe).
- The measurement's guide was a one-point grey line, hard to see on a face, and a short one was
  hidden under its own label with both its ends. It is now a two-point magenta line with marks
  at its ends, and its label sits beside it. The first point is marked while the second is
  awaited (nothing showed before).

**Known problems**
- The label on a measurement gives the distance between the two points; the gap between
  parallel faces (a wall's thickness, a pocket's depth) is in the status bar only.
- The two faces of a wall face opposite ways, so measuring its thickness takes a turn of the view
  between the clicks; there is no Back view and no point-to-face distance.
- The cap is a flat colour without hatching, and follows the mesh's facets on a curved cut.
- An axis line that lies in the section plane (Front or Right at offset 0) is drawn across the
  caps it passes through.
- Wireframe outlines of curved faces come from the shading: they are two to three pixels wide,
  their width varies a little, and only the visible side of a curved face is outlined (hidden
  sharp edges are drawn). Clicks in wireframe still pick the shaded surfaces, so hovering a gap
  between lines can light a face that is not drawn.
- The area of a curved body is measured on its mesh and comes out slightly low (a sphere of
  radius 15: 2823 mm2 against 2827.4; a torus 20 by 6: 4728 against 4737.4).
- Not checked on the window: how quickly the section follows on a large, dense shell; the Open,
  Save As and Export STL buttons (native dialogs; export was checked through
  `solid --export-stl`); a real pointer and keyboard (all input was injected through the remote
  control); a high-density display (the hidden window ran at one pixel per point).

## v0.8 "Sketch tools" (2026-12-01)

The demo script of `docs/ROADMAP.md` passes on a release build: `demos/v0.8.sh` draws a 60 by 40
plate with the Line tool on Top (its sides come out horizontal and vertical by themselves), rounds
two corners with Sketch Fillet at 8, adds a slot 20 long and 6 wide, dimensions plate and slot
until the sketch is fully constrained, extrudes it 10 high (22242.566 mm3, exact), widens it to
70 (the body follows), revolves a 10 by 10 half profile about a centreline into a ring (about
9413 mm3 against an exact 9424.778), undoes and redoes, saves, exports STL and reopens the file
on a hidden window (four runs in a row). The seven earlier demo scripts still pass. Four of them
check v0.8's new texts: `demos/v0.3.sh`, `v0.4.sh` and `v0.7.sh` expect the status "Outline
added: 3 horizontal, 3 vertical" (or "2 horizontal, 2 vertical") where they expected "Added
closed outline"; `demos/v0.5.sh` expects names counted per kind ("Length 1" for "Length 5",
"Circle 1", "Radius 1", "Distance to line 1" and "2"), and in its step 6 the second width is now
refused as soon as it is added ("The driving dimension is redundant. Conflicts with Length 1 =
80 mm"), so the script checks that refusal instead of editing the width to 70 and deleting it.

**What you can now do**

The sketch tools row gains **Arc**, **Centreline** and **Slot** after Circle; the relations row
gains **Sketch Fillet** after Dimension.

1. **Arcs in an outline.** While drawing with Line, press **Arc** (or A): the next click is the
   arc's end, the click after it a point the arc passes through, with a live preview and its
   radius in the status ("Arc radius 20.111 mm"); then Line carries on. Arc with no outline in
   progress starts one with an arc. Backspace takes back the last click, also inside an arc. An
   outline closes on its first corner or with Return, also with an arc.
2. **Centreline.** Two clicks make a construction line, drawn thin and grey. It takes part in
   relations and dimensions like any line and never fills or extrudes. Pick it and Delete to
   remove it with its relations and dimensions.
3. **Slot.** A click for each end's centre, then the width: a third click (its distance from the
   axis is half the width) or a number in Size and Return. One step for Undo.
4. **Sketch Fillet.** With Pick, pick a corner where two lines meet and press Sketch Fillet: the
   radius is the number in Size, or else a fifth of the shorter line (at least 1 mm). The new
   radius dimension is picked, so its Value field is there to type in. A corner held by a
   relation or dimension, or a radius too large for the lines, is refused with the reason
   ("Fix: Point 4 holds the corner. Delete that constraint before rounding the corner.").
5. **Relations that appear by themselves.** A segment drawn within 2 degrees of level or upright
   is made Horizontal or Vertical; a corner, end or centre dropped on a point of the sketch is
   joined to it (Coincident, "On" in the view); an arc that leaves a line in its direction is
   made Tangent. The status says what was added ("Outline added: 2 horizontal, 1 vertical, 2
   tangent"). Hold Alt at a click to place it freely: nothing is snapped or added for it. Each
   relation can be picked (its row or its mark) and deleted like any other.
6. **Revolve about a centreline.** Revolve on a sketch with one centreline turns about it; with
   none, about the sketch's vertical axis as before; with several, about the first, and the
   status says which ("Created Revolve 1 (first centreline: Line 5)"). The Revolve's **Axis**
   field takes the name of a centreline of its sketch or "vertical". The profile may lie on
   either side; an axis through it is refused and the field goes back.
7. **Sketch details.** An angle dimension at a corner reads the corner's inside angle. Names
   count per kind ("Length 1", "Arc 2", "Radius 3"). A dimension that repeats another is refused
   at once and names what it repeats. A circle or arc whose radius is still free is drawn blue.
   An empty sketch reads "Empty sketch". A file whose sketch disagrees with its dimensions opens
   solved, marked as modified, with a note ("Sketch 1 was adjusted to meet its dimensions").
   Files of every earlier version open; the app now writes version 8.

**Fixed on the window** (each with a test)
- The refusal of a repeated dimension named the refused dimension itself ("Conflicts with
  Length 3", a dimension never added); it now names the one it repeats ("Length 1 = 80 mm").
- Sketch Fillet's refusal named a constraint by its internal number ("Constraint 28"); it now
  uses the panel's name ("Fix: Point 4").

**v0.7.1's fixes seen on the window**: a click over a dimension label while drawing is a drawing
click; Fit frames a finished sketch with no bodies; switching tool with a Move arrow held stops
the move; the measure line reads "updating..." during a rebuild; an adjusted file opens modified
with its note and Save clears it; a blind hole starts on the top of a box made taller; Shell opens
only the picked cube's top; Extrude Cut on a low ledge beside a tall post cuts into the ledge;
"2,5 x 4,5" in Size; overlapping outlines refused by Extrude; export over the document refused.

**Known problems**
- A centreline drawn on the sketch's own vertical or horizontal axis cannot be seen: its thin
  grey line is lost in the coloured axis line (only its end points show).
- On a small feature at the default sketch zoom the relation marks crowd out the geometry: on the
  20 by 6 slot the "Tan", "H" and "Par" marks cover the right cap and its centre, and a click
  there picks a mark. Fit or zoom in first (the demo presses Fit).
- A sketch whose outlines overlap or share an edge (easy to make by snapping a new outline onto
  an old corner) reads "area 0 mm2", and Finish Sketch still says "Extrude makes a body from it";
  Extrude then refuses ("two outlines overlap").
- After Sketch Fillet the status names only the new radius ("Radius 1 = 8 mm").
- The Revolve's axis is chosen by typing its name; it cannot be picked in the view.
- As in v0.7, many overlapping copies rebuild slowly: 30 copies of a radius 15 cylinder 1.5 mm
  apart, cut from a box, had not finished after 60 seconds (the window stayed responsive).
- Not checked on the window: the Open, Save As and Export STL buttons (native dialogs; export
  was checked through `solid --export-stl`); the 2,000-feature history; a real pointer and
  keyboard (all input was injected through the remote control).

## v0.7.1: the review's fixes (2026-12-01)

An independent review of everything written since v0.1.1 found 26 faults, 22 of them shown with
a failing test, none on a demo path. Sixteen are fixed here, each with a test; the ones inside
the sketch are fixed in v0.8. All seven demo scripts pass on a release build.

**Fixed: losing work**
- Export can no longer write over the document it reads, or over any `.solid` document ("The STL
  output is the open document. Choose another file.").
- Save no longer destroys another file that happens to have the name of its temporary file.
- A file whose id counters are too large to be written back is refused on open.
- A part with a long history (2,000 features, each one level of nesting) opens, builds and
  saves; before, a deep enough tree could overflow the stack. Beyond 2,048 levels a file is
  refused with a clear message.

**Fixed: wrong geometry without a word**
- A hole always starts on the body's surface. After the body below is resized, a blind hole
  no longer turns into a sealed void; if its axis no longer meets the body, the build says so.
- Shell opens only the flat region you picked (two cubes in one body: one top open, not both),
  and two different picks no longer share one cached result.
- A sketch whose outlines overlap or cross is refused for Extrude and Revolve ("two outlines
  overlap") instead of building double material.
- Extrude Cut goes into the side that has material under the sketch's own outline, not the
  side where the body's middle is (a pocket on a low ledge beside a tall post).
- An STL that would lose triangles to rounding far from the origin is refused.
- A shallow tray shells (a 3 mm deep box with 2 mm walls and the top open).

**Fixed: behaviour**
- While a body rebuilds, its measure line reads "updating..." instead of the old volume.
- A click over a dimension label while drawing is a drawing click (it used to throw away the
  outline in progress).
- Fit finds a finished sketch in a document with no bodies.
- Switching tool while a button is held no longer moves a body afterwards.
- The Size field reads "2,5 x 4,5".
- A rebuild that has been overtaken stops at once instead of finishing its remaining bodies.

**Known problems**
- Not seen on the window: these fixes were checked by unit tests and by the seven demo
  scripts, not walked by hand. The next version's window check covers them.
- By design, not changed: a size typed into a feature is recorded even when the engine then
  refuses it (the row reads "(failed)", the last good body stays, Undo takes it back); a Hole
  is placed on the nearest whole millimetre; a line can be tangent to an arc's circle beyond
  the arc's ends.
- Suspected, not confirmed: opening a sketch with thousands of free points may be slow or use
  much memory; a build finishing while you type in a field may reset the field.
- Very large id counters: fixed on every path the window uses; a program calling the document
  directly at the last possible id can still make an edit that Save then refuses.

## v0.7 "Patterns and mirror" (2026-12-01)

The demo script of `docs/ROADMAP.md` passes on a release build: `demos/v0.7.sh` sketches half a
bracket on Front, extrudes it and mirrors it into a whole one (Keep Original off and on again),
cuts a row of four holes from a plate with a Linear Pattern of one cylinder, changes the count to 5
(the plate rebuilds), cuts six bolt holes from a flange with a Circular Pattern of one cylinder,
undoes and redoes, saves, exports STL and reopens the file on a hidden window (three runs in a
row). `demos/v0.1.sh`, `demos/v0.1.1-checks.sh`, `demos/v0.2.sh`, `demos/v0.3.sh`, `demos/v0.4.sh`
and `demos/v0.5.sh` still pass; the last now accepts a saved file of version 5 or later, as the app
writes version 6.

**What you can now do**

Three commands follow Hole on the third toolbar row: **Linear Pattern**, **Circular Pattern** and
**Mirror**. Each makes a new item with its body underneath it in the object list, so a change to
the pattern or to the body is followed by everything built on it.

1. Select one top-level body and press **Linear Pattern**: three copies along X, as far apart as
   the body is wide plus 10 mm ("Pattern 1: 3 of Cylinder 1 along X, 18 mm apart"). The
   properties hold **Axis** (X, Y or Z), **Spacing** (mm; negative goes the other way) and
   **Count** (the body included, 2 to 200).
2. **Circular Pattern** makes six copies about the world Y axis through the origin over 360
   degrees. The properties hold **Axis**, **Centre X**, **Centre Y**, **Centre Z**, **Angle** (up
   to 360; below 360 both ends get a copy) and **Count**. When the body sits on the axis the status
   says that every copy lands on it, and how to fix that.
3. **Mirror** reflects the body across the world Right plane (YZ) and keeps the original, so half
   a part becomes a whole one. The properties hold **Plane** (Front, Top or Right), **Offset**
   (mm, along the plane's normal) and **Keep Original**.
4. A value that does not fit is refused with what is allowed ("Count must be a whole number from 2
   to 200") and the field goes back. Each change, and each command, is one step for Undo and Redo.
5. To cut a row of holes, select the plate, Shift-select the pattern and press **Cut**. Select the
   pattern inside the cut later and change its count: the plate follows.
6. Like the other features, a pattern or mirror can be **Suppressed** (its body alone remains) or
   removed with **Remove Feature** (its body comes back, in place), and moved, rotated, coloured,
   duplicated, saved and exported. The axis, centre and plane belong to the feature, so moving it
   moves them too. Files of v0.1 to v0.5 open as before; the app now writes version 6.

**Known problems**

- Many overlapping copies rebuild slowly. 40 copies of a radius 4 cylinder 2 mm apart, cut from a
  plate, take about 4 seconds; 200 copies 0.5 mm apart had not finished after 5 minutes. The window
  stays responsive meanwhile and shows the last good body, and Undo or a smaller count rebuilds at
  once. Copies that do not touch are fast.
- A new pattern or mirror starts at the world origin, so its Move and Rotate handle appears there
  and not on the copies.
- Linear and circular patterns are both named "Pattern 1", "Pattern 2" in the object list; the
  properties heading says which kind it is.
- A circular pattern of a body that is not round about the axis (a box centred on it) still turns
  the copies and so can add material, although the status says every copy lands on the body.
- Volumes of curved parts are read from facets: the six-hole flange measures 48507 mm3 against an
  exact 48569 mm3.
- Not checked on the window: the Export STL, Open and Save As buttons (they raise native dialogs;
  export was checked through `solid --export-stl`); patterns of patterns nested deeply at high
  counts.

## v0.5 "Dimensions" (2026-12-01)

The demo script of `docs/ROADMAP.md` passes on a release build: `demos/v0.5.sh` sketches a
rectangle on Top, dimensions it 60 by 40 and fixes a corner (fully constrained), adds a circle with
a radius of 5 and distances of 15 from two sides, extrudes it 10 high, changes the width to 80 (the
body follows), has a second width of 70 refused, removes the height dimension, drags the free
corner up 10, undoes and redoes, saves, exports STL and reopens the file on a hidden window (three
runs in a row). `demos/v0.1.sh`, `demos/v0.1.1-checks.sh`, `demos/v0.2.sh`, `demos/v0.3.sh` and
`demos/v0.4.sh` still pass; the last now accepts a saved file of version 4 or later, as the app
writes version 5.

**What you can now do**

A sketch is parametric: relations and driving dimensions hold its shape, and editing a dimension
moves the sketch and rebuilds every body made from it. While you sketch, the two lower toolbar
rows hold the drawing tools (Line, Rectangle, Circle, Pick, Size, Finish Sketch) and the
relations: **Horizontal**, **Vertical**, **Coincident**, **Parallel**, **Perpendicular**,
**Tangent**, **Equal**, **Fix** and **Dimension**.

1. Draw as before. A Rectangle comes with its two horizontal and two vertical relations. The
   properties panel starts with the sketch's state ("Under-constrained: 4 degrees of freedom",
   "Fully constrained"), and lists its dimensions and relations by name ("Length 5 = 60 mm",
   "Horizontal: Line 1").
2. With **Pick**, click a point, a line or a circle (a point wins over the curve it is on);
   Shift-click adds or removes. A click on a dimension's number or a relation's mark in the view,
   or on its row in the list, picks it. Picks are orange; the panel says what is picked ("Line 1,
   60 mm", "Point 3 at (80, 50)").
3. Press a relation with the right picks: Horizontal or Vertical with lines, Parallel or
   Perpendicular with two lines, Tangent with a line and a circle (or two circles), Equal with two
   lines or two circles, Coincident with two points or a point and a curve, Fix with points. With
   the wrong picks the status says what is needed ("Parallel needs two lines").
4. **Dimension** dimensions what is picked at its present size, so nothing moves: a line's
   length, the distance between two points or from a point to a line, a circle's radius, or the
   angle between two lines. The new dimension is picked: type its value in the panel's Value
   field and press Return (or click elsewhere). The sketch follows, and so do the bodies when you
   finish. A value the sketch cannot meet is refused ("Refused: the constraints cannot all hold.
   Conflicts with ...") and nothing changes.
5. What is fully determined is drawn dark; what can still move is blue. Dimensions show their
   values beside their curves (a radius as "R5", a distance with a thin guide line, an angle with
   a degree sign) and relations their marks ("H", "V", "Par", "Perp", "Tan", "Eq", "On", "Fix").
   They follow the view as it turns, pans, zooms and resizes, and make way for each other instead
   of piling up.
6. Drag a blue point with Pick: the sketch follows live, snapping to whole millimetres and to
   other points (Alt: no snapping); the bodies rebuild once when you let go. Escape during a drag
   puts the point back. A point that cannot move says so ("Point 1 is fully constrained"). A
   picked point's U and V fields move it as far as the relations allow.
7. Delete or Backspace removes the picked dimensions and relations, or the outline of a picked
   curve with its relations. After every relation, dimension, deletion or drag the status ends
   with the state ("Sketch 1 has 1 degree of freedom left"); Finish Sketch says it too, and that
   an under-constrained sketch can still be extruded. Undo and Redo take each step back and
   forward; save and reopen keep everything. Files of v0.1 to v0.4 open as before; the app now
   writes version 5.

Also: the properties panel scrolls when its content is taller than the window, and Move and
Rotate clear picked faces and edges. A long line that passes the eye (the Z axis in the Front
view) is no longer drawn as a wide wedge.

**Known problems**

- The angle between two lines is measured from the first line's drawn direction to the second's,
  counter-clockwise. At the 29 degree corner of a triangle it can read 151 degrees, and typing 29
  then turns the second line over.
- A point on an arc (Coincident with a point and an arc) is refused by the solver. Arcs come only
  from files; there is no arc tool yet.
- A dimension that repeats another (a second width equal to the first) is accepted and the sketch
  still reads "Fully constrained"; it is not reported as over-defined. An empty sketch also reads
  "Fully constrained".
- A relation moves whatever is free by the least amount, which can surprise: Tangent between a
  line and a circle without a radius moves the line and changes the radius. Some solver messages
  are technical: a drag that would shrink a circle to nothing says "Solved radius must be finite
  and positive."
- Dimension and relation names are numbered by the sketch's constraint count, so the first
  dimension of a rectangle is "Length 5" (its four relations are 1 to 4). "Removed selection"
  does not say what was removed.
- Labels sit a few millimetres from their curves, so on a small sketch seen from far they crowd;
  they no longer overlap each other, but a plate can cover a line, a corner point or part of a
  circle (the angle label of a narrow corner covers its corner). Plates take the background's
  colour and show only where they cover lines or fill.
- Seen only on the hidden window at 1x scale: label sharpness on a Retina screen, and the dotted
  look of the thin axis lines reported in v0.4 (not reproduced at 1x; a sketch on the Top plane
  seen edge-on in the Front view is drawn dashed). Labels at resizes were checked; the panel shows
  no scroll bar.
- Solving runs on the UI thread (N-025). A sketch of a few hundred curves takes tens of
  milliseconds per solve, so dragging in a very large sketch may stutter.
- The known problems of v0.4 and v0.4.1 not fixed above still apply: the shell of curved bodies,
  fillet creases on non-box bodies, Open, Save As and Export STL untried on the window (native
  dialogs), files read and written on the UI thread, a non-Unicode path argument, selection
  outside undo.

## v0.4.1: a clean shell (2026-12-01)

Fixes to two problems that v0.4 shipped with. All five demo scripts pass on a release build.

- **Shell is exact for bodies with flat faces.** The inside walls are flat, the inside corners
  straight and sharp at any zoom, and each inside wall is one face that can be picked whole.
  A shelled 60 x 40 x 20 box is 40 triangles built in half a millisecond (it was 108,142
  triangles and a quarter of a second); a 200 x 100 x 150 box no longer takes two seconds. The
  demo's STL export went from 29,608 triangles to 836. A shelled cylinder keeps a round inside
  wall and a flat floor.
- **A fully filleted box has no stray crease lines at its corners**, and a whole-body Chamfer
  after it no longer bevels them.

**Known problems**

- A shell of a body with curved faces that is not a straight extrusion (a sphere, a filleted
  free shape) still uses the sampled inside of v0.4: rough inside corners, many triangles, slow.
- A fillet on every edge of a body that is not a plain box (the L bracket, say) can still show
  short crease lines where three rounds meet.
- Not seen on the window beyond the demo's frames: the fix was checked by unit tests, the demo
  script and one frame of the shelled box.

## v0.4 "Finish" (2026-12-01)

The demo script of `docs/ROADMAP.md` passes on a release build: `demos/v0.4.sh` opens the v0.3
bracket from a version 3 file, fillets an outer edge, chamfers another, sketches on the top face
and cuts a pocket 4 deep, drills a 6 mm hole through, shells a separate box with its top open,
changes the fillet's radius, suppresses and enables the chamfer, undoes and redoes, saves,
exports STL and reopens the file on a hidden window (three runs in a row). `demos/v0.1.sh`,
`demos/v0.1.1-checks.sh`, `demos/v0.2.sh` and `demos/v0.3.sh` still pass.

**What you can now do**

The toolbar has three rows. The second now holds the shapes and the sketch buttons, with
**Sketch on Face** before Edit Sketch; the third holds Extrude, Extrude Cut and Revolve, the new
**Fillet**, **Chamfer**, **Shell** and **Hole**, and Union, Cut and Intersect. While you sketch, the
sketch tools take the place of both lower rows.

1. With **Select**, point at a body: the face or edge under the pointer lights up in yellow-orange
   (a face is tinted and outlined), and an edge wins when the pointer is within a few points of
   it. Click to pick it: it turns red-orange and the body is selected. Shift-click adds or
   removes a part; a click on empty space clears the picks. The status bar's right side says what
   you picked and what you can do with it ("Edge of Extrude 1, 10 mm. Fillet rounds it, Chamfer
   bevels it", "Flat face of Box 1, 1200 mm2. Shell, Hole or Sketch on Face"); the properties
   panel sums the picks ("Picked: 2 edges, 60 mm in all"). A click on an object's row in the list
   selects the object as a whole and drops its picks.
2. **Fillet** rounds the picked edges (2 mm; change Radius in its properties). With a body
   selected and no edge picked, it rounds every sharp edge. **Chamfer** does the same with a
   bevel (Size 1 mm). A radius that does not fit is refused in plain words ("A 25 mm fillet does
   not fit. The distance to the next edge across the face is 20.000 mm"); after a later edit
   that does not fit, the row reads "Fillet 1 (failed)" and the last good part stays on screen.
3. **Shell** hollows the body with 2 mm walls and leaves the picked flat face open (the top and
   a side were tried). Change Thickness in its properties. A face that is not the outermost one along
   its normal, or a wall that fills the body, is refused and says why.
4. **Hole** drills a 5 mm hole through, starting where you clicked on the picked flat face. In
   its properties change Diameter, and Depth: a number for a blind hole, or "through".
5. **Sketch on Face** starts a sketch on the picked flat face: the view turns to face it, and the
   face's corners are snap points. Draw as on a base plane and Finish. Select the body and the
   sketch and choose **Extrude Cut**: the cut goes into the body (a pocket; select the extrusion
   and set its Height, -4 for 4 mm deep). Choose **Extrude** with the body and the sketch
   selected and the extrusion is added to the body as a boss (a Union, one undo step).
6. Every finishing feature is an item with the body under it, in the order you made them, and
   any of them can be edited later: change a fillet's radius deep in the tree and the part
   rebuilds. Tick **Suppressed** to leave a feature out (its row reads "(suppressed)"), and
   untick it to bring it back. **Remove Feature** takes it out of the tree and gives its body
   back. Undo and redo all of these; save and reopen them. Files of v0.1 to v0.3 still open; the
   app now writes version 4.

**Known problems**

This list replaces the one under v0.3.
- Shell makes the inside from a sampled distance field. The walls and floor are flat, but where
  they meet the creases are serrated: a fine saw-tooth along the inside corners, plain from a
  steep view and when zoomed in, less so from the default view. The opening's corners are
  slightly rounded while the inner wall corners are sharp, with a short dark stub at each.
  Picking the inside floor picks only its flat middle. A large shell takes seconds (a 200 x 100
  x 150 mm box: about 2 s); the window stays responsive meanwhile.
- A fillet on every edge of a box leaves short dark crease lines where three rounds meet at a
  corner, and a Chamfer of the whole filleted body then bevels those tiny creases.
- An edge is a whole chain of edges that meet smoothly: the bottom edge of the filleted bracket
  is one 118.7 mm edge that runs round the fillet.
- The properties panel does not scroll. With a part picked on a Hole (two sizes, Suppressed and
  Remove Feature, and a two-line "Picked" note), the Colour row falls below the bottom of the
  window at its first size.
- In Move and Rotate the picks are not drawn, but the panel still shows the "Picked" note and
  Fillet, Chamfer, Shell and Hole still use them (by the code; not tried).
- Not in this version: a rollback bar in the tree, picking vertices, moving a hole after it is
  made, counterbored holes.
- The Export STL button has not been tried on the running app: it opens the macOS save dialog,
  which a scripted run must not raise. The demos export through the command line, which shares
  the code that turns the bodies into STL.
- A path on the command line that is not valid Unicode makes the app stop at start-up (exit 101),
  inside Makepad's own start-up code, before Solid runs.
- Open and Save read and write files on the UI thread. A slow volume or a large file can pause
  the window.
- Selection is outside undo history: Undo after Delete brings the bodies back unselected.
- Not yet tried on the running app: Open, Save As, and Save of a document that has never been
  saved, which use the macOS file dialogs (also Cmd-O and Cmd-Shift-S), and the "click again"
  guard of Open; Alt to turn sketch snapping off. The hover and pick colours were looked at on
  the grey, tan and orange body colours and on the blue of a selected body, not on the other
  four colours, and only at the window's first size.
- The thin world axis lines look dotted where they cross the grid lines, and grow wider very
  near the camera: in the Front view the Z axis is a wedge drawn over the bodies in front of the
  origin.

## v0.3 "Sketch and extrude" (2026-11-30)

The demo script of `docs/ROADMAP.md` passes on a release build: `demos/v0.3.sh` sketches an L,
extrudes it, cuts a hole with a second sketch, widens the L by editing its sketch, exports STL
and reopens the file on a hidden window (three runs in a row). `demos/v0.1.sh`,
`demos/v0.1.1-checks.sh` and `demos/v0.2.sh` still pass.

**What you can now do**

The toolbar has two rows. The first holds the document (New, Open, Save, Save As, Export STL),
Undo and Redo, the Select, Move and Rotate tools, Duplicate and Delete, and the views at the
right. The second holds the shapes (Box to Torus), the sketch buttons (Sketch Front, Sketch Top,
Sketch Right, Edit Sketch), the features (Extrude, Extrude Cut, Revolve) and the combinations
(Union, Cut, Intersect). While you sketch, the second row shows the drawing tools instead.

1. Click **Sketch Top** (or Front, or Right). A sketch is added and the view turns to face its
   plane, with a grid in it: u (red) to the right, v (green) up. The planes are SolidWorks':
   Front is seen from the front, Top from above and Right from the right. The second toolbar row
   now shows Line, Rectangle, Circle, Pick, a Size field and Finish Sketch. Clicks snap to whole
   millimetres and to the corners already drawn; a small cross shows where. The bodies step back
   (light grey, thin outlines, no highlight) so that the sketch stands out.
2. Draw outlines:
   - **Line**: click each corner; click the first corner again (or press Return with three or
     more) to close the outline. Backspace takes the last corner back, Escape abandons it.
   - **Rectangle**: click one corner, then the opposite one, or type its size into Size ("40 20",
     "40x20" or "40,20") and press Return.
   - **Circle**: click the centre, then a point on the circle, or type the radius into Size.
   The status bar shows the size while you draw. An outline with no area is refused and says why.
3. With **Pick**, click an outline to edit its numbers in the properties panel: a rectangle's
   centre, width and height, a circle's centre and radius, a path's corners as "u,v; u,v; ...".
   Delete removes the picked outline. Every outline added or changed is one undo step, also in
   sketch mode.
4. **Finish Sketch** (or Escape when nothing is being drawn) puts the view back where it was. An
   empty sketch is removed again. Commands that make no sense while sketching (adding shapes,
   combining, extruding, Move and Rotate, New) say "Finish the sketch first".
5. With the sketch selected, **Extrude** makes a body 10 mm high; change Height (negative goes
   the other way) or tick Both sides in its properties. A positive height goes towards the side
   the plane was seen from. **Revolve** turns it a full circle about the sketch's vertical axis;
   change Angle. An outline that crosses the axis is refused: "The outline must lie on one side
   of the axis it turns about".
6. Select a body and a sketch (either order) and click **Extrude Cut**: the sketch is extruded
   and cut from the body as one Cut, with both under it in the tree.
7. Select a sketch in the tree (or double-click it) and click **Edit Sketch**: change its
   outlines and the part rebuilds at once, even before Finish. A sketch under a moved or turned
   feature is edited in place.
8. The Move and Rotate handles now sit at the middle of the selected bodies, and a ring turns
   them in place. Copies of a combination's inputs get names of their own, and combining a body
   with an input of another says which.
9. Save and reopen keep the sketches; STL export writes the bodies only. v0.1 and v0.2 files open.

**Known problems**

This list replaces the one under v0.2.
- The Export STL button has not been tried on the running app: it opens the macOS save dialog,
  which a scripted run must not raise. The demos export through the command line, which shares
  the code that turns the bodies into STL.
- A path on the command line that is not valid Unicode makes the app stop at start-up (exit 101),
  inside Makepad's own start-up code, before Solid runs.
- Open and Save read and write files on the UI thread. A slow volume or a large file can pause
  the window.
- Selection is outside undo history: Undo after Delete brings the bodies back unselected.
- Not yet tried on the running app: Open, Save As, and Save of a document that has never been
  saved, which use the macOS file dialogs (also Cmd-O and Cmd-Shift-S), and the "click again"
  guard of Open. The demo scripts reopen a file by starting the app with it, which opens it
  through the same code. Also not tried: Alt to turn sketch snapping off.
- The thin world axis lines look dotted where they cross the grid lines, and grow wider very
  near the camera.

## v0.2 "Combine" (2026-11-30)

The demo script of `docs/ROADMAP.md` passes on a release build: `demos/v0.2.sh` makes a plate
with four holes, changes a hole, exports STL and reopens the file on a hidden window (three runs
in a row). `demos/v0.1.sh` and `demos/v0.1.1-checks.sh` still pass.

**What you can now do**
- Select two or more bodies and choose Union, Cut or Intersect from the toolbar. The first body
  you pick is the base: Cut takes the others away from it. The result is one item, selected,
  and the status bar says what was made ("Cut 1: Box 1 minus 4 bodies").
- See the result in the object list with its inputs indented under it, as deep as you nest
  them (a union of combinations shows three levels). Only the top item of each tree has a
  visibility box.
- Click an input in the list to edit it: its own name, sizes, position and rotation (headed
  "Position in Cut 1"), and the result rebuilds. Its result is highlighted in the view; it has no
  handles of its own, and a drag moves only the top items you selected.
- Read a combination's size and volume in the properties panel ("40 x 5 x 30 mm, about 5435
  mm3"), from the built body.
- See at once when a combination cannot be built (an intersection of bodies that do not touch):
  it is not drawn, its row reads "Intersect 1 (failed)", and the status bar says why. An edit or
  Undo that makes it buildable again brings it back.
- Delete an input (the combination keeps its other bodies), or a whole combination. The app
  refuses, and says why, to delete the base of a combination on its own or to leave a
  combination with fewer than two bodies.
- Duplicate a whole combination. Undo and redo all of the above, and save and reopen it; v0.1
  files still open.
- Export the visible bodies as a binary STL file with the Export STL button, or without a window:
  `solid --export-stl part.stl part.solid` (prints `Exported N bodies, T triangles to <path>`;
  exit 1 with one line of explanation when a body cannot be built or a file cannot be read or
  written).

**Known problems**

This list replaces the one under v0.1.1.
- The Export STL button has not been tried on the running app: it opens the macOS save dialog,
  which a scripted run must not raise. The demo exports through the command line, which shares
  the code that turns the bodies into STL.
- A combination's handles sit at its own origin, which is where the world origin was when it was
  made, not at the body: a union of a cylinder and a cone beside a box shows its arrows inside
  the box. By the code, a ring then turns it about that point too (not tried on the window).
- Duplicating a combination copies its inputs under their old names, so the list then shows two
  "Cylinder 1" rows (the copied combination itself is called "... copy").
- Choosing Union, Cut or Intersect with one top item and an input selected says "Select two or
  more bodies", although two are selected: inputs do not count.
- A path on the command line that is not valid Unicode makes the app stop at start-up (exit 101),
  inside Makepad's own start-up code, before Solid runs.
- Open and Save read and write files on the UI thread. A slow volume or a large file can pause
  the window.
- Selection is outside undo history: Undo after Delete brings the bodies back unselected.
- Not yet tried on the running app: Open, Save As, and Save of a document that has never been
  saved, which use the macOS file dialogs (also Cmd-O and Cmd-Shift-S), and the "click again"
  guard of Open. The demo scripts reopen a file by starting the app with it, which opens it
  through the same code.
- The thin world axis lines look dotted where they cross the grid lines, and grow wider very
  near the camera.

## v0.1.1 (2026-11-30): fixes from the code review

The fixes for what the code review of v0.1 found. `demos/v0.1.sh` still passes (three runs in a
row), and `demos/v0.1.1-checks.sh` checks the fixes below on a hidden window.

**What changed for you**
- Closing the window with unsaved changes asks first: the first close is refused with a message
  in the status bar, a second close straight after it discards them.
- New, Open and Close share one "click again to discard": only the same command straight after
  it discards. Anything else in between, or a save that fails, asks again.
- Save keeps the file's own name. A document started from a file named `bracket` is saved to
  `bracket`, never to `bracket.solid` beside it.
- Clicking into a field and away changes nothing: no new value, no `*`, no undo step. A value is
  stored with every digit you typed (12.34567 stays 12.34567, though the panel shows 12.346).
- Return in a field applies it and Escape puts the old value back; both hand the keys back to
  the view.
- Shortcuts work whenever you are not typing in a field, also right after clicking a toolbar
  button or a name in the object list.
- While you hold a handle, Undo, Redo, Delete and the other commands wait until you let go. The
  whole drag is still one undo step, a drag that comes back to where it started records nothing,
  and the position where you let go counts, even after a very quick drag.
- Hiding a body takes it out of the selection, Cmd-A selects only what is shown, and a hidden
  body cannot be selected until it is shown again (the status bar says so).
- A click picks what you see: from inside a body you can click the body behind it, and a handle
  that is not drawn cannot be grabbed.
- An arrow seen end-on and a ring seen edge-on are no longer drawn, and a press there never
  turns the camera.
- New and Open put the camera back to the starting view; Open then frames the bodies.
- Top and Bottom look exactly straight down and up, and orbiting stops at the poles.
- A new or duplicated body that would land outside the view makes the view frame everything.
- Every command says in the status bar what it did: "Renamed to Ball", "Radius 22.5 mm",
  "Hidden Box 1", "Selected Cylinder 1", "Front view", and so on.
- A selected body is tinted clearly blue, so a selected sphere or torus is easy to see.
- A save or open that fails names the file once in its message.

**Known problems**

This list replaces the one under v0.1; everything there not repeated here is fixed and was
checked on the running app.
- A path on the command line that is not valid Unicode makes the app stop at start-up (exit 101),
  inside Makepad's own start-up code, before Solid runs.
- Open and Save read and write files on the UI thread. A slow volume or a large file can pause
  the window.
- Selection is outside undo history: Undo after Delete brings the bodies back unselected.
- Not yet tried on the running app: Open, Save As, and Save of a document that has never been
  saved, which use the macOS file dialogs (also Cmd-O and Cmd-Shift-S), and the "click again"
  guard of Open. The demo scripts reopen a file by starting the app with it, which opens it
  through the same code.
- The thin world axis lines look dotted where they cross the grid lines, and grow wider very
  near the camera.

## v0.1 "Blocks" (2026-11-30)

The demo script of `docs/ROADMAP.md` passes on a release build: `demos/v0.1.sh` plays it on a
hidden window and checks every step (it passed three runs in a row).

**What you can do**
- Start the app and see a 3D view with a ground grid and coloured X, Y and Z axes.
- Orbit (drag), pan (right button or Shift-drag), zoom (wheel), Fit (button or F), and jump to the
  Front, Top, Right and Isometric views.
- Add a box, cylinder, sphere, cone or torus from the toolbar. Each new body is placed on the
  ground to the right of the others and is selected.
- Select a body by clicking it in the view or its name in the object list; Shift-click adds to or
  removes from the selection, in both places. Clicking empty space clears it.
- Move the selection by dragging an arrow of the Move tool, or by dragging a selected body over
  the ground; turn it by dragging a ring of the Rotate tool (snaps to 1 mm and 5 degrees; Alt for
  free movement). Or type the position (mm) and rotation (degrees) in the properties panel.
- Change a body's sizes (width, height, depth, radius, top radius, tube radius) in the properties
  panel. Its exact size and volume are shown at once. Impossible values (zero, negative, not a
  number, a torus tube as wide as its radius) are refused with a message and the old value stays.
- Rename, recolour (eight swatches), hide and show (the box in the object list), duplicate and
  delete bodies.
- Undo and redo all of these, as many steps as you like (toolbar, Cmd-Z, Cmd-Shift-Z, Cmd-Y). A
  whole handle drag is one step.
- Save to a `.solid` file, start a new document and open a saved file; the model comes back
  exactly as saved. New asks you to click again before throwing away unsaved changes, and the
  window title shows `*` while there are any.
- Shortcuts, while the view has the keyboard focus: Q / W / E for Select / Move / Rotate, F to
  fit, Delete or Backspace, Escape to clear the selection, Cmd-A (select all), Cmd-D, Cmd-N,
  Cmd-S. Cmd-O and Cmd-Shift-S are meant for Open and Save As (see the last known problem).

**Known problems**
- Keyboard shortcuts work only after the view has been clicked. A click on a toolbar button, a
  list row or a field takes the keyboard focus, and Cmd-Z, Escape and the rest then do nothing
  until you click in the view again. The toolbar buttons always work.
- Closing the window does not ask about unsaved changes: they are lost. (Found by code review;
  not tried on the running app.)
- A new body can land partly or wholly outside the view (each is placed to the right of the
  others) and the view does not follow; press Fit. After New, the view keeps the previous
  document's camera: with a body moved to X 600 and fitted, New then Box shows an empty view.
- Selecting a numeric field and leaving it without typing writes the rounded value it shows
  (three decimals) back into the model: a radius typed as 12.34567 and saved becomes 12.346,
  marks the document changed and adds an undo step.
- Undo pressed while still holding a handle drag leaves the drag running. (Found by code review;
  not tried on the running app.)
- The status bar does not report renaming, recolouring, hiding or typed values; it keeps the
  previous message.
- A selected sphere or torus is shown only by a light blue tint (they have no edges to outline),
  which is easy to miss.
- Not yet tried on the running app: Open, Save As, and Save of a document that has never been
  saved, which use the macOS file dialogs (also Cmd-O and Cmd-Shift-S). The demo script reopens
  its file by starting the app with it, and starting with a file opens it through the same code.
