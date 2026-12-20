# chamferabout1, round 3: review CP's one finding (message to the same engineer), 2026-12-19 (decision N-585)

Review CP read your branch (`6df5f7f8`) on its trial with `main`: 97
hidden windows, your take-out again (red, 568 faults), 1,398 documents
on bent Sweeps, 11 of `main`'s files saved again byte for byte, six
Shells and ten tracked parts identical, every owed run green. Law A1
holds everywhere it looked but one place. The report:
`review-cp-chamferabout1-report.md` (the header says where).

## The finding

A plain 20 mm box, Chamfer 0.00001 on one edge (the same with Fillet
0.00001, at 0.000001, and on a three-section loft). `main` shows the
right body from triangles, "about 8000 mm3", and the picked point is
where it should be: 0.000007 from the surface for the Chamfer
(s·sin 45°), 0.000004 for the Fillet (s(√2 − 1)). Your head fails the
row: "The 0.00001 mm chamfer did not change one of the selected
edges." The edge was changed by exactly what was asked, so the row is
a right one refused and the sentence is untrue.

The cause, as the reviewer read it and I did:
`crates/engine/src/finish.rs:438`, in `chain_still_on_mesh`,

    let thresh = (0.05 * expected).clamp(1e-5, 1e-2);

The floor of 1e-5 is more than the whole set-back once
s·sin(half) or s(1/cos(half) − 1) is under 1e-5: at a right angle a
Chamfer under 0.0000141 mm, a Fillet under 0.0000241 mm.

## The law (N-511, as everywhere on this branch)

The check refuses only on a measure. "Did not change" is said only
when the triangles are nearer the picked edge than a changed body
could be: **the threshold is less than the set-back expected at that
sample, at every size.** Where the set-back is too small for the
triangles to tell a changed edge from an unchanged one, the check does
not refuse, and the row is shown as `main` shows it.

## Measure first, then repair

1. **The table, before any change,** on `main`'s engine and on your
   head, from lists (so that a new size or tool gets its cells):
   sizes 1e-7, 1e-6, 1e-5, 2e-5, 5e-5, 1e-4, 1e-3; Fillet and Chamfer;
   bends of 60°, 90° and 120° (prisms) and one edge of a three-section
   loft. For each cell: the distance from the picked edge's midpoint
   to the result against the hand set-back; closed or not; what each
   build shows or says. And the other side of the floor: on edges
   `main` leaves unchanged (the reviewer found 296 such Fillets on
   bent Sweeps at 0.01 and 0.05; your own table has them too), how far
   the unchanged triangles are from the chain, largest and typical.
   That is the noise the floor was there for.
2. **The repair,** in `chain_still_on_mesh` and nowhere else: a
   threshold that is under the expected set-back at every size and
   over the measured noise where there is room for both; where there
   is not, no refusal. Say in the report which sizes those are.
3. **The table again on the new head.** It must show: no cell right on
   `main` refused; every cell where `main`'s triangles are unchanged
   still fails with "did not change"; your 252-cell table as it was.
   If a cell cannot be both, report it and what you chose; do not stop
   on it.
4. **The test.** The tiny sizes go into your generated table
   (`crates/engine/tests/chamferabout1.rs`), asserting on the built
   body against the hand set-back. With the floor put back the new
   rows are red: the panic lines in the hand-back.
5. **The changelog,** three places in your entry:
   - "about 7972.6 mm3" is the engine's figure, not what a person saw:
     `main`'s window shows "about 8000 mm3". Write what the window
     showed.
   - "changes every picked edge" must be true of the head you hand
     back.
   - the still-open line that speaks of "a 20 mm cylinder" means a
     radius of 20 (the window shows 40 wide): say "a cylinder of
     radius 20 mm".

Not asked: any change to the two sentences, to check (A)'s closed test
or to the bounds check.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a
time, in the foreground: the engine's whole crate; the app's
`finish::` tests; the seven guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
`tools/gate/volumes.sh`. **Not the model's whole crate this round:**
four such runs at once overloaded the machine today, and the batch's
whole run has it. In its place, report the smallest Fillet or Chamfer
size in any tracked part, demo fixture or test document of the model's
and the engine's crates (a list from the files, with the count under
0.001 mm), and run the model's test binaries that hold a finish under
0.001 mm, if there are any.

## Rules

As before: your worktree only, commits on `chamferabout1`, nothing
under `vendor/`, `app/`, `docs/`, `tools/` or `demos/`. No window is
needed; if you start the app, only hidden (`MAKEPAD_HIDE_WINDOWS=1`,
`--remote`, a file path, private `SOLID_DATA_DIR` and
`SOLID_LOCK_DIR`), ended with the remote client's `quit`, never
`kill` or `pkill`, never under `timeout`; `solid --help`, `solid`
alone or an unknown flag opens a real window on the owner's screen.
`patch` in this shell fetches from the network: `git apply` or
`/usr/bin/patch`. Nothing is pushed.

## Hand back

`report3.md` in your folder and as your last message: the table
before and after with its counts; the noise you measured; the form of
the threshold and why; the take-out with panic lines; the smallest
sizes in the tracked files; the commits with their files;
`git diff --stat 6df5f7f8 HEAD`; the runs with exit, passed, failed,
ignored, seconds; times from `date`; every probe not run.
