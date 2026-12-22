# `loftmatch1`: the merge with round 4 of `shellwalls1` comes before the review (message to its engineer, 2026-12-22, decisions N-635, N-650, N-660)

loftmatch1: your go-on is taken as written; before a reviewer reads the branch it takes in round 4 of `shellwalls1`, and that merge is yours.

It is now 2026-12-22; your hand-back was on 2026-12-20 at 19:44 and is saved as `docs/notes/2026-12-20/loftmatch1-round7-report2-opus.md` on `main`. Taken: the four wrong parts found and closed, your own regression repaired, the sampled route's "about 0 mm3" listed as still open, `main`'s two routes left as they are. The two breaches you reported are noted; the count read in a call of its own is the right form.

Your worktree is as you left it: `/Users/edwardtan/git/solid-new/.worktrees/new/agyB`, branch `loftmatch1`, head `4631c9ac`, clean.

## Why a merge first

Your branch holds `shellwalls1` at its round 2, through `ready5`. That branch is at round 4 now (`fc361e7e`, handed back, in review, not merged). A reviewer of your branch should read the tree that will merge, and your branch can only merge behind `shellwalls1`. It merges clean into `main` and meets `fc361e7e` in one place, `crates/engine/src/shell.rs`:

```
<<<<<<< loftmatch1
    let loft = flat_loft(solid, mesh, stop);
    if supported || loft == Some(true) {
=======
    if supported {
        // Far enough out, the doubles at the body's place are coarser than the wall: an L
        // 5e14 mm out with a 0.05 mm wall came back with 36 per cent of its area missing.
        if !direct::resolved(mesh, t) {
            return Err(BuildError::new(format!("The body could not be hollowed with {t} mm walls. Try a thinner wall.")));
        }
>>>>>>> fc361e7e
```

`crates/engine/src/mesh_engine.rs` and `crates/engine/src/shell/direct/mod.rs` merge by themselves.

## The other side

- **Round 3** (`1806f58e`). `direct::resolved(stock, t)` in `shell/direct/mod.rs`: the direct route refuses a wall under a hundred times `4ε (reach + diagonal)` of the stock, so that it builds nothing it cannot place. It also repaired the three Boxes of `mass_properties::about::walls::the_named_thin_shells_are_refused_or_right`, the test that is red on your head.
- **Round 4** (`fc361e7e`). A figure's doubt is counted where the body stands: `finish_spread::rounding_at(reach, size)`, charged through `Mesh::standing` (`digits.rs:276`) on the volume, area, size and centre of a body built from triangles, and through `FinishSpread::moved` for a body a Placed or a Mirror moves. The `shells` cache of `mesh_engine.rs` now carries a `FinishSpread` beside each directly built body. `digits.rs` reads a body's size from its double-precision box. The cells route got an allowance in `occupied()` for a place that is no multiple of the size.
- Its report is `docs/notes/2026-12-20/shellwalls1-round4-report-opus.md` on `main`.

## Asked

1. **The merge.** `git merge fc361e7e` into `loftmatch1`: a merge commit, no rebase.
2. **The conflict, resolved by measurement.** Does a flat-sided Loft far out need the refusal of `resolved`, or do your own checks (`walls_hold`, the stack's bound) hold it there? Run the away rows of your sweep at the places where `resolved` is false, both ways. Keep the form that leaves no row out of step and takes away no Loft that `main` builds right. Say which rows decided it.
3. **Your stack under round 4's law.** A Loft's Shell built by your route counts the place it stands at like any other directly built body. Show it on rows far out: the step written before and after the merge, against the hand figure. If your bodies pass through the `shells` cache, say what `FinishSpread` they carry and why.
4. **The files that merged by themselves.** Read `mesh_engine.rs` and `shell/direct/mod.rs` on the merged tree. Say where your code meets round 4's and what you checked there.
5. The sentence "Try a thinner wall." of the refusal above is your finding 6 again. Leave the words; they are queued as `shellsay1`.

## Runs

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a time. The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start a run of the app's tests only on a count of 0 or 1. Reviewers are running the app's tests on this machine: a refusal is waited out. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU.

- Owed on the merged head: the model's `loft_shells`, `loftcopies`, `shell_documents` and `shell_walls`; the engine's whole crate; the app's `mass_properties::` and `export::` modules and the seven source guards; `tools/gate/volumes.sh`.
- The Boxes test is expected green now. Say that it is, or what is red.
- Your sweep's rows again on the merged head: none out of step but `main`'s two routes.
- Each of your take-outs again on the merged head: red, restored, green.
- Not owed: the model's whole crate and the demos. They run on another machine.

## The hand-back

Your last message, as before. First anything you found. Then: how you resolved the conflict and the rows that decided it; item 3's rows; item 4; every run with its start from `date`, exit, counts and seconds; each take-out with its panic line; what you did not run; `git log --oneline 4631c9ac..HEAD`; `git status --short`; and that nothing of yours is still running.
