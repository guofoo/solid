# slotcorners1, the cut (N-379): hand-back of the Codex engineer, 2026-12-15, 13:05 to 15:09

The engineer's last message, kept as it came. Its tables are in
`slotcorners1-cut-evidence/`; the full report is appended to its `report.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/`.

---

# slotcorners1 — the cut, N-379

**Final head for the architect’s app run**

`29814b38b730fdc459936e4012d10293fa184edc`

Branch `slotcorners1`, worktree `.worktrees/new/reviewP`.

The cut is implemented. All requested final runs passed. The worktree is clean.

[Full report, appended at line 725](</private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/report.md>) · [Evidence folder](</private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/slot-cut/>)

## Commits

| Commit | Work |
|---|---|
| `a730d250` | Merged `main` at `0faf32d3` into `418d5a19`, including editwait1 |
| `a21da917` | Red construction and radius tests, field result assertion and source guard row |
| `9fb02f54` | Repeat Row, Length, Equal and Midpoint with ordinary drawing lines |
| `29814b38` | Check the settled result of the held solve and update the changelog |

The merge was clean. The existing grid helper `Window::enter` needed to assert `FieldCommit::Taken`. Its caller was added to the source guard’s table, increasing it from 22 to 23 entries. No guard was weakened.

## What the hold may move

The acceptance callback in `crates/model/src/document/sketch/fields.rs` calls `keeps_construction` after settling, before the document, Undo or ID counters change. It applies to `SketchEdit::Corners`, covering typed Corners and the rectangle Centre fallback beside a straight Offset.

The ordinary solve still runs first. I made no further change to reach.

The closed list is in `crates/model/src/document/sketch/fields/pose/held.rs`. Its matches over relations, curves, pattern layouts and Row directions have no default arm.

| Permitted movement | Reason |
|---|---|
| Typed perimeter | Its vertices and arc centres supply the requested tuple. |
| Offset partners | The tool’s Parallel and DistanceToLine pair, or OffsetRadius, identifies corresponding sides. |
| Row and Ring partners | The stored recipe identifies each corresponding seed and copy curve. |
| Symmetric | Reflection determines the partner given a stationary axis. |
| Coincident | The two points occupy the same position. |
| FilletCorner | Both trimmed sides carry their original sharp intersection. |
| Tangent and TangentAt | A circle of unchanged radius may follow the side’s perpendicular translation. A specified contact must follow by the same amount. |
| PointOn carrying a filleted outline | Every point, including the hidden corner, must undergo the same perpendicular translation as the carrying side. |

Copy links work in either direction. A separate curve selected in the same pattern gains no permission to move.

Fix, ArcContact, Horizontal, Vertical, HorizontalPoints, VerticalPoints, Parallel, Perpendicular, Equal, Length, Distance, DistanceToLine, DiameterToLine, DistanceToRound, Radius, Diameter, Angle, Midpoint, TranslationX and TranslationY alone authorize no additional movement.

The actual centreline, Mirror axis, Ring pivot and Row direction line must stay put. Internal pattern segments connect the permitted points. Every other point stays put. A separate circle’s radius is checked independently.

Movement means a Euclidean displacement exceeding **0.000001 mm**, `solid_engine::SMALLEST_LENGTH`, the threshold used by sketch motion advice. Radius changes use the same absolute tolerance.

The held fallback also requires unchanged outline membership, identities, curve endpoints, arc centres’ identities and arc directions. Permitted edge replacements remain on the ordinary route.

## The table

The 48 new cells enter through the drawing and copy commands and `commit_fields`. Each checks three Returns, Properties, the receipt, serialized document and revision. Successful edits check hand figures, identities, holds, recipes and Undo. Refusals require the original bytes.

| Drawing, each from seed and copy | Free refused | Fixed reached |
|---|---:|---:|
| Mirror of Line rectangle and Slot | 4 | 4 |
| Ring about a separate circle’s centre | 2 | 2 |
| Row along a slanted centreline or drawing line | 4 | 4 |
| Length on a slanted line whose direction is free | 4 | 4 |
| Equal to a separate slanted line | 4 | 4 |
| Midpoint of a separate slanted line | 4 | 4 |
| Slot arc Equal to an independent circle | 2 | 2 |
| **Total** | **24** | **24** |

The last pair of free cases catches a radius changing while the circle’s centre stays still.

For Mirror, Ring and Row, the fixed controls use the same widening. Where fixing the auxiliary geometry itself prevents that widening, the controls exercise the remaining freedom. Length and Midpoint widen from the opposite end, Equal translates at constant width, and the dimensioned circle control lengthens the slot at constant radius.

**Red at `418d5a19`’s model:** all 24 new free cases changed the file and said “Updated outline”. All 24 positive controls reached.

I also restored `main`’s model temporarily and ran the same tests. It refused all 48. The repaired build matches all 24 free cases’ receipts and point lists across three Returns. Each refusal preserves its starting bytes. All 24 positive controls retain the reviewed branch’s successful result.

### Existing cells changing category

Three of the former 702 cells now refuse.

| Cell | Former centreline V | Now |
|---|---:|---:|
| `Axis-Corners-true-Onto` | −2 | 3 |
| `Axis-Corners-false-Onto` | 8 | 3 |
| `Axis-RectV-true-Far` | 33 | 3 |

These are the Ø14 mm centreline witness. Allowing them would move the separate centreline. The rectangle Centre V request stays at 20 mm. Both Corners requests retain their old tuples.

All three end with “The sketch cannot take that shape.”

