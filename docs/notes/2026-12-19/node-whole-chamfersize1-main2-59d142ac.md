# The node's whole run of `trial/chamfersize1-main2` (`59d142ac`, round 3's head with the `main` of 05:47), with the kernel's tests: red in the model's crate, two tests, both the branch's

Lease L2091, pinned to the Mac mini (the developer's compiler), queued 2026-12-19 05:50, ended 08:51;
the node's figures. `exit=1 seconds=6640`.

    whole: engine=0 model=101 app=0 build=0 volumes=0 demos=0 kernel=0

156 result lines: 5,489 passed, 2 failed, 8 ignored. 39 volumes as recorded; 34 demos passed;
the kernel's own tests green. This trial is the baseline N-511 left running; round 4 is being
built on a later head.

## The two failures

Both tests are on `main`, and `main`'s code passed both on the same box in the run of
05:30 to 07:15 (L2090: the model red there only in `removealone1.rs`).

1. `crates/model/tests/chamferend.rs:404`, `finishes_up_to_a_wall`: a table of 116 rows, the
   volume a Chamfer or Fillet removes up to a wall, built against by hand, compared as text
   to six decimals. 24 Chamfer rows differ, all on a conical Loft or a torus arc, each in the
   sixth decimal, each still exact:

```
--- expected (main)
+++ built on the trial
@@ -20,3 +20,3 @@
-conical Loft, widens below, one end | Chamfer 0.5 | 5.655766 | 5.655757 | +0.000009 | exact | silent
-conical Loft, widens below, one end | Chamfer 1 | 22.625482 | 22.625459 | +0.000023 | exact | silent
-conical Loft, widens below, one end | Chamfer 2 | 90.575731 | 90.575689 | +0.000042 | exact | silent
+conical Loft, widens below, one end | Chamfer 0.5 | 5.655767 | 5.655757 | +0.000010 | exact | silent
+conical Loft, widens below, one end | Chamfer 1 | 22.625483 | 22.625459 | +0.000024 | exact | silent
+conical Loft, widens below, one end | Chamfer 2 | 90.575736 | 90.575689 | +0.000047 | exact | silent
@@ -26,3 +26,3 @@
-conical Loft, narrows below, one end | Chamfer 0.5 | 5.657850 | 5.657841 | +0.000009 | exact | silent
-conical Loft, narrows below, one end | Chamfer 1 | 22.642185 | 22.642163 | +0.000021 | exact | silent
-conical Loft, narrows below, one end | Chamfer 2 | 90.710304 | 90.710252 | +0.000052 | exact | silent
+conical Loft, narrows below, one end | Chamfer 0.5 | 5.657851 | 5.657841 | +0.000010 | exact | silent
+conical Loft, narrows below, one end | Chamfer 1 | 22.642185 | 22.642163 | +0.000022 | exact | silent
+conical Loft, narrows below, one end | Chamfer 2 | 90.710308 | 90.710252 | +0.000056 | exact | silent
@@ -32,3 +32,3 @@
-conical Loft, widens below, both ends | Chamfer 0.5 | 5.061533 | 5.061513 | +0.000019 | exact | silent
-conical Loft, widens below, both ends | Chamfer 1 | 20.250965 | 20.250919 | +0.000047 | exact | silent
-conical Loft, widens below, both ends | Chamfer 2 | 81.151473 | 81.151378 | +0.000096 | exact | silent
+conical Loft, widens below, both ends | Chamfer 0.5 | 5.061533 | 5.061513 | +0.000020 | exact | silent
+conical Loft, widens below, both ends | Chamfer 1 | 20.250966 | 20.250919 | +0.000047 | exact | silent
+conical Loft, widens below, both ends | Chamfer 2 | 81.151478 | 81.151378 | +0.000100 | exact | silent
@@ -38,3 +38,3 @@
-conical Loft, narrows below, both ends | Chamfer 0.5 | 5.065702 | 5.065682 | +0.000019 | exact | silent
-conical Loft, narrows below, both ends | Chamfer 1 | 20.284370 | 20.284327 | +0.000043 | exact | silent
-conical Loft, narrows below, both ends | Chamfer 2 | 81.420602 | 81.420504 | +0.000098 | exact | silent
+conical Loft, narrows below, both ends | Chamfer 0.5 | 5.065702 | 5.065682 | +0.000020 | exact | silent
+conical Loft, narrows below, both ends | Chamfer 1 | 20.284370 | 20.284327 | +0.000044 | exact | silent
+conical Loft, narrows below, both ends | Chamfer 2 | 81.420606 | 81.420504 | +0.000102 | exact | silent
@@ -86,3 +86,3 @@
-torus (arc), widens below, one end | Chamfer 0.5 | 4.134067 | 4.134076 | -0.000009 | exact | silent
-torus (arc), widens below, one end | Chamfer 1 | 16.527546 | 16.527631 | -0.000085 | exact | silent
-torus (arc), widens below, one end | Chamfer 2 | 66.106295 | 66.106452 | -0.000157 | exact | silent
+torus (arc), widens below, one end | Chamfer 0.5 | 4.134069 | 4.134076 | -0.000007 | exact | silent
+torus (arc), widens below, one end | Chamfer 1 | 16.527546 | 16.527631 | -0.000084 | exact | silent
+torus (arc), widens below, one end | Chamfer 2 | 66.106296 | 66.106452 | -0.000156 | exact | silent
@@ -92 +92 @@
-torus (arc), narrows below, one end | Chamfer 0.5 | 4.142588 | 4.142596 | -0.000008 | exact | silent
+torus (arc), narrows below, one end | Chamfer 0.5 | 4.142590 | 4.142596 | -0.000006 | exact | silent
@@ -94 +94 @@
-torus (arc), narrows below, one end | Chamfer 2 | 66.666282 | 66.666372 | -0.000090 | exact | silent
+torus (arc), narrows below, one end | Chamfer 2 | 66.666283 | 66.666372 | -0.000089 | exact | silent
@@ -98 +98 @@
-torus (arc), widens below, both ends | Chamfer 0.5 | 2.018137 | 2.018153 | -0.000015 | exact | silent
+torus (arc), widens below, both ends | Chamfer 0.5 | 2.018139 | 2.018153 | -0.000013 | exact | silent
@@ -100 +100 @@
-torus (arc), widens below, both ends | Chamfer 2 | 32.212558 | 32.212904 | -0.000347 | exact | silent
+torus (arc), widens below, both ends | Chamfer 2 | 32.212558 | 32.212904 | -0.000346 | exact | silent
@@ -104,3 +104,3 @@
-torus (arc), narrows below, both ends | Chamfer 0.5 | 2.035175 | 2.035192 | -0.000017 | exact | silent
-torus (arc), narrows below, both ends | Chamfer 1 | 8.192115 | 8.192269 | -0.000154 | exact | silent
-torus (arc), narrows below, both ends | Chamfer 2 | 33.332634 | 33.332744 | -0.000110 | exact | silent
+torus (arc), narrows below, both ends | Chamfer 0.5 | 2.035182 | 2.035192 | -0.000010 | exact | silent
+torus (arc), narrows below, both ends | Chamfer 1 | 8.192114 | 8.192269 | -0.000155 | exact | silent
+torus (arc), narrows below, both ends | Chamfer 2 | 33.332635 | 33.332744 | -0.000109 | exact | silent
```

   On the conical Loft the built figure moves away from the hand figure by about 1e-6 mm³;
   on the torus it moves towards it. A person reads none of it (three decimals are written).
   What it shows is that the branch changes the body an exact Chamfer builds on these walls,
   not only whether it is accepted. Round 3's engineer and review CB did not run this test
   (my brief listed two of the model's binaries).

2. `crates/model/tests/loft_grids.rs:696`,
   `old_points_finish_their_own_rim_and_a_fixed_sketch_stays_fixed`: a Chamfer of 1 at
   (−8, 0, 0) on a Loft's rim, saved and reopened. Expected exact, 17115.181897 mm³; the
   trial gives 17108.249129 (the assertion is "exact and within 0.0005", so the log does not
   say which half failed). The Fillet at the same point passed. Not known: whether
   17115.181897 is right by hand or is `main`'s figure for an edge that is not at a right
   angle, which is the fault the branch repairs.

## What follows

Round 4's engineer is asked, at its hand-back, for both tests on its head: each differing
row with its hand figure, the layer of the branch that moves it, and for the Loft's rim the
hand figure and whether the body is exact. A recorded figure is changed only with the hand
figure beside it.

## The facade's crate on the same trial (lease L2092, then job J13), added at 09:18

Pinned to the Mac mini. The driver left with status 5 at 09:04 when the crate's test that
waits idle for 900 s met the node's idle verdict, as it does by design; the run went on as
job J13 and ended at 09:18. The node's figures: `exit=0 seconds=1562`, `facade: 0`;
15 result lines, 62 passed, 0 failed, 10 ignored.

So on round 3's head the facade's own tests and the kernel's are green, and the red is in
the model's two tests above. This is the baseline round 4's facade run is compared with.
