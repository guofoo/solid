# `exactdoubt1`, stage 3b: the message to its engineer (2026-12-20, decision N-656)

Stage 3b of exactdoubt1, minutes of analysis and no build: score one more distance on the rows you already have.

Your stage 3 is accepted and ruled on (decision N-656): the law is the place term with the kernel's sum at nought. Nothing under `vendor/` changes, and your three commits of stage 2 stay on the branch as a record and are not merged.

## The distance I mean to use

The triangles' route already prices this, in `crates/engine/src/shell/direct/mod.rs`:

```rust
fn rounding(body: &TriMesh) -> f64 {
    ...
    4. * f64::EPSILON * (reach + bounds.size().length())
}
```

`reach` is the largest absolute coordinate of the body's box and `size` its diagonal. `placement` multiplies that distance by the body's area for the volume. An exact body would get the same: that distance, from its double-precision box, times its whole area. It is four to eight of your spacings plus a share for the size, where your least factor was 1.83. A least factor found on these families is not a bound, and one law should have one function. What I do not know is its price.

## Asked

1. **The score table for that distance** (body-wide, the sum at nought) beside your B (0, 2): covered, left and newly out, raw and written; the digits lost and gained; by group.
2. **Who pays.** The near rows by the body's largest size: up to 1 m, up to 10 m, up to 100 m, above. For each class, how many previously right readings lose a digit, and the smallest body that loses one, with its old and new numeral. The same for B (0, 2).
3. **The margin.** The worst row's share of its allowance under this distance.
4. **What moves.** The 39 gate volumes as written, the pinned numerals, the five records and the four plates of `crossing_bores.rs`, under this distance.
5. **The centre**, as it would be stated, and the count of centres written under 0.0005 mm.
6. **The form.** Does anything in your rows say this distance is wrong in form and not only in size: the size term on a large body at the origin, or a thin plate where the spacing along the face's normal is what counts?

No change in the tree, as in stage 3. There is no stop on what you find.

## The hand-back

`report3b.md` in your folder, and your last message the same text: the answers, the tables named, the runs with their starts from `date`, exits and seconds, `git status --short`, and that nothing of yours is still running.
