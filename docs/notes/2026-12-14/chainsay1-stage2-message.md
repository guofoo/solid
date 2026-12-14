# chainsay1, stage 2: the repair (to the engineer of stage 1), 2026-12-14

Your measurement settles the first question: the part is right, every edge the finish
took is reached by the rule, and the fault is that nothing says so until the row is
selected again after the build. Decision N-339 in
`/Users/edwardtan/git/solid-new/docs/DECISIONS.md` is the ruling; your report is kept as
`docs/notes/2026-12-14/chainsay1-stage1-handback-opus.md`. Same branch (`chainsay1`),
same worktree, same rules. Now you build and commit.

## The laws

1. **Before the build, the picks' line says what the build will finish.** Wherever words
   about a finish's picks are on the window before its build (the tool opened and edges
   clicked; the Edges panel of a feature that exists, as picks are added and taken away;
   Use Pick), and the run is more than the picks, the line says both: what was picked,
   and that the Fillet or Chamfer runs on from it round the edges tangent to it, with the
   edges and the length in all (the lug: 1 edge picked, 8 mm; 7 edges, 141.1 mm in all).
   Where the run is the picks alone (the box) the line is as it is today. A selection
   that is not a finish's ("Selected: ...") is as it is today.
2. **A finish made at once says it in its receipt.** An edge selected first and the tool
   pressed makes the feature with no moment before: the bar's receipt ("Created Fillet
   2") then says the run where it is more than the picks. The same for Return in the
   tool, so that the receipt is one sentence whichever way the feature was made.
3. **One source.** The count before and the count the built row says come from one
   function wherever both exist, reading `Mesh::tangent_run` on the body the finish is
   made on; the sentence before and the sentence after share their words. The build's
   own count (`finish_runs`) stays what it is and is compared with it by the table: **if
   on any part of the table they differ, stop and tell me with the part** (the branch of
   three tangent edges you did not build is in the table if such a part can be made;
   say if it cannot).
4. **No figure that may be wrong.** A body of triangles has no runs: the line says the
   picks alone, as the finish on it takes the picks alone. Where the body in hand is not
   the body the finish will be made on, no run is said.
5. **When the build's answer arrives, the panel says it without another pick** (your new
   finding: the row's line showed the run only after the row was selected again).
6. The window's thread does not wait: the read stays the lookup it is.

Not in this stage, and listed in the changelog's "Still open" for the piece: the edges
of the run are not lit before Return, only the picks; a feature put in earlier in the
tree can make a later Fillet or Chamfer run further when the part is built again, and
nothing says so (your Roll Forward case: Fillet 1 from 1 edge to 5, 17352.74): give that
one its figures in the line.

## The table (the done-test)

Generated from the two lists that define the class: **the routes** by which a finish
gets its picks (yours: tool then click; selected then the tool; Edges add; Edges take
away; Use Pick; the part's row or Select All, which says "every edge" and no figure) by
**the parts** of your stage-1 table, built in the test from real documents (the lug, the
link, the box, the plate with r8 corners, the slot, the run cut by a notch, the body of
triangles), by Fillet and Chamfer. Each cell asserts, on what the window says and on what
was built: the line before (edges and length against figures written by hand: 7 and
141.115 = 16 + 6.283 + 56 + 62.832; 4 and 215.4; 8 and 226.3; ...); the receipt; the
row's line after the answer with no pick between; that the count before is the count
after and is `finish_runs`'; the volume built against the hand figure where you have one
(17344.726).

Then the put-backs, each alone, failing on content: the run out of the line before (the
cells read "1 edge, 8 mm" for 7 edges); the receipt's run out; law 5's refresh out.

## Where others are working

`app/src/refresh.rs`'s fit of the bar (`fit_bar`, `cap_status`) was repaired last night
and is not yours to change: a longer line goes through it as any status does, and
`refresh::tests::bar_fit` must stay green. `editwait1` (in review) touches the sketch
editor (`edit_gate.rs`, `combine.rs`, `dimensions.rs`, `sketch_ui.rs`, `fields.rs`):
keep out of those. Nothing under `vendor/`.

## Runs on the final head (serial, release, offline, four threads)

The new table; the app's `edge_edit` and `parts` tests and `refresh::tests::bar_fit`; the
model's `fillet_runs_on` and `refgone`; then, because you add tests to the app's crate,
**the app's whole crate once** (`cargo test --release --offline -p solid --no-fail-fast`;
about an hour and a half; start it as a task you can stop, never detached); 
`tools/gate/volumes.sh`; `tools/gate/demos.sh` for the demos that make a Fillet or a
Chamfer and `demos/v0.34.sh`. A demo or a test that asserted the old line is changed to
the new one only where the new one is right by these laws; say each.

## The changelog

A short piece at the top, under the untagged version (I place it at the merge): what a
person now sees before Return and in the receipt, with the lug's figures; the two "Still
open" lines above.

## The hand-back

Your final message, at most 450 words: the commits; each law as built, in the code's own
terms; the sentence, word for word, in each route; the table's size and what failed
before; the put-backs with counts; whether `tangent_run` and `finish_runs` ever differed;
the runs with counts and seconds; what you did not run; the tree clean and nothing of
yours running.