| Grid | Ordinary reach | Reach with sentence | Refused | Total |
|---|---:|---:|---:|---:|
| Round 2 | 500 | 26 | 176 | 702 |
| Original cells after cut | 497 | 26 | 179 | 702 |
| Added | 24 | 0 | 24 | 48 |
| **Final** | **521** | **26** | **203** | **750** |

The merged editwait1 test separately replays 60 existing cases.

### Take-out

Disabling only `held && !prior.keeps_construction(candidate, id)` reproduced **exactly the same 27 changed files** — the 24 new free cases and the three former centreline reaches.

The failures were on content. The condition was restored and the tree checked clean before the final runs.

[Red output](</private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/slot-cut/red-final.out>) · [Main comparison](</private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/slot-cut/compare.out>) · [Take-out diff](</private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/slot-cut/cut.diff>) · [All 27 failing cells](</private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/slot-cut/failures.txt>)

## Hidden release windows

I redrew the reviewer’s Mirror from both directions, first with the centreline free and then with both ends fixed. Every replacement used the whole JSON field value and was read back before Return.

| Construction | Typed on | Centreline U | Seed X | Copy X | Result |
|---|---|---:|---|---|---|
| Free | Seed | −5 | 10–50 | −60 to −20 | Refused |
| Free | Copy | −5 | 10–50 | −60 to −20 | Refused |
| Fixed | Seed | −5 | 10–70 | −80 to −20 | Reached |
| Fixed | Copy | −5 | 10–70 | −80 to −20 | Reached |

All Y limits remained 10–30.

The free cases gave the old Corners, the four Symmetric pairs about Line 5 and “The sketch cannot take that shape.” All three Returns preserved the clean title and starting bytes.

The fixed cases said “Updated outline”. After Save, the second and third identical Returns retained the Save message and unchanged saved bytes. One Undo restored the starting bytes.

My first window script incorrectly required “Updated outline” again on those no-ops. It stopped during the third window. I corrected the assertion and reran all four windows successfully.

[Saved parts](</private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/slot-cut/parts/trial/>) · [Window results](</private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/slot-cut/windows-checked.out>)

## Runs

All cargo commands and gates ran offline with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Times include compilation and come from `date`.

| Final run | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| Release build | Built | — | — | 6 |
| Grid | 21 | 0 | 0 | 118 |
| Source guards | 36 | 0 | 0 | 49 |
| Twelve model sketch targets | 180 | 0 | 0 | 204 |
| Model sketch unit tests | 4 | 0 | 0 | 5 |
| Whole model crate | 892 | 0 | 4 | 4,988 |
| Volumes | 39 | 0 | 0 | 154 |
| Demos | 34 | 0 | 0 | 1,018 |
| Corrected hidden-window run | 4 | 0 | 0 | 10 |

Commands, in the same order:

```sh
cargo build --release --offline -p solid -p solid-remote-client

cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields

cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::

cargo test --release --offline -p solid-model --test outlines --test sketch --test sketch_review --test sketch_tools --test sketch_anchors --test face_sketch --test sketch_file_roundtrip --test sketch_holes --test sketch_miss --test sketch_more --test sketch_motion_advice --test take_sketch_edit

cargo test --release --offline -p solid-model --lib -- document::sketch

cargo test --release --offline -p solid-model --no-fail-fast

tools/gate/volumes.sh

tools/gate/demos.sh

RUN=trial SUFFIX=-checked python3 -u "$STAGE/checked.py"
```

### Development and removal runs

| Run | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| Initial test compilation | — | Compile error | — | 13 |
| First construction fixtures | 0 | 1 | 0 | 28 |
| Corrected Ring fixture, red | 0 | 1 | 0 | 8 |
| First red grid | 18 | 3 | 0 | 119 |
| First main comparison | 0 | 2 | 0 | 25 |
| First implementation compilation | — | Compile error | — | 2 |
| First repaired tool grid | 13 | 0 | 0 | 44 |
| Complete red table | 8 | 3 | 0 | 38 |
| Complete main comparison | 0 | 2 | 0 | 22 |
| Complete repaired tool grid | 13 | 0 | 0 | 51 |
| Acceptance check removed | 8 | 3 | 0 | 28 |
| First window script | 2 | 1 | 0 | 9 |

The initial compilation caught the changed field result type and ambiguous imports. The first Ring fixture used a free-standing point, which the tool treats as a hole. I replaced it with a separate circle’s centre. The first implementation compilation caught an iterator without a Clone bound. Both compilation errors were corrected.

The red and removal runs failed on the expected changed files. The main comparisons failed on the positive controls, which require the branch’s hold.

[Every command, output, exit status and elapsed time](</private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/slot-cut/results.md>)

## Changelog

Added under the untagged entry’s “Still open”:

> If changing Corners would move a free mirror centreline, Ring centre or Row direction line, the edit is refused. To widen a mirrored outline, for example, type the corner’s U or V coordinate or place a Length dimension on the side. You can also fix the centreline first.

The existing rounded three-instance Ring limitation remains listed.

## Scope and cleanup

The model’s whole crate ran once. Four measurements remained ignored under its normal settings.

I did not run the app’s whole crate, assigned to the architect, or the unchanged engine’s suite. All requested runs completed.

All seven manual hidden windows, including the superseded run, acknowledged remote `quit` and were confirmed gone with `pgrep`, including a second check at hand-back. The demo gate ran its scripts unchanged.

`git status --short` and `git diff --check a730d250 HEAD` are empty. Nothing I started remains running. All commits remain local.

**Head `29814b38b730fdc459936e4012d10293fa184edc` is ready for the architect’s app run and the third read.**
