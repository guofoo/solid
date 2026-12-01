`v06fix` is merged and tagged as v0.6.2: thirteen demo scripts and 808 tests pass on `main`.
Thank you, and thank you for saying "No" over finding 2: the STL writer's engineer has since
fixed it (the two cubes are refused as too far from the origin, and export with their gap
when centred); that commit is on `main` after the tag.

Now back to **v0.14 "Names"**, where I stopped you. The brief stands as I wrote it (the ten
rulings in my message that began "v0.6 is merged and tagged"). What has changed around it:

- **`main` is at v0.6.2 plus one commit.** In this worktree you are on `v014`, at your
  work-in-progress commit. `git merge main` into it first.
- **The swap from preview to exact was reworked** by the view engineer (you merged it into
  `v06fix`): `app/src/replacement.rs` prepares the replacement off the UI thread and finds
  the picks again there; a pick that cannot be found is reported; a command's reply is
  matched by its target and recipe; nothing is replaced under a held button. Names belong in
  that mechanism, not beside it: where a pick has a name, finding it again on the new body is
  by name.
- **Your own v0.6.2 work changes the ground under names**, as you wrote: a result that fails
  the acceptance checks or times out leaves a mesh-only body, the repaired pole changes
  triangle layout, transformed planes now report their normals, a retired worker loses its
  cache. The stored point stays necessary in all of those; ruling 7's fallback covers them.
- **The file version.** The patterns engineer's branch, which lands on `main` as v0.6.3 while
  you work, writes version 11 (a suppressed Cut or Union, a failed pattern's last good row)
  and version 12 (the kept corners of a rounded sketch corner, patterns of patterned
  features), each only for documents that need it. Names take the next number after
  whatever `main` holds when you merge at the end, and follow the same habit: a document
  without names writes the version it would have written before.
- **That branch also touches your area**: `Solid::Holes` and how a hole's entry face is
  found (`Mesh::hole_entry`, `Mesh::face_triangles`), `Solid::Invalid`, feature-mode patterns
  of patterns, and the properties panel showing "Building <command>" while a command is in
  flight. When it is on `main`, merge `main` again and resolve; the branch you hand back
  contains `main` as it then stands.

Everything else as in the brief: one ruling at a time, the test first; thin first (a kind
that fights you for more than about half an hour stays a point and is listed); look at the
result on the real window; the release build, the whole suite and every script in `demos/`
before you hand back; the v0.14 entry at the top of `CHANGELOG.md` and the paragraph
`docs/ARCHITECTURE.md` needs; `README.md`, `docs/ROADMAP.md`, `docs/DECISIONS.md` and
`docs/notes/` are mine; commit as you go on `v014`; the same environment rules.

Report as the brief says (final message, also written to DIR/report-v014.md), leading with:
can `v014` be merged and tagged as v0.14, yes or no.
