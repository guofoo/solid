# mainred1: two red tests of the app on `main` (brief for a Codex engineer), 2026-12-14

You are an engineer on Solid, a CAD application in Rust. Read `AGENTS.md` at the root of
your worktree; the rules at the end of this brief bind you. Your worktree is
`/Users/edwardtan/git/solid-new/.worktrees/v017`, on the branch `mainred1`, made from
`main`. You work only there, commit there and push nothing.

`main` has two red tests in the app's crate (package `solid`). Each came with a merge
whose branch had not run it. Both repairs are small and are tests only: no behaviour of
the app changes, and nothing outside `app/src/tests/seam.rs` and
`app/src/refresh/tests/approx1/cells.txt` is edited. The ruling is decision N-342 in
`docs/DECISIONS.md`.

## 1. A source guard takes a range for a field (since merge `3cdcc787`, `barfit3`)

`tests::seam::the_window_asks_the_engine_for_pick_meaning` fails:

    use an engine or document pick query:
    app/src/refresh.rs:93: .ends

Line 93 is `let first = &text[..ends.first().copied().unwrap_or(text.len())];`, where
`ends` is a local list of the places a status can be cut. `violations` in
`app/src/tests/seam.rs` walks every `.` of a file and takes the identifier after it for a
field; `forbidden` holds `ends` (a pick name's field) when no `(` follows. The second dot
of the range `..` is read as the field access `.ends`. That is my reading: confirm it
before you repair.

**The rule (N-342): a dot that directly follows a dot is no field access** (a range
`..`, a struct's rest `..base`), and the guard does not count it. The repair is in the
guard. Nothing in `app/src/refresh.rs` changes: the local is not renamed and no space is
put in to get past the guard.

The guard loses nothing, and its own tests say so both ways:
- still an alarm, each a case beside those of
  `the_guard_catches_a_name_read_in_each_way_code_would_write_it`: `name.ends[0]`,
  `&list[..name.ends.len()]`, `0..name.ends.len()`, `&name.faces[..2]`;
- no alarm: `let first = &text[..ends.first().copied().unwrap_or(text.len())];`,
  `for i in 0..ends.len() { }`, `&list[.. ends.len()]`, `let n = faces.len(); &all[..faces.len()]`
  (adjust a case that is not valid for the guard's other rules, and say which).

## 2. A recorded line that a rule changed (since merge `aa32f8a7`, `finishtie1`)

`refresh::tests::approx1::table_enclosure_fillet` fails at
`app/src/refresh/tests/approx1.rs:180`. The record
`app/src/refresh/tests/approx1/cells.txt`, lines 81 and 82 ("enclosure fillet at 35.5",
routes Open and TypedNear), says the failed Fillet names "Extrude 1 edge
(Line 1 / Line 2)"; the build names "(Line 1 / Line 4)" on both routes, with the same
failure, size (140 x 40 x 70 mm) and volume (78463.417 mm3). `finishtie1` (decisions
N-324, N-332, N-337) changed on purpose which edge is named where several are equally too
wide: the rule is in `crates/engine/src/exact/finish_width.rs` (an edge that was picked,
by the order of the picks; else an edge a pick runs on to; else a piece of a picked
curve); before it, the body's order of edges decided.

- Do not copy the new line into the record because the build says it. **Show that it is
  right by the rule**: from the document of the case (`cases()` in `approx1.rs`), Fillet
  1's picks in their order; the edges that tie at the narrowest width (70 mm against the
  71 two fillets need); which of them the rule names, and by which clause.
- If the rule names Line 1 / Line 4: change those two lines of the record and nothing
  else in it.
- If the rule names Line 1 / Line 2, or the two routes could name different edges: stop,
  change nothing and tell me. That is a fault of the rule's, not of the record.
- Then read the records `app/src/refresh/tests/approx1/cells.txt` and
  `crates/model/tests/refgone/cells.txt` once for any other line that names an edge of a
  failed Fillet or Chamfer on a tie. None fails today (the app's whole crate was run on
  this tree this morning by a reviewer: 1,357 passed, these two failed). Say only whether
  you saw one that is right by luck. No more than that reading.

## Runs (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`)

- The guards that read the sources, with their count and seconds (this command becomes a
  rule for every branch that touches the app, so I want its cost):
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid -- refresh::tests::approx1` (the whole module;
  some minutes: start it as a task you can stop).
- Put-backs, each by a run: repair 1 out, `the_window_asks_the_engine_for_pick_meaning`
  fails with the line above and your no-alarm cases fail; the two old lines of the record
  back, `table_enclosure_fillet` fails as above.
- Not run, and said so in the hand-back: the app's whole crate (run on this tree today),
  the model's and the engine's crates, the demos, the volumes. Nothing they read changes.

Two commits, one for each repair. No changelog line.

Hand back in at most 250 words: the commits; for 1, the cause as you confirmed it and the
cases added; for 2, the picks, the tie, the clause, and what you read in the two records;
the runs with counts and seconds; the put-backs; what was not run; the tree clean and
nothing of yours running.

Your worktree builds against a copy of the platform under `.worktrees/mp` (the path the
manifests already point at from there). That is as intended (decision N-187): read-only,
not to be touched or updated.
