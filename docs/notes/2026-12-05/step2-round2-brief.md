# step2, second round: the seam's rule at its right width

To the engineer of `step2`. Your answers of 23:35 (kept below) settle what the kernel part
needs before it can be accepted. The cause stands. The repair is right for a seam by
topology and is not yet right for an edge its face uses once.

## Your answers, as received

1. Half bore. The bore cylinder is parametrized by arc length (r 2, u from 0 to 4π). Face 24 spans u 2π..4π and the drop put the edge at 4π. pick_seam_curve clamps each candidate's midpoint to the face domain, so the candidate at u=0 is moved to 2π, half a turn away. There du is opposite to du at 4π, so the two angle tests tie (0 and π). keep_first comes out false, and it kept u=0, a full turn away from the face. At 1e-9 off the binormal is right only when the face's span is not exactly half a turn. A half bore read with noise would still tie, so my EFF_ZERO guard does not make that case right. There is no step_seams cell for it.

2. With the repair limited to seams by topology (my first version), 29 of the 35 cells pass. Not repaired without the once-used case: lever at the origin with 1e-9 and 1e-7 noise (from my notes of that run: they read back accepted but about 113 mm³ short, 24018 against 24131, a wrong number), and lever at 80 mm with 1e-9 (refused). The 3 cells still failing at 1e-7 fail either way.

3. moved_by is the distance between S(u+P) and S(u), which is zero on a periodic surface (0 and 4.9e-16 in the probes). So the tolerance is never raised: that code is dead. Not logged over the table or over tools/gate/parts. I have not traced what reads the edge tolerance. seam_curves (the drop's own two-curve path) raises nothing.

4. There is none. I misread the domain: 4π is one turn at r 2. The loop is dead code and no test needs it. Commit 1419887a's message is wrong about this.

5. Nothing stops it. The periodic test and the parametric turn test should go first, and is_seam_of_its_face should be worked out only when needed.

## Rulings

**A. Two rules, one for each kind of edge, and neither rests on a test that can tie.**
- *An edge its face uses twice* (a seam by topology) has two sides whatever the drop
  returned: the pair, and the kernel's own choice by the binormal, as you have it.
- *An edge its face uses once*, lying along the seam, belongs on the side where its face
  is: of the two places (the drop's, and the seam a period over) it takes **the one that
  lies in the face's own domain** (with the slack you already use). The binormal is not
  asked. If both lie in it or neither does (the face's domain is the whole period, or is
  not known at that point), the drop's own trim stands, as upstream. Say in the code
  where `face_domain` comes from at this point and whether it can be the surface's
  natural domain; if it can, that is the "both" case.
- The exact case (`turn <= EFF_ZERO * period`) is then no longer special: a half bore's
  edge exactly on the seam and the same edge 1e-9 off it take the same side by the same
  rule. Take the guard out if the rule makes it unnecessary; if it must stay, say why.

**B. What is dead goes** (your 3 and 4): the tolerance that is never raised with
`moved_by`, and the search for a period among fractions of the domain. The message of
`1419887a` is wrong about the second; history is not rewritten, so the new commit's
message says so.

**C. Cost** (your 5): the surface is asked whether it is periodic, and the curve whether
it lies within a millionth of a period of a seam, before anything is sampled in space;
whether the face uses the edge twice is worked out only where it decides. For a plane
the new code then costs one question. Count the calls and the samples over
`tools/gate/volumes.sh` before and after this round, and give the table's CPU figure
beside `main`'s.

**D. The cells that hold A.** In `step_seams` (model) and in the facade's own
`kernel_seam_trims`:
- faces whose once-used edge runs along the seam, by span: a half turn exactly (the half
  bore), a third, a quarter, three quarters; on a cylinder and on a cone; with the edge on
  the low seam and on the high one;
- × the edge exactly on the seam, and 1e-11, 1e-9, 1e-7 mm off it on each side;
- × modeled (the `review_h_edge_grids` way) and read from a file Solid wrote with that
  noise;
- each cell: exact, the volume within 1e-6 relative of the modeled body's, the preview
  mesh closed.
With rule A's once-used half taken out (the pair offered and the binormal asked), the
half-turn cells fail: the count. With the whole repair out: the count (35 before).

**E. "Read back accepted but about 113 mm3 short"** (your 2, with the once-used case
out). That is an import that gives a wrong body and says nothing, and a file from
another program can hit a trim fault we have not met. What does the importer check
today that would have caught it: that every edge of the solid is used once each way,
that the preview mesh is closed, anything? Do not build a check in this round. Report
what exists, and whether "the preview mesh is closed, or the body is refused with
words" could be asserted on import at no cost beyond what the preview already does. It
becomes a piece of its own.

## Order

Wait for my word that the release check has ended. Then: B and C (they change no
answer; the facade's suite and the model's two tables must still pass), then A with D,
each as vendor commits of their own beside the tests that hold them; then the waiting
runs, one at a time, in the foreground of your own turn: the facade's suite; the
engine's; the model's whole crate; the app's crate; `tools/gate/volumes.sh` (every line
as recorded, the CPU figure); every demo. I run the kernel's own tests from my copy and
compare the volumes table myself when you hand back.

The rules of your first brief stand, all of them: nothing but `vendor/` in a vendor
commit; no network, no installs; never `patch` (it is an alias here: `git apply`);
never start the binary in any form but the hidden `--remote <file>` one and the two
exports (it has no `--help`: that opens a real window); honest reporting.

## What to hand back

At most 300 words, by SendMessage to "main", leading with "Can this be merged: Yes" or
"No": the commits, vendor apart; rule A as built, in two sentences, and where the face's
domain comes from; D's cells and the two counts; C's figures; E in three lines; every
expectation that changed; the runs with counts; what is left.
