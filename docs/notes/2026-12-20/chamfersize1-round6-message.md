# chamfersize1, round 6: the six cells are another part, and one figure has no test (to the same engineer), 2026-12-20 (decision N-628)

Review CU read your round 5 on a trial with today's `main` (which
gained a batch of five other branches at 08:39; none of your cells
moved with it). Its report is in your folder:
`notes/review-cu-chamfersize1-report.md`. Read it whole first.

**What held, and it is most of it.** All twelve moved cells agree with
the reviewer's own hand figures to 1.4e-7 mm³. The kernel's refusal on
the six cells is right (the angle runs from 99.926° to 90.861° along
the arc where the Fillet meets the leaning wall) and the same at two
offsets and two scales. The six triangle bodies are inside their
written steps. Nothing else in the repository moved. Three new leaning
stocks built to hand. Thank you.

**What did not, and it is small in code.** Two things.

## 1. The six cells are a Chamfer on the picked edge alone

`together.solid` and the flat Pair and Trio cells: the pick runs on
from the corner edge round the Fillet's arc to the bottom edge. `main`
says so in Properties ("3 edges, 48.054 mm in all") and cuts all three
(by its old law). On your branch the exact kernel refuses, and the
triangle route cuts **the picked edge alone**: the bottom edge has no
chamfer at all (every vertex at y = 0 sits at x = 8.000000; the
reviewer's pictures show the strip on `main` and none on the trial).
Your `flat_pair_trio_hand` describes that body, so the test passes,
and your report's line 122 says the written figures hold either body.
They do. The body is still another part than the one the pick asks
for, and nothing a person reads says an edge is left sharp.

**Ruled (N-628).** That the triangle route does not follow tangent
edges is `main`'s, known and in the changelog (`chamferabout1`,
N-511). You are **not** asked to make it follow them, nor to refuse
the feature, nor to change any sentence in the app. What the branch
newly does is send a part that was exact onto that route, and the
record must say exactly what a person then gets:

- **The changelog.** The sentence that ends "now opens as "about" with
  the reason in Properties" goes on to say the rest of it, in a
  person's words: on such a part the Chamfer is cut along the picked
  edge only; the Fillet's arc and the edge beyond it, which the pick
  ran on to and the build before this version cut, are left sharp.
  Give the notes' part as the example with both readings, each from a
  run of yours (the reviewer read "volume 10126.35 mm3" on `main` and
  "about 10100 mm3" on the trial for `together.solid`). The still-open
  line that names the side-edge Chamfer round a Fillet says the same.
- **The test.** `flat_pair_trio_hand` and the cells that use it say in
  their names or in a comment beside the figure what the figure is:
  the picked edge's plane alone, carried down until it runs out on the
  Fillet; the chain's other two edges uncut. And one assertion on the
  built mesh that this is so (for instance that no vertex of the
  bottom +X edge is set back), with a comment that it is a known
  departure to be removed with `chamferchain1`, so that whoever makes
  the triangle route follow the chain is told by a red test that the
  figure and the changelog line go with it.

## 2. The round figure and two saved-part cells have no test that fails without them

The reviewer put the round Chamfer's figure alone back to `main`'s
(63.71602470688 for your 45.209131677435) and **both tests passed**:
the six round cells (R1 and R2, Chamfer, Pair and Trio) are held only
through steps of 1000 to 10000. With all four old figures back,
`review_bq_saved_files` still passed: BChamfer and BSide are held only
through a step of 100. Your figure is right (the reviewer's Pappus sum
and the exact twin agree to 5e-9). But a repair is done when its test
fails with the repair taken out, and for these it does not.

Asked: assertions that reach them. The exact twin's raw volume
against the hand figure for the round Chamfer cells (17086.9428059 by
the reviewer's sum for R1; R2 is eight times it), and the same for
BChamfer and BSide against their exact figures, each to a tolerance
that separates the two laws by a wide margin and that you state. Then
the take-outs again, each alone:

1. the round figure alone back to 63.71602470688: red;
2. all four old figures back: `review_bq_saved_files` red as well as
   `interpolated_lofts_and_exact_twins`;
3. the three you showed in round 5 (old figures; Bottom alone; Side
   alone): still red.

Each with its panic line, restored, green.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one at a time, in the foreground, each inside a
CPU limit (`( ulimit -t 3600; … )`).

- The two tests by exact name, as the reviewer ran them:
  `cargo test --release --offline -p solid -- mass_properties::about::interpolated_lofts_and_exact_twins mass_properties::about::review_bq_saved_files --exact`
  (under half a minute each time once the binary is built), for the
  green runs and for each take-out.
- The seven guards on the final head:
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- **Not** the whole `mass_properties::` filter and not the model's
  crate: nothing that builds a body changes in this round. If you find
  that something does have to change outside `app/src/mass_properties/`
  and `CHANGELOG.md`, stop adding and say what and why in the report.

**The count before every run of the app's test binary.** It is the
heaviest thing on this machine and two at once is the limit. Before
each run:
`ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`
Start only while that prints 0 or 1, and **write the count you read
beside the run in your report**. If it prints 2, wait and read again
(another engineer holds one place for several hours; the second is
yours for these short runs).

No window is needed in this round and none is opened. (`solid` has no
`--help`: `solid --help` or `solid` alone opens a real window on the
owner's screen.)

## Hand back

`report-round6.md` in your folder and your last message the same:
times from `date`; the two changelog passages as they now read; the
test's new assertion and names; the new assertions for the round
figure and the two saved-part cells with their tolerances; each
take-out with its panic line; every run with exit, passed, failed,
ignored, seconds and the count you read before it;
`git log --oneline 90f45e7e..HEAD`; `git status --short` (empty).
