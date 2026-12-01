Your branch merged, and then failed my release gate once, so by our rule it is off `main`
again and back with you. Nothing is wrong with what you built; the combination has a race.

## What happened

I merged the kernel engineer's `v06fix` into `main` and then `v011` on top (one conflict, in
`app/src/combine.rs`: their `roots` sorted so that visible bodies refine first, your
`let mut job = ...`; I kept both). On that tree every script passed except `demos/v0.11.sh`:

    FAIL [typed offsets move every bore; Whole body and a failed copy undo cleanly]:
    the drilled hole must begin off centre

That is line 377: right after `expect_status "Created Hole 1"` the script reads the Hole's `X`
and `Y` fields and found them empty or zero. I ran the script again on the same binary and it
passed. So it is timing: with your change that a field is not editable until its value is
ready, and with the replacement worker now preparing a new Hole's coordinates, there is a
moment after "Created Hole 1" when `X` and `Y` are not there yet, and the script reads them
in that moment. On your branch alone the moment was too short to hit.

## Ruling

- **A script waits for what it reads.** Where a demo script reads `X`, `Y` or any field whose
  value arrives after the command's status (as the scripts already wait for the final measure
  line), it waits for the value to be there, with a bounded wait and a clear failure. Find
  every such read in every script in `demos/`, not only this one.
- **And look at the product side of the same moment**: is "Created Hole 1" shown before the
  hole's fields are usable? If so, say for how long on the bracket sample, and whether a
  person typing straight away is safe in that moment (the field must not accept typing it
  will drop, which was your ruling C). If the status can honestly come when the fields are
  ready, prefer that to a longer wait in the script.

## How to work

`main` is now at the merge of `v06fix` (commit `4076b60`), without your branch.
`git merge main` into `v011` (the `combine.rs` conflict is yours to resolve now: keep both, as
described above), fix as ruled, then prove it: `demos/v0.11.sh` twenty times in a row on the
release build, then every script in `demos/`, then the whole suite. Commit on `v011`. Same
environment rules as before.

Report (final message): can `v011` be merged, yes or no; the cause as you found it; what you
changed in scripts and in the product; the twenty runs; the suite and demo results. Do not
paste source.
