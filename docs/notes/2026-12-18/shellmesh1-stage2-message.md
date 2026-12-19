# shellmesh1, stage 2 (the repair): the message to its Codex engineer, 2026-12-18 (decision N-479)

Your measurement is read whole and taken as it stands
(`docs/notes/2026-12-18/shellmesh1-stage1-report-codex.md`, the tables in
`shellmesh1-stage1-evidence/`; your worktree now stands on today's `main`
so both are inside it). My guess about the flood was wrong, and you showed
it at the boundary where it would have been. The cause is the platform's
triangle Boolean; your seven inputs go to the owner, who alone changes the
platform. This is the ruling for our side and the repair. Same worktree
(`.worktrees/new/meshS`, branch `shellmesh1`), same folder.

## The law (N-479)

**M (a). Where the stock's shape is proved, the cavity is built in one
piece and is never asked of the platform as a Boolean of sweeps.**
`shell.rs::prism` already proves a prism from the evaluated triangles and
builds its cavity directly, for no opening and for one. From now:

- **the ends of a proved prism**: any of its two ends may be opened, and
  the tool runs past each opened end by the wall, as it does today for one;
- **a proved rectangular block** (a prism whose section is one rectangle):
  any of its six faces may be opened; the cavity is the block with each
  kept face moved in by the wall and each opened face moved out by it;
- so the last cut never has a cap flush with an opened face;
- everything `prism` refuses today it still refuses (an inset that changes
  the outline's shape still falls through to `wall_layers`: the narrow
  neck of `demos/v0.21.sh` must keep its two cavities and "about
  4104 mm3").

**A flat side of a prism that is not a rectangular block** (an L opened on
one side and one end) is yours to propose and not required: only if a
table of yours shows an outline moved edge by edge right against hand
figures, with `valid_inset`'s proof carried over. Otherwise it stays on
`wall_layers` and is counted under (b).

**M (b). What still takes `wall_layers` after (a) is counted, not
changed.** I rule on it after the count.

**Not in this branch:** `shell.rs::check_volume` and anything from line
333 of `shell.rs` on (another branch in flight, `aboutdigits1`, changes
those lines and the `Solid::Shell` arm of `mesh_engine.rs`: stay out of
both; your change is in `prism`, `exact_shell` and above); a check on the
result; the platform.

## Measure first, before any commit

With (a) built and uncommitted:

1. **`stage2_direct.tsv`.** Every one of the 170 documents and every
   control of stage 1, on the triangle route and on the ordinary route:
   the route the cavity took; closed or not; the area on each outer and
   each inner plane against the hand figure; the distance of every inner
   wall from its stock plane, least and greatest; the volume summed from
   the stored coordinates against the hand volume; what a person reads
   and its distance from the hand figure in steps; one word: `right`,
   `refused` (with its sentence) or `wrong`.
2. **Go on only if there is no `wrong`**, every inner wall is at the wall's
   distance within the larger of 1e-9 mm and 16 floating-point steps of
   the stock's largest side, and every figure a person reads is within
   one step. A `refused` that `main` builds right is listed by name with
   its reason. **One `wrong`, or a last cut that still keeps the stock or
   a double sheet (your mechanisms 6 and 7) with the tool run past the
   openings: stop with the table.** The next step would then be a Shell
   built with no last cut at all, and that is mine to rule.
3. **`stage2_layers.tsv`: what still takes `wall_layers`.** Among the
   tracked parts (`git ls-files '*.solid'`), the engine's and the model's
   test bodies with a Shell, the demos' fixtures and scripts with a Shell,
   and the reviewer's three tables: each Shell that reaches `wall_layers`
   after (a), its stock in a few words, and right or wrong against a hand
   figure where you can give one (say where you cannot). No repair there.

## Then

4. **Commits** on `shellmesh1`: the construction in
   `crates/engine/src/shell.rs` (and nothing after its line 333); tests of
   their own commit; nothing under `vendor/`, nothing in `app/`.
5. **Tests that stay**: a table generated from lists (stocks: Box and the
   three-section Loft of equal rectangles; openings: both ends, both ends
   and one side, one end and one side, three sides; scales and walls
   taken from your seven mechanisms' smallest failing documents and from
   the 23 of the ordinary and stretch scans), each asserting on what was
   built against a hand figure: the volume, the area, and the inner
   walls' distance. Each row that failed on `main` fails on content with
   (a) taken out: show the runs. One test that the narrow neck still has
   two cavities.
6. **Runs on the final head** (`export CARGO_BUILD_JOBS=4
   RUST_TEST_THREADS=4`, release, offline, one heavy run at a time):
   `cargo test --release --offline -p solid-engine --no-fail-fast`;
   `cargo test --release --offline -p solid-model --test volumes --test named_files`;
   `cargo test --release --offline -p solid -- tests::clocks:: tests::temp_places:: tests::sources:: tests::window:: tests::demo_lines:: tests::new_features:: tests::seam::`
   (the app's guards read `crates/engine/tests`);
   `tools/gate/volumes.sh` (both recorded Shell histories as recorded);
   `tools/gate/demos.sh demos/v0.21.sh` and every other demo whose script
   has a Shell (name them). The app's whole crate and every demo on the
   merged tree are the architect's, on another machine.
7. **The changelog**: an entry under the version in work, in a person's
   words: what is now right (a thin-walled Shell of a large block or prism
   opened on several faces, where the body has no exact form), and what is
   left, with the count of table 3.

## As before

`solid` has no `--help`: a bare `solid`, `solid --help` or an unknown flag
opens a real window on the owner's screen; hidden private windows only,
ended with the remote client's `quit`; never `kill` or `pkill`. Never a
bare `patch`. The platform is read-only. `progress.md` as you go.

## Hand back

`report2.md` in your folder and your last message the same text: table
1's counts (`right`, `refused`, `wrong`) by scan and by mechanism, and the
refused by name; table 3's count and its wrong ones; the commits; the
tests and the take-out's panic lines; the runs (exit, passed, failed,
ignored, seconds); what you did not run; `git status --short` (empty).
Times from `date`.
