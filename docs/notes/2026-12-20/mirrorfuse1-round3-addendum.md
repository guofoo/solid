# mirrorfuse1, round 3: an addendum to the round's message, 2026-12-20 (decision N-596)

The round's message (`docs/notes/2026-12-19/mirrorfuse1-round3-message.md`,
decision N-592) stands as written. Two things have changed under it.

## First: the batch in, before anything else

Your `mirrorframe1` is in the second batch (`ready2`: `main` with
`mirrorframe1`, `entryomit1` and `chamfersize1`, integrated by another
engineer; it goes to `main` on a green whole run). `mirrorfuse1` is
stacked on it and no longer merges with `main`: `repeattoggle1` came
into `main` on the 19th at 23:17 with the first batch, and its commit
`076f1078` ("resolve original picks against marked_repeats and
merged_originals", N-472 R(b), R(c), R(d)) changed the function you
changed. **Merge the head of `ready2` named in the header** (not
`main`: the batch already holds `main`'s side of
`crates/engine/src/repeat.rs` with yours, both kept). `git merge-tree`
of that head with `81a1dbb8` conflicts in two files:

- **`crates/engine/src/exact/names.rs`**, three places, all one
  thing. The other side: `common_surface(&self, names, merged:
  Option<&mut HashSet<(SurfaceName, u64)>>)` puts `(base, owner)` into
  the set at every collapse; `record_face_origins(&mut self, ..)`
  takes `self.merged_originals`, calls `collect_face_origins(entities,
  Some(&mut merged))` and puts it back; `face_origins` calls
  `collect_face_origins(entities, None)`. The set is read in
  `crates/engine/src/edge_match.rs` (`merged_originals.contains(&(base,
  repeat))`) to resolve an original's pick on a face its repeat's
  copies were merged into, and `exact/parallel.rs` adds to it too.
  Yours: `common_surface(&self, names, reduced: &mut
  HashMap<SurfaceName, SurfaceName>)` and `face_origins_with_copies(
  entities, record)`, which reports each copy's name with the common
  name it was reduced to.
- **`crates/engine/src/exact.rs`**, one place: the other side calls
  `origins.record_face_origins(&faces)`; you call
  `origins.face_origins_with_copies(&faces, |id, copy, common| ..)` and
  fill `joined`.

**Both are kept:** one walk of the collapses that fills the other
side's set and reports your copies, so that `edge_match` resolves as
it does on the batch and `joined_faces` is what it is on your head.
The other side's tests stay as they are and are run (the engine's
whole crate has them).

## Second: what nobody has read

Review CS read your branch on a trial with the `main` of the 19th at
21:11 (`34fa50b5`), which did not have `repeattoggle1`. Where a pick
is resolved through `merged_originals` **and** the face is one your
joined faces know, nothing has been measured. After the merge and
before the round's own work: a table of those states (an original's
pick, a copy's marked pick and an unmarked pick on a face joined
across a Linear, a Circular and a Mirror, with the repeat's Hole kinds
of the round's message), each built on the batch's head and on yours,
exact where both build, the differences listed and explained. It goes
into the round's lists; a difference that is a wrong place with no
word is a finding of this round and is repaired in it under the
round's law (a pick found through a joined face is placed only by its
copy's frame and own extent, or fails as on `main` in `main`'s words).

## Otherwise as the message says

Its law, its tables through documents, its take-outs, its runs in
its order and its hand-back. Add to the hand-back the merge commit with each of the four
places as a diff, and the table above. A branch that moves a body's
raw figure searches the whole repository for it, `app/` and `demos/`
included (N-595): say what you searched and found.
