# `step2`, second round: hand-back at `c0f91bf0` (received 03:40)

On `../2026-12-05/step2-round2-brief.md` (rulings A to E).

## The hand-back, as received

Can this be merged: Yes, but only if you accept that I departed from ruling A in 2d2c84b8. Without that commit, No.

**Commits.** Vendor-only commits: d73e9c35 (B+C; its message says 1419887a's was wrong), 8aaeaaf5 (rule A plus the facade's 112 cells), 2d2c84b8 (the departure). Model: c25a6aef. Merge: c0f91bf0.

**Rule A as built.** An edge its face uses twice gets both sides, and the binormal chooses. An edge its face uses once takes whichever place lies in the face's domain, without the binormal. If both places lie in it, the binormal is asked; if neither, the drop's trim stands. `face_domain` is `face.uv_domain`: SetSurface sets it to the surface's natural domain, and booleans narrow it (the half bore). The reader's faces keep the natural domain, which is the "both" case.

**Why I departed.** With the drop's trim in the "both" case, step_seams went from 3 to 6 of 128 failing, and the file-read sectors to 1 of 64. In that case the clamp moves nothing, so the binormal cannot tie. The EFF_ZERO guard is gone.

**D's cells.** Facade: 112 cells, all pass. With the binormal asked for once-used edges, 9 fail, all half-turn cells. With the whole repair out, 0 fail; the first table fails 4 of 12. Model, read from file: 64 cells pass. With the repair out, or rule A alone, 1 fails. I did not rerun the 128-cell table with the repair out; it was 35.

**C.** Calls stay at 10871. Curve samples go from 97839 to 14976, surface evaluations from 225536 to 11664, topology work from 10871 to 648. Volumes CPU: 319.8 s on the branch, 321.5 s on main.

**E.**
- The reader already checks the file's flux volume and area against the built body, and that the preview is closed, oriented and encloses the built volume.
- My 23:35 answer was wrong: the 24018 body was refused, with words.
- The closed-preview check is already asserted, for one hash pass over the preview.

**Expectations changed.** In the merge, two app expectations of Mirror 1 failing: main's c25a5326 makes it succeed.

**Runs.**
- Facade: 34 passed, 5 ignored.
- Engine: 448 passed.
- Model: 797 passed, 4 ignored.
- App: 934 passed, 4 ignored.
- Volumes: 39 of 39 as recorded.
- Demos: 34 passed, 0 did not.

**Left.** Your kernel tests and volume comparison. Still refused: three files at 1e-7.

## The architect's reading (N-085: the kernel change read in person)

- **The kernel change as it stands** (`git diff main...step2 -- vendor/csg_brep`: 3 lines
  in `kernel.rs`, 165 in `topology/edgeuse/p3.rs`), read whole:
  - a new switch `uv_trim_seam_within_zone_tol`, on by default, named as not upstream;
  - `seam_pair_within_zone` asks whether the surface is periodic first (a plane is asked
    nothing more), then where nine samples of the one dropped curve lie in parameters
    (within a millionth of the period of a seam), and only then anything in space
    (longer than the zone tolerance, within it of the seam); it makes the curve a period
    over and checks that it starts where it should;
  - in `create_uv_trim_curve`, only when the drop came back as one curve: an edge its face
    uses twice is given the pair and the kernel's own choice by the binormal (the drop's
    curve if that does not choose); an edge used once takes the place in the face's own
    domain when exactly one lies in it; when neither does, the drop's curve.
- **The departure from ruling A is accepted, and the ruling was wrong where it differs.**
  I ruled that when both places lie in the face's domain the drop's own trim stands. But
  that is the case of every face the STEP reader makes (it keeps the surface's whole
  domain), which is the case the repair exists for; with my rule three more cells of the
  128 and one of the 64 read from a file fail. The engineer's reason holds on reading:
  the binormal's tie on a half-turn face came from the clamp moving the far candidate to
  the face's other end; with the whole domain nothing is clamped, the two candidates are
  asked at one point in space, and the test compares 0 with pi. The half-turn cells (9
  fail if the binormal is asked there) are kept by the in-domain rule. So the rule is:
  in the face's domain if exactly one is; the binormal if both; the drop's if neither.
- **What each table holds, said exactly:** the facade's first table (12 cells) fails 4
  with the whole repair out; its 112 once-used cells pass with the whole repair out and
  fail 9 with the wrong rule, so they hold rule A's once-used half against the binormal,
  not the repair against nothing; the model's 128 cells fail 35 with the repair out (not
  rerun this round) and its 64 file-read sectors fail 1 with the repair out or rule A
  alone. Three files at 1e-7 mm of noise are still refused: listed.
- **Ruling E is answered**: a body read short was refused with words (the engineer's
  earlier "accepted" was wrong); the reader already compares the file's volume and area
  with the built body and asserts the preview closed. No piece of its own is needed.
- **Two app expectations changed in the merge** (Mirror 1 failing, where `main`'s
  `c25a5326` makes it succeed): the reviewer reads them.
- **Left to me:** the kernel's own tests on this kernel (2589 passed on `main`'s; running
  from my copy at low priority since 03:45), and the volumes table on the merged tree
  before the merge. Then a reviewer who wrote none of it (v0.34.2; after the tag's own
  reviews have their places).
- **The kernel's own tests, run by me at 03:45** on a copy of `step2`'s `vendor/csg_brep`
  (`c0f91bf0`): 2589 passed, 0 failed, 0 ignored; the same 2589 names as the last run on
  `main`'s kernel. So the kernel part is accepted (N-085); the volumes table is compared
  on the merged tree before the merge, and a reviewer reads the whole first.
