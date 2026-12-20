# chamferabout1's changelog entry: the architect's wording for the merge, 2026-12-20 (decisions N-612, N-617)

Review CP's third read is clean and says what a person meets in the lines of the entry that are
written in an engineer's words (`review-cp-chamferabout1-report3.md`, item 5). These are the words
I put in place of them, as a commit of mine on the batch that carries `chamferabout1`. Nothing
else of the entry is changed.

## The entry's first paragraph

It says Solid "now evaluates its cutters and Boolean steps in the body's own frame". That
overstates: the cutters are still built in the world's coordinates and only the checks are taken
about the middle of the stock's box. In its place:

> When a Fillet or Chamfer falls back to triangles, Solid now fails the feature with a sentence
> whenever the result does not close without gaps, a cutter does not form a solid, the cut lands
> outside what the stock and the cutters allow, or a picked edge stays unchanged. A part away
> from the origin gets the answer the same part gets at the origin: a Fillet or Chamfer of 0.005
> or 0.01 mm on a 20 mm box 50 to 100 m from the origin builds as it does at the origin. An open
> mesh with uncut corners is no longer shown (for example, a 2 mm Chamfer on a 20 mm cube with a
> 2 mm corner Fillet, which previously showed an open body with an uncut corner and “about 8000
> mm3” where the part by hand is 7906.643 mm³).

## Still open, four lines

The line about the noise band ("below 2e-10 of the body's span, or 4e-14 of its distance from the
origin … `1e-12` of the summed tetrahedron magnitudes"):

> - A Fillet or Chamfer built of triangles that is smaller than about a hundred-millionth of a
>   millimetre on a 20 mm part is shown as built whether or not it changed the body: at that
>   size triangles cannot tell the two apart. As before this version.

The line tracked as `oneframe1` ("a stock that straddles the origin runs its Boolean where it
sits …"):

> - Where the exact kernel gives up on a Fillet and triangles take over, the same part can be
>   refused in one place and built in another. A 4 mm Fillet on a 60 × 30 × 20 mm plate with a
>   centred R4 slot, built of triangles, is refused at the origin (“could not be closed as a
>   solid body”) and builds 100 m away. In the app this plate builds exactly, at 31551.773 mm³,
>   in both places, and no wrong body is shown either way (`oneframe1`).

The line about the cutter in world coordinates ("An approximate finish cutter is still
constructed in world coordinates before the stock-frame shift …"):

> - A Fillet of about a ten-millionth of a millimetre on a part some 100 m from the origin is
>   refused (“did not change one of the selected edges”) where the same part at the origin
>   builds. Before this version that part was shown unchanged with no word.

The line tracked as `spreadplace1`. Its example is untrue as written: in the window the 0.01 mm
Fillet on a 20 mm box reads “about 8000 mm3” at the origin too, so a person sees no difference
between the two places. No example that Properties shows is known:

> - Far from the origin, Properties can write the volume of a Fillet or Chamfer built of
>   triangles with fewer digits than the body would bear. The figure shown is true to the digits
>   written. No part within 100 m of the origin is known on which a person sees the difference
>   (`spreadplace1`).
