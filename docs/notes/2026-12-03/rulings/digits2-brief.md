# The digits the window writes are true (decision N-088), for a body that is not perfect

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first, and decisions N-040, N-085,
N-086, N-088 and N-094 in docs/DECISIONS.md.

## Why

The grade this product is held to gives 25 of 100 points for "it tells the truth: sizes and
volumes are right". Decision N-088 says a number is written only to the digits that are
true. `crates/engine/src/digits.rs` holds the rule: an exact body's volume carries a bound
on its error, an approximate body's is written with "about", and the window writes digits
down to that bound and never past three decimals. A reviewer has now shown three places
where the bound is not true. No wrong digit was seen written for an exact body, because
the three-decimal floor hides the gap; for an approximate one a wrong digit is written
today. The review: /Users/edwardtan/git/solid-new/docs/notes/2026-12-03/review-j-solver-names-hole.md
(findings 4 and 6, and the first item of "Found on the way"). Its throw-away tests:
docs/notes/2026-12-03/review-j-probes/ (`review_j_stored`, `review_j_single_blind_bound`
and the hub cases). A probe is where your failing test starts.

## What must be true (the rulings; they say what, not how)

1. **A volume is not written to digits that the sketch beside it contradicts (finding 4).**
   Since v0.33.7 a stored sketch that is within the document's tolerance of its
   dimensions (0.000001 mm) is kept exactly as stored (decision N-094: that stays; a file
   is not changed by being opened). A block drawn 400 x 200, extruded 100, with one corner
   0.00000099 mm off in the file, reads 8,000,000.010 mm3 beside labels that say 400 x
   200 x 100. The bound on a body's volume, area and centre includes what its sketches
   really hold: the largest distance by which each sketch that built it misses its
   dimensions and relations, as measured when the sketch was read or solved (not the
   tolerance's worst case, which would cost every part a digit), carried to the body
   through what was made from it. The block then reads 8,000,000.0 or what your bound
   allows, and a sketch solved by this app, whose miss is far smaller, keeps its digits:
   show both. Say how the miss travels from the sketch to the number (the engine knows
   the sketch's pose and the area a point moves; no kernel type in `app`, `viewport` or
   `model`).
2. **The bound of an exact volume is true (finding 6).** On a cylinder of radius 10 by 40
   with one radial hole of 4, turned by [16, 27, -32], the volume is off by 0.000045 to
   0.000057 mm3 against a bound of 0.0000021; on a hub, two radial holes 90 degrees apart
   are off by 0.00017, three by 0.00024, six by 0.00049, against a bound of 0.0000083;
   the hub scaled ten times, 0.017 against 0.0084. **Find the cause first** (where the
   error comes from: the integral over faces cut by a non-coaxial cylinder; a tolerance of
   the cut; the turn) and say it in two sentences. Then the bound is one the body keeps:
   for the reviewer's family and its neighbours (holes at 30, 45, 60, 90, 120 degrees;
   2, 3, 6 and 12 of them; three sizes of hub; three turns of the part), the true error,
   against closed forms you work out and name, is under the bound, and the digits follow
   the bound. If that costs a digit on such parts, it costs a digit: say on which.
   **Prefer a repair outside the kernel.** If the cause is under `vendor/`, stop at the
   cause and the smallest case and hand back: a change there is reviewed by the architect
   itself (decision N-085) and is not yours to make in this round.
3. **"about" is written to the digits the facets allow ("Found on the way").** An
   approximate Revolve (a profile with one edge from (0, 0) to (5, 20), touching its axis
   at one point) reads "about 5,752" where the solid is 5,759.587: seven off under a claim
   of half a cubic millimetre. A body drawn with facets of 72 a turn can be a part in a
   thousand short on a round face. An approximate body's volume, area, mass and centre
   are written to the digits that its facets bear out ("about 5,760" here), from a bound
   that you derive from the mesh itself (its round faces and how finely they are cut),
   not from a fixed half unit. The check of decision N-086 that an "about" volume is
   within what its stock and tool allow stays.
4. **One place decides the digits**, for the status, the panel, Measure and what an
   export says: find every place that formats a volume, an area, a mass or a centre and
   show that each goes through it. List what you found.
5. Every acceptance check of the exact path stays; a body is never called exact that was
   not verified. `tools/gate/volumes.sh` reads as recorded (it writes six decimals of its
   own and is not the window).

For every case you make work, name its neighbours and test them too. The demo scripts
compare volumes the window writes with hand figures: where a body now shows a digit
fewer, the script's comparison changes with the smallest change, listed with its reason;
a script that compared to 0.001 on a body whose bound is still under 0.001 is unchanged.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/fixhist , on branch `digits2`, cut
  from `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/digits2
- Others at work. The sketch's solver (`crates/engine/src/sketch/solver.rs`, a centreline
  that must stay): do not change how a sketch is solved; read its miss, do not repair it.
  A Hole on a round face (`crates/engine/src/radial_hole.rs`, `extrusion_end.rs`) will be
  repaired by another engineer for two findings of the same review: leave the Hole's
  geometry alone. Replace Reference (`crates/model/src/document/attachment.rs`). Review
  H's repairs, Delete with what is built on it, Revolve Cut. A reviewer, read-only. Where
  you must change a file one of them lives in, make the smallest change and name it.
- A test takes its temporary folder from `TempPlace` (decision N-092); a guard test fails
  otherwise.
- **Change nothing under `vendor/`.**

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- No kernel type appears in `app`, `crates/viewport` or `crates/model`.
- Start the app only with its window hidden and private folders:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path.
- A test waits for something it can observe, up to the seconds in `tools/gate/hang-seconds`
  (`GATE_WAIT`); a test `tests::clocks` fails when a test waits on a deadline in literal
  seconds. Speed is measured in CPU time or in counts, never against the clock.
- Commit on `digits2` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it with its reason. A script must still check what it checked before.
- The changelog: a new heading directly under the entry of v0.34 at the top of
  `CHANGELOG.md`, `## v0.33.12: the digits a body can bear (2026-12-03)` (the architect gives it its number at the merge),
  written for a person who uses the app; and take out of the known problems of v0.34 and
  v0.33.10 the lines that are no longer true. Leave `docs/` and `AGENTS.md` to the architect.
- Before you hand back, on a release build of the branch: `git merge main` first, then
  build every target, tests included (`cargo test --release --offline --no-run`: two
  branches that merged cleanly as text did not compile together today); every `demos/*.sh`
  once (33 of them); `cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`
  (a recorded table of the volume of every part we have: a body that was exact keeps its
  numbers, every line that differs is explained in your hand-back, and the table is not
  written anew). Report honestly: a failure is a failure, a skipped check is skipped.
- Timebox: about two and a half hours. Order: 2 (the cause first), 3, 1, 4. When time runs
  short, stop at a clean commit and say exactly which are done.

## What to hand back

Your final message, at most 300 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then: the cause of ruling 2 in two sentences and
whether it is under `vendor/`; per ruling what is true now and which test shows it, with
the numbers before and after; which bodies show a digit fewer; the places that format a
number; the demo scripts you changed, each with its reason; what you did not do. Do not
hand back while a check is still running.
