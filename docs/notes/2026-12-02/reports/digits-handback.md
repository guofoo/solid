# A number is shown only to the digits that are true (N-088): hand-back of branch `digits` (2026-12-02, about 20:54)

By a Claude engineer (Opus). This is the architect's record of the engineer's report, which
was delivered as a message. The brief is `rulings/digits-brief.md`.

**Can this be merged: Yes.** Commit `54a5c9a4`, then merge `f814cb26` with `main`. Neither
the kernel nor its facade was touched; the table of volumes did not move (33 bodies
compared, all as recorded). All 32 demo scripts; the whole suite, 1,722 passed, 0 failed.

## The cause: there was no fault

The fifth by-hand session reported an exact Revolve reading 38,288.16 mm3 "for 38,288.271".
Neither the body nor the window was wrong: the hand figure was. pi x 12187.5 = 38,288.160.
Three checks give 38,288.160466 for the knob's Revolve 1: Pappus from the saved sketch
points, the same integral at 1e-11, and the STEP reader. `DISPLAY_ACCURACY` was already
1e-9, and the profile is only planes and cylinders, so the architect's guess (a display
integral less accurate than the digits written) did not hold. (The architect has checked
the arithmetic: pi x 12187.5 = 38,288.160466.)

## What the window writes now

The engine gives a bound for each exact body's volume, area and centre
(`crates/engine/src/digits.rs`): for the volume, 1e-11 times the area of the curved or
curve-trimmed faces times the body's size. The window rounds volume, area, centre and mass
to that bound, never finer than three decimals. Nothing is made finer in the background,
because the number is already the 1e-9 integral that the acceptance checks compute. The
bound holds thirty times over against formulas (a sphere, a cone, a frustum, a torus
fillet and loft faces, alone and cut, a Shell of a cone, a 4 m cube) and about twelve times
over against the 1e-11 integral on the knob, a cover, the enclosure and a fixture. Every
part we have keeps three decimals. A 4 m cube with a 10 mm3 pocket reads 63999999990.

CPU: nothing added. The 1e-9 integral costs 11 ms on the knob, 186 ms on the cover, 88 ms
on the enclosure; a Shell of a pointed cone builds in 3.6 s. Integrating a thousand times
finer would cost 38, about 770 and 320 ms on the first three.

## Not done

An approximate body's "about" numbers are unchanged (ruling 3). Measure's face and edge
readings are not changed; edge lengths still come from an integral at 1e-6. The new engine
test takes about 65 s, because a sphere's faces take 5 to 9 s of CPU each.
