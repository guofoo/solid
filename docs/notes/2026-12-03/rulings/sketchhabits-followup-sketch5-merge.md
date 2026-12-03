Your "No" was the right answer, and the ruling is yes: the nine lines of the table of
volumes are accepted (decision N-094 in `docs/DECISIONS.md` on `main`, read it). A stored
sketch that meets what holds it to the document's tolerance is left exactly as stored
when it is read, the parts in the table are built from the points their files hold, and
the six "adjusted to meet its dimensions" notes go. I read your log: three exact bodies
change in the tenth significant digit, same faces and edges. Good cause-finding on the
channel's guide.

One merge round, then it lands:

1. `git merge main`. The Hole on a round face landed first and took **file version 38**:
   yours is **39**. `main` also has a helper that every test must take its temporary
   folder from (`TempPlace`, decision N-092; a guard test, `tests::temp_places`, fails
   otherwise) and a hang limit of 900 s. Build every target, tests included
   (`cargo test --release --offline --no-run`).
2. **The table, in a commit of its own that touches only `tools/gate/volumes.txt`**:
   rewrite it on the merged tree (`SOLID_VOLUMES_WRITE=1`, as `tools/gate/volumes.sh`
   says), and put the nine lines, old and new, in the commit message. If the merged tree
   gives any line beyond those nine (the Hole branch reads more faces as cylinders),
   stop and say which: I accept nine, not more.
3. **"v0.11 passed on rerun"**: say what failed the first time (the step, the words, the
   log), and whether it can happen again. A demo that passes on a rerun is a fault until
   it is explained (a wait that ran out at the old 300 s limit under tonight's load is an
   explanation; say if that is what it was).
4. One question to answer in the hand-back, no code unless it is a fault: with a stored
   sketch accepted up to 0.000001 mm off its dimensions, is every digit the window writes
   for a size, an area and a volume still true (decision N-088) for a sketch that this
   app wrote? State the largest residual an edit's solve can leave, as the code has it.
5. Then the checks of your last message again on the merged tree: `demos/v0.22.sh`,
   `demos/v0.25.sh`, `demos/v0.30.sh`, `demos/v0.33.sh` and `demos/v0.34.sh` three times
   each; every other `demos/*.sh` once; `cargo test --release --offline --no-fail-fast`;
   the model's tests with `SOLID_SKETCH_COMPARE=1`; `tools/gate/volumes.sh` (now "all as
   recorded").

The rules are those of the last message. Hand back as your last message, and in
`report-sketch5-merge.md` in your report folder, at most 200 words, leading with "Can
this be merged: Yes" or "No": the file version; the table commit's hash and that it holds
nine lines; what v0.11 was; the answer to 4; the totals.
