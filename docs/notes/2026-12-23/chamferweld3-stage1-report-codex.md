# The Chamfer weld centre measurement (chamferweld3 stage 1): the engineer's report

Codex engineer (fresh), worktree reviewP, branch `chamferweld3` at `12cf659a`; the kernel trial is commit `02be59e37` on the branch `chamferweld3-k`. Started 2026-12-23 09:12:03, ended 10:41:48 with status 0. Brief: `chamferweld3-stage1-brief.md`. Evidence: `chamferweld3-stage1-evidence/` (files over 200 KB are gzipped; the engineer's private copies of the kernel and facade and its log are not kept). The report follows as written.

---

For n equally spaced copies, Δc₂ = S n(n²−1) D² u_z (u_x,u_y,u_z/2) / (12 Vbuilt). I recommend K for stage 2.

## 1. Replay

On `12cf659a`, `base-item4-side.tsv` matches the reviewer's 204 rows byte for byte. I redirected only the probe's hard-coded output folder. All sixteen failures were exact centres, identical built and reopened. The 20 m Cut missed by 14.447864 mm against 1.311992 mm. The rotated upright missed by 2.749448 mm against 0.129304 mm. `review.tsv` compares all sixteen under K, B and C.

One correction to the review prose and brief. The probe's hand arithmetic gives (15.023972575, 2.207190386, 10027.347572287) mm. For seed volume v and centre c, subtract 8(1,1,19) from 2vc + v(0,0,20000) and divide by 2v−8. The exact reading has Z = 10041.795435884. The reported miss is correct.

## 2. Derivation and measurement

`query::volume_centre` in the facade calls the kernel's `brep_volume_centroid` at 1e−9. In `mass/integrator/properties.rs`, `solid_properties_about_mid` takes the whole box midpoint O. `selected_properties` sums oriented trims on separating faces bounding nonvoid regions. `topology/face/p2.rs` integrates z n_z for volume and z n_z (x,y,z/2) for first moment in that frame. The engine reads O + M/V. A vertex weld can close the topology while the surface trims leave residual flux.

All lengths are in mm. S is signed excess projected area per copy, including the sign reversal for a missing face. The notch loses a bottom triangle of base L and height g, so S = Lg/2. The upright loses a rectangle, S = Lg after the 90° turn. Tilt multiplies the area by the signed Z projection. With unit spacing direction u, pitch D and centred offsets tⱼ = D(j−(n−1)/2), Σtⱼ = 0 and Σtⱼ² = D²n(n²−1)/12. Expanding the integrands gives the first line's quadratic term. For two copies along Z this is S D²/(4 Vbuilt), or Lg D²/(8 Vbuilt) for the notch. With X or Y spacing or zero projected area it vanishes.

For the complete prediction `w3_law.rs` integrates the residual triangle at its three edge midpoints with equal weights, exact through degree two. It computes (δM − (c_hand−O)δV)/(V_hand+δV) using polygon moments and signed prism or box subtraction. At 45° the minimum Z rises by Size/√2. The initial tilted calculation omitted that change. `fulllaw-law.tsv` includes the correction, coordinate errors and predictions. In `sweep.tsv` the maximum coordinate miss differs from prediction by at most 0.000086 mm across 102 exact rows, including twelve oblique Unions. 62 centres exceeded doubt. All volumes and areas held. Equal openings cancel the spacing term in volume, leaving the local z offset. The final edit clears the reference in `engine.rs`, so `digits.rs` pays only a linear span term.

## 3. K

`K.diff`, local commit `02be59e37` on `chamferweld3-k`, accumulates by material shell about each shell's face-box midpoint, then adds signed mass times displacement. Single shells and the separate full-inertia API retain their old path. No acceptance threshold changed. All 102 sweep rows and 204 replay rows held. The 20 m Cut missed by 0.0000646 mm against 1.311992 mm. The kept XY mirror at −8.7 and the bored undo-out case switched from triangles to exact on both passes.

`roots.index` maps 1,348 tracked paths to 894 body roots (479 files without one) and 773 distinct tagged recipes. I built each with the 120 s final allowance and mesh-only, comparing the eight mass-property doubles as bits at zero sketch miss, route and diagnostic. `Kroots-all.tsv` covers 1,788 root/route pairs. No route or diagnostic moved, including 87 final and 402 mesh-only errors. `Kroots-delta.tsv` and `Kchanges.tsv` list the 17 changed exact roots, largest moves 3.402e−7 mm³ in volume and 1.360e−9 mm in a coordinate. No mesh-only change. Both volume gates matched all 39 and both kernel runs passed 2,593.

The K facade suite failed. I applied the probe cap to the suite too. After 91 passes and 9 ignored in completed binaries, `kernel_tangent_end` passed its side test, ignored one and ended on signal 24 at the CPU limit during the narrowing-face table. The remaining binary passed 8 separately. I did not rerun the interrupted table in the timebox.

## 4. B

With x,y,z the box half-spans padded by the weld distance, the moment integrand has norm at most z √(x²+y²+z²/4). Multiply by the existing old plus final edge-strip area and divide by built volume. This assumes that area bounds the open projection with multiplicity and the existing volume charge covers the denominator. The facade lacks signed projected areas, locations and changes per shell. `B.diff` charges dropped references. `B2.diff` extends it to every whole-skin comparison because a second Pattern can carry a bad integral. B misses all four repeat centres. B2 covers them but neither covers the four volume failures below.

`price.tsv` gives the cost. Both variants cover the sixteen and all 102 sweep rows. Of 40 previously covered sweep rows, 26 lose no digits, ten lose one, one loses two, two lose three and one loses four. For two Z copies with the corner Cut, at 2 m, 20 m, 200 m and 2 km the written centres in mm are (0,0,1000), (0,0,10000), (0,0,0), (0,0,0), at steps 100, 10000, 10⁶ and 10⁸.

## 5. C

`C.diff` in a private facade copy checks planar walls around an orthogonal corner box or a straight square-ended bevel, rejecting ambiguous intersections with the padded tool. It subtracts the box or triangular prism's volume and first moment. A corner trades equal areas. A bevel changes area by Ls(√2−2)−s². The trial assumes the matched supporting walls actually cover the corner, a condition to prove before shipping. `C1law-law.tsv` and `C1side-item4-side.tsv` cover all sweep and review failures. At 20 m the Cut still misses by 14.447864 mm and now pays 14.4478642 mm.

`side.tsv` covers six operations at four spacings. The second Pattern holds under C. All four closed Shells are refused on every run. The crossing Cut and Hole change only one opening, so ΣSⱼtⱼ survives in volume. At 20 m they miss by 1.112625 and 0.948081 mm³ against 0.153087 and 0.210507. Both volume and centre fail at 20 and 200 m under C. K holds both and makes both 2 km rows exact. The crossing box subtracts its volume less the bevel wedge. The bore subtracts a cylinder less the wedge over a half disk, 2r³/3.

## 6. Two narrower trials

**Welded operands only.** In `ordinary.diff` the separated-Union comparison requires positive reported distance. `ordinary.tsv` shows 44 unchanged rows and six with smaller doubts alone, the four box Patterns and two cylinder Patterns. No route, raw figure or step changed. `ordinary-roots.tsv` shows all 235 Chamfer recipes identical on both routes. I excluded the other 659 body roots by recipe. The private facade's four weld tests and the engine's 183 unit tests passed. Six model weld tests passed.

**Reject this narrowing.** `tangent_turns` failed twice, 44 of 784 readings outside doubt, 32 centre and 20 volume with eight in both. Restoring the original comparison passed all 784. `turns.tsv` lists the paired readings. The ArcDip Pattern turned 37° about X, spaced 20 m along Z, misses by 0.01818 mm against 0.00320. Zero reported distance does not guarantee zero flux.


**Envelope.** `R.diff` adds the new weld's volume charge on a failed composite Chamfer check when the input is uncharged. It leaves the 1e−9 slack unchanged. `bore.tsv` gives all seven gaps both passes. All 70 trial readings held, all exact. At −45 nm the volume changes from about 7000 at step 1000 to 7020.8 at 0.1. At −30 and −10 nm it reads 7020.79 at 0.01.

`flare.tsv` compares the original 522 and 108 stress rows with the saved hand integrals. All fields emitted by the measurement matched between runs. The main grid kept 274 exact, 230 triangle and 18 refused, with one triangle volume outside doubt (`F-cyl--10-s4`), two existing exact volume misses and one exact area miss. All seven `chamfer_flare` tests passed. `traps.tsv` lists 48 new bodies, notch X at 8, 15 or 22, gaps of 10, 30, 45 or 80 nm and four slot starts. I subtracted the through-slot prism less its overlap with the wedge. 28 switched to exact, eight stayed exact, twelve stayed refused. All 36 exact bodies held volume, area and centre. No wrong exact admission found.

## 7. Recommendation

Take K alone to stage 2. It removes the quadratic term and the unequal-opening volume leak at source. It leaves local weld error, possible amplification within one connected shell and the separate full-inertia query to check. Retain law W and the comparison on separated Chamfers. B loses useful digits and C leaves crossing edits exposed. Keep the envelope change separate and verify the new charge belongs solely to the current cut before adopting it.

## Runs

`runs.tsv` and `commands` give starts from date, commands, exits, seconds and counts. Release, offline, four jobs and test threads. Times below are PST on 2026-12-23. Counts are passed/failed/ignored for completed binaries. Probe passes mean the table ran.

~~~
Start    Run Exit Seconds Counts
09:12:33 base 0 30 1/0/0
09:13:23 roots 0 534 2/0/0
09:22:20 baselaw 0 7 1/0/0
09:22:27 basetrap 0 1 1/0/0
09:22:28 basebore 101 1 -
09:22:43 law 0 7 1/0/0
09:22:50 retrybore 0 30 1/0/0
09:23:20 baseflare 101 24 0/1/0
09:23:55 retryflare 0 25 1/0/0
09:24:20 basevol 0 100 39 matched
09:26:01 basekernel 101 0 -
09:26:11 retrykernel 0 314 2593/0/0
09:31:30 fulllaw 0 14 1/0/0
09:31:44 Klaw 0 49 1/0/0
09:32:33 Kside 0 11 1/0/0
09:32:55 Kkernel 0 210 2593/0/0
09:36:25 Kfacade 101 2341 91/0/9
10:15:29 Kvol 0 170 39 matched
10:18:19 Kroots 0 548 2/0/0
10:27:27 Kremaining 0 1 8/0/0
10:27:31 Blaw 0 55 1/0/0
10:28:26 Bside 0 12 1/0/0
10:28:38 Claw 101 0 -
10:28:43 C1law 0 44 1/0/0
10:29:27 C1side 0 12 1/0/0
10:29:39 Rtrap 0 10 1/0/0
10:29:49 Rflare 0 29 1/0/0
10:30:18 Rbore 0 44 1/0/0
10:31:02 Rpins 0 14 7/0/0
10:31:19 B2law 0 17 1/0/0
10:31:36 B2side 0 13 1/0/0
10:31:49 Ofacade 0 6 4/0/0
10:31:55 Oengine 0 33 183/0/0
10:32:28 Oshort 0 37 5/0/0
10:33:05 Oroots 0 227 2/0/0
10:36:57 Ocontact 0 73 1/0/0
10:38:16 Oturn 101 37 0/1/0
10:39:00 Orows 101 37 0/1/0
10:39:37 headrows 0 60 1/0/0
~~~

The first bore and flare probes could not find relocated inputs. The standalone kernel needed the workspace's local dependency mappings. The first private facade build resolved the platform symlink twice. All four setup failures passed on corrected reruns. The interrupted K test remains incomplete. The timebox left out the ordinary trial's three long motion tests, `moves_and_copies`, `tangent_motions` and `rim_turns`. I ran no application, app tests or demos, as instructed.

Only K was committed, locally on its own branch. All trial changes were removed from `chamferweld3` at `12cf659a`. `git status --short` is empty. All my foreground commands have returned. Nothing of mine is running.
