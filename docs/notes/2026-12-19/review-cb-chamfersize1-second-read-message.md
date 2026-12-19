# Review CB, second read: chamfersize1 round 3 merged with today's main (message to the Codex reviewer), 2026-12-19 (decisions N-477, N-497, N-501, N-509)

Your report ("Not clean": a constant angle is not enough where a face
curves across the bevel; a degree-17 face hides a bump from 17 samples;
the crossing helper) was ruled as decision N-477, **law C: the built
rails are measured**; the angle samples are an early refusal only.
Round 3 came in three parts from the same engineer. **This read is on
what will merge: the trial commit `59d142ac` (branch
`trial/chamfersize1-main2`), which is today's `main` and the branch
`chamfersize1` at `baffe04f`.** It is checked out nowhere: take it into
a private copy under your folder
(`git -C /Users/edwardtan/git/solid-new archive 59d142ac | tar -x -C <your folder>`).
`main` for every comparison is the trial's first parent, `9510e756`.
This read's report is `report2.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-chamfersize1-r2/`.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never
edited):
- `docs/DECISIONS.md`, rows N-477 (law C), N-497 (my reading of the
  facade's change; "no target, no exact Chamfer"), N-501 (three tables:
  no narrowing for cost; the continued bevel), N-509 (this round as it
  came in, and my reading of its two commits).
- `docs/notes/2026-12-19/chamfersize1-round3-report-agy.md` (the rails
  measured after the blend: `7f331fac`, `01d6fdfd`, `afb7e81a`),
  `chamfersize1-round3b-stop-report-agy.md` (its stop on three tables),
  `chamfersize1-round3c-report-agy.md` (`b5102771`: an edge without a
  measurable target is refused; `baffe04f`: a surviving face is matched
  by unpadded box containment both ways). Tables in
  `chamfersize1-round3-evidence/`.

## What the trial holds beyond the branch

`main` took in `removealone1` (nothing near a Chamfer) and `shellexact1`
(a tapered Loft's flat walls become planes; it changes the same facade
file, `vendor/csg_brep_model/src/ops.rs`, in `loft` and above it; the
branch's changes are in `blend`, `chamfer` and below). The merge has no
conflict. I have read both sides' hunks: different functions.

## The question, put exactly

Does the trial `59d142ac` write a wrong part or a wrong number, or lose
work, that `main` (`9510e756`) does not? And are your three findings
closed?

## What I ask of this read

1. **Your three findings by your own steps and bodies:** the cylinder
   cut along its axis (rails 2.131 and 2.345 at Size 2), the degree-17
   face with a bump between samples, the crossing helper's panic and
   miss. For each: what the trial builds, exact or "about", the rails,
   the volume against your hand figure.
2. **Take-outs, each alone:** the rail measure after the blend; the
   refusal of an edge without a target; the padded box put back.
3. **Can the measure be fooled?** It is the only thing between a wrong
   bevel and the word "exact". My reading (N-497, N-509) is that every
   way it can err is a refusal, never an unmeasured exact. Try to break
   that:
   - a rail that is at Size at every sample (33 a span) and off between
     them;
   - a new bevel face taken for a surviving one, or a surviving one
     taken for new (`matches_old_face`: the box test is now the new
     face's inside point in the old box, or the old one's in the new
     box, to 1e-5; then the surface and the normal): a face that is
     trimmed at one end and grows at the other; two bevels in one plane
     of different Sizes; a bevel continued across a vertex in one
     feature and in two; a face whose inside point falls back to the
     middle of its parameter box;
   - a target with a face that is not a plane, a cylinder or a cone
     (`closest_on_extended_carrier` knows a line and a circle);
   - many edges in one feature, some right and one wrong: all or none.
4. **One step to the side.** A Chamfer on an imported STEP body; on an
   edge between a plane and a spline face; concave edges; dihedral
   angles of 60, 120 and 150 degrees (N-412: the size along each face);
   a Chamfer then a Fillet on the neighbouring edge and the other way;
   a Chamfer under a Pattern and a Mirror; Undo, Save, reopen.
5. **Two rows of the engineer's last table that I want explained**
   (`round3_continued2.tsv`):
   - `b3_three_collinear_pieces_s2`: on `afb7e81a` the exact build
     refused and the body came back "about" with **7904.000000 where the
     hand figure is 7892**: 12 mm³, a 6 mm piece of bevel missing. The
     exact build is repaired on the head. The triangle route's answer is
     not. Is it `main`'s (make `main`'s exact Chamfer refuse on a body
     of yours and read what the triangle route builds for bevels in a
     row), and what does a person see?
   - `b5b`, `b5c`, `b5d` (bevels on a slotted cylinder's rim): exact on
     all three builds, with volumes 3.8e-4 to 7.8e-4 mm³ off the hand
     figures. Which is off, the hand figure or the body, and what does
     the window write for it?
6. **What opens differently.** A part saved by `main` with an exact
   Chamfer that the trial refuses or reads "about": how many of the
   tracked parts (the engineer: 235 files, 249 Chamfer rows, 234 exact
   at a right angle, none refused that was exact), and one of your own
   making; what a person is told when it opens.
7. **Cost**, in CPU time or counts, never the clock: the measure on
   your largest body against the blend it follows (the engineer: 254 ms
   beside a blend of 1,159 ms on a plate with 529 holes; 536 × 535 face
   comparisons). Not a finding unless a person meets a wait; I have
   `chamfercost1` queued.
8. **The changelog against the build.**

## Runs (yours, on the trial in your private copy)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline,
release; one heavy run at a time.

- `cargo test --release --offline -p makepad-csg-brep-model --test chamfer_size`
- `cargo test --release --offline -p makepad-csg-brep-model --lib chamfer_verdict_tests`
- `cargo test --release --offline -p solid-engine --no-fail-fast`
- `cargo test --release --offline -p solid-model --test volumes --test named_files`
- `tools/gate/volumes.sh` (no line of `tools/gate/volumes.txt` changes)

Not yours: the facade's whole crate (it holds a test that waits idle for
900 s by design), the kernel's own tests, the model's and the app's
whole crates and the demos. They run on another machine on this same
commit, and I read them.

## Hand back

`report2.md` and your last message the same text. First line: "Clean" or
"Not clean" and why, in one sentence, on the question above. Then the
findings (each with its body, the steps, what is written and what is
true, and whether `main` has it); what held; the take-outs' panic lines;
items 3 to 7 one by one; the runs (exit, passed, failed, ignored,
seconds); the windows started and each ended with `quit`; every probe
you did not run. Times from `date`.

As before: the app's binary has no `--help` (a bare `solid`,
`solid --help` or an unknown flag opens a real window on the owner's
screen); hidden private windows only, each ended with the remote
client's `quit`; never Save As or an export; never a bare `patch`; never
`kill` or `pkill` in any form; change no source in any worktree and
commit nothing.
