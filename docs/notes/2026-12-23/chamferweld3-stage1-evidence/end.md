
**Envelope.** `R.diff` adds the new weld's volume charge on a failed composite Chamfer check when the input is uncharged. It leaves the 1e−9 slack unchanged. `bore.tsv` gives all seven gaps both passes. All 70 trial readings held, all exact. At −45 nm the volume changes from about 7000 at step 1000 to 7020.8 at 0.1. At −30 and −10 nm it reads 7020.79 at 0.01.

`flare.tsv` compares the original 522 and 108 stress rows with the saved hand integrals. All fields emitted by the measurement matched between runs. The main grid kept 274 exact, 230 triangle and 18 refused, with one triangle volume outside doubt (`F-cyl--10-s4`), two existing exact volume misses and one exact area miss. All seven `chamfer_flare` tests passed. `traps.tsv` lists 48 new bodies, notch X at 8, 15 or 22, gaps of 10, 30, 45 or 80 nm and four slot starts. I subtracted the through-slot prism less its overlap with the wedge. 28 switched to exact, eight stayed exact, twelve stayed refused. All 36 exact bodies held volume, area and centre. No wrong exact admission found.

## 7. Recommendation

Take K alone to stage 2. It removes the quadratic term and the unequal-opening volume leak at source. It leaves local weld error, possible amplification within one connected shell and the separate full-inertia query to check. Retain law W and the comparison on separated Chamfers. B loses useful digits and C leaves crossing edits exposed. Keep the envelope change separate and verify the new charge belongs solely to the current cut before adopting it.

## Runs

`runs.tsv` and `commands` give starts from date, commands, exits, seconds and counts. Release, offline, four jobs and test threads. Times below are PST on 2026-12-23. Counts are passed/failed/ignored for completed binaries. Probe passes mean the table ran.

