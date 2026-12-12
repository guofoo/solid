# The architect's read of `port1`'s facade commit (decision N-085), 2026-12-11, 15:42

Read in person: `9e9883ea` "Facade on the platform of 2026-12-10 (makepad 57c69fb07)",
`vendor/csg_brep_model` only (`src/engine.rs` +130, `src/names.rs` +3, `src/profile.rs`
+11, `tests/corpus.rs` three lines, `tests/unmade_refused.rs` new, 130 lines). Nothing
under `vendor/csg_brep`. Also read: `3b678ffe` (the lock) and `2528fb2a` (the engine).

**Result: no change asked.** Not yet done, and owed before the merge: the kernel's and the
facade's tests run on the branch, and the table of volumes on `main` and on the branch
(the engineer's long runs, started 15:40).

What was held against what:

- **The whole of the platform's change to the public types** (`csg_graph` `lib.rs` and
  `edges.rs`, `csg_cad` `sketch.rs`, `15cf31c3a..57c69fb07`;
  `platform-csg-types-15cf31c3a-57c69fb07.diff`): `Seg::Cubic`, `EdgeFilter.seam`,
  `Role::Operand`, `LoftSection.frame` (`LoftFrame`), `FilletMode` with
  `BrepOp::Fillet`'s `mode` and `tension`, `BrepOp::BevelVertex` (`VertexSel`), and
  types the facade does not read (`FeatureRef`, `DurableFaceRef`, `RigidFaceFrame`,
  `FaceResolve`, `StepSchema`, `StepExportPart`; the trait's new `export_step` has the
  platform's own default, "not supported by this B-rep engine"). Each of the first six is
  refused in words or given its as-before meaning; none is left to a wildcard.
- **Before an edge is picked:** `refuse_unmade` stands before `first()` and
  `select_edges` in the build's Fillet arm and before `select_edges` in the names' arm;
  the seam refusal is the first statement of `select_edges`, whose loop is the only
  caller of `matches_filter`. The tests use a selection that picks nothing and assert
  that the words are the refusal's and not "no edge matches".
- **One reader of segments:** `path_pieces` (`profile.rs`) is the only place a `Seg` is
  read; the cubic is refused in the main match and where a corner waits for the segment
  after it.
- **No wildcard left on the operation:** five matches on `BrepOp` that ended in `_` now
  list the operations, so the next new one does not compile.
- **The as-before path:** `FilletMode::Round` with no tension returns `Ok` and the old
  arm runs unchanged; the new test's hand figure (a 10 mm cube, four upright edges at
  1 mm: 1000 - 4(1 - pi/4)10 = 991.416) is right. A round fillet with a tension is
  refused, which is stricter than the platform (it ignores a tension there) and is what
  N-187 rules.
- **Beyond the brief, and right:** a loft section on a 3D frame of its own is refused (it
  would otherwise be built at `at`).

Carried to the hand-back: the lock commit's message says `makepad-platform` where the
change is in `makepad-hal` (history is not rewritten); the engine's `exact_report`
fills the solver report's new fields by rule or leaves them empty, on the claim that
nothing reads them: to be shown by a search, and held against what the platform's own
path fills. The engine's commit goes to the reviewer of the other kind with the rest.
