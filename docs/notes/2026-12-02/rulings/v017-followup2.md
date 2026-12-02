I stopped your merge round on purpose, and I have to correct what I told you. While you were
merging, v0.15 "On the face" was handed back, already combined with v0.19, and it is on
`main` now (commit `7717bba`). It took **file version 16** for a sketch attached to a face.
So the order of landing is: 15 for v0.19, 16 for v0.15, and **yours is 17**, as you first
had it. I told you 16 a few minutes ago; that was wrong the moment v0.15 landed first. Your
two merge commits are fine as a base: go on from them.

## Do this

1. `git merge main` again. New on `main` since your last merge is v0.15. It lives where you
   live, so expect conflicts with substance:
   - `crates/model/src/document.rs`, a new `document/attachment.rs`, `document/sketch.rs`,
     `document/finish.rs`: a sketch can carry a reference to a named face of a support body,
     with a guard against cycles; recipe traversal and the splicing of an Extrude at its
     support changed.
   - `crates/model/src/file.rs`, `file/sketch.rs`, `file/names.rs`: version 16 and the
     sketch's attachment in the file.
   - `app/src/features.rs` (Extrude on a face sketch adds to its support body; Separate
     body), `app/src/sketch_ui.rs`, `app/src/sections.rs`, `app/src/combine.rs`,
     `app/src/main.rs`, a new `app/src/finish/face_sketch.rs`.
   - `demos/v0.4.sh`: the Finish Sketch status now reads "Extrude adds to the support body.
     Choose Separate body for a new part". Keep that together with your own change to the
     script.
2. **Both must hold together:** a sketch attached to a face whose outline is opened and
   closed again; an attached sketch with two outlines; a document with an edge pattern, an
   attached sketch and your outline data, which writes 17 and reads back whole. Version 16
   files and version 15 files open. Add these as tests: they are the neighbours of both
   versions.
3. Then, on a release build of the merged branch: `demos/v0.17.sh` five times in a row,
   every other `demos/*.sh` once (sixteen now, with `v0.15.sh` and `v0.19.sh`), and
   `cargo test --release --offline --no-fail-fast`. `CARGO_BUILD_JOBS=4`.
4. Commit on `v017`. Hand back **leading with "Can this be merged: Yes" or "No"**, then what
   conflicted and how you resolved each, and the numbers.

Nothing new in this round. The environment rules are the ones you were given.
