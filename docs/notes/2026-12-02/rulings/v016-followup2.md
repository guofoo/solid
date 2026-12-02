Thank you for the "No" and for both reasons. Here is what I rule on each, and one more thing
from a by-hand session that is yours.

## 1. The slot between a repeat and its seed

Accepted as it is. Refusing with words is right: a pattern that silently switched to a newly
inserted hole would be the worse fault. It is not a blocker for this version. Keep the
refusal, make sure its words say what a person can do instead (insert before the seed or
after the pattern), and list it under the changelog's known problems. Independent stock and
seed references are a later piece of work; say in two lines what it would take.

## 2. The merge

Three versions and a round of repairs landed while you worked. `main` is at `c2fb78a`:
`git merge main` in your worktree and resolve. What is there, and what each means for you:

- **v0.15 "On the face"** (tagged). A sketch on a face keeps its face's name and a reference
  to its support body (`crates/model/src/document/attachment.rs`); it follows that face.
  Extrude and Extrude Cut on such a sketch act on the support body with no Shift-click, and
  the new Union or Cut "wraps the displayed stock in its existing tree slot"
  (`app/src/features.rs`, `app/src/finish/face_sketch.rs`). **There must be one way to wrap
  a body in its slot, not two:** your `wrap_body` and their splice become one mechanism, and
  the attachment's cycle check and follower updates stay around it. A sketch made while
  rolled back attaches to a face of the body shown, and after Roll Forward it is still on
  that face.
- **v0.17 "Outlines"** (merged, at the gate). A sketch's outlines are found from its curves;
  one side can be deleted, and then the Extrude on it fails with "no closed outline" while
  the last good body stays in view. Reconcile that with your rule: a failed base feature has
  no body below to pass on, so what is above it waits, and the last good picture is what the
  window shows. File version 17 exists; you have no file change, keep it so.
- **v0.19 "Everyday"** (tagged). The model view has no perspective by default (click places
  in `demos/v0.1.sh`, `v0.1.1-checks.sh`, `v0.4.sh`, `v0.12.sh`, `v0.14.sh` were worked out
  again: your `demos/v0.16.sh` needs the same). Every numeric field goes through
  `app/src/field_number.rs`. A linear pattern can run along a named edge, resolved on the
  seed's stock (`crates/engine/src/repeat.rs`, `crates/model/src/document/patterns.rs`):
  keep that resolution on the stock your history evaluation hands it. A warning for a file
  open elsewhere (`app/src/disk.rs`).
- **repairs1.** The engine worker publishes only the current job; two slow tests were
  rewritten. Not in your files.

The neighbours to test after the merge: a failed feature under an attached sketch's boss; a
boss added while rolled back, then Roll Forward, then the plate made thinner; an edge
pattern above a failed feature; a sketch opened (one side deleted) under a part that has a
hole and a fillet, with and without rollback.

## 3. From a by-hand session: Delete does not say what it removed when it breaks something

A designer built a pipe flange on v0.19 and clicked the hub's side, then Delete. The hub
went, the bore drilled from its top lost its face, and the status read only "Hole 1 failed.
5 features wait for it". What was removed showed only in Undo's name. Compare the clean
case, which is right: "Removed Fillet 1. Chamfer 1 stays in the part".

What must happen: the answer to the command a person has just given comes first in the
status, and what followed from it comes after, never instead: "Removed Union 1 with its tool
Extrude 2. Hole 1 lost its face and failed; the rest is built without it." With your version
"the rest is built" is now true. The same order for every command whose result breaks
something above it. One commit, with tests for Delete on a face, Delete on a row, and a
suppress that breaks a feature above.

## Then

On a release build of the merged branch: `demos/v0.16.sh` five times in a row, every other
`demos/*.sh` once (seventeen now), `cargo test --release --offline --no-fail-fast`.
`CARGO_BUILD_JOBS=4`. Changelog entry at the top in landing order. Hand back **leading with
"Can this be merged: Yes" or "No"**, then what conflicted and how each was resolved, the
numbers, and the known problems.

The environment rules are the ones you were given. Commit on `v016` only.
