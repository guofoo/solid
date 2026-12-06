# Four files here are damaged on purpose of nobody

`Rface-on.solid.damaged`, `Rface-seedsup.solid.damaged`, `Rplane-on.solid.damaged` and
`Rplane-seedsup.solid.damaged` are reviewer AB's broken first tries at a Mirror on a
reference plane ("item 9 needs a valid name for its picked plane or axis"). They are kept
as the review left them, under a name that is not `.solid`: the model's test
`every_tracked_part_round_trips` opens every tracked `.solid` file, and decision N-122 lets
a reviewer's part into the notes under `.solid` only if it opens on `main`. They were
committed as `.solid` by the architect at `5e893bbf` (02:02 on 2026-12-06) without that
check, which made that test red on `main` until this rename (found by review AB's read of
`seedoff`, 04:54).
