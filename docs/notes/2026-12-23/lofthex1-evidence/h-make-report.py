import os,pathlib,csv
p=pathlib.Path(os.environ['P'])
s=(p/'h-draft.md').read_text()
s=s.replace('The repair restores','The cutter now reuses the bevel tool’s triple-plane intersections and closure check, with the existing cutter tolerance. Kept supports move inward by the wall, and opening supports stay put. The repair restores')
s=s.replace('The comparison `h-parts.diff` is empty.', '''The comparison `h-parts.diff` is empty. I scanned the repaired engine at `c84f2bf88`. Only a model test changed afterward.

One old control went red at `shell_documents/cover.rs:488:18`, “expected the Loft difference to leave open walls”. Four rectangular Lofts now open. Before moving the expectation I checked both integrals and a ray through the picked point. The ray hit only the bottom wall. The short arm still has to refuse. See `h-cover.tsv`.

| Scale | Wall mm | Written V / plane V | Written A / plane A |
|---|---:|---:|---:|
| 1 | 1.1 | 2952.234 / 2952.234127 | 5466.837 / 5466.836706 |
| 1 | 1.6 | 4134.971 / 4134.970960 | 5312.508 / 5312.507992 |
| 2 | 2.2 | 23617.873 / 23617.873012 | 21867.347 / 21867.346825 |
| 2 | 3.2 | 33079.768 / 33079.767681 | 21250.032 / 21250.031966 |

All four use triangles at step 0.001. The take-out failed at `shell_documents/cover.rs:505:18` with “The shell walls do not close. Change the thickness or choose another opening.” Restored, all 30 document tests passed.''')
s+='''
## Runs

Starts are PST on 2026-12-23 from `date`. Elapsed seconds include compilation. All Cargo runs were foreground, release and offline, with four jobs and four test threads. Timed tables ran serially with process CPU measured around the build. Probes had CPU limits and exact requests used 120 s. Commands are in `h-runs.tsv` with logs under the corresponding `h-` names.

| Start | Run | Exit | Result | Seconds |
|---|---|---:|---|---:|
'''
notes='''2 failed as expected
19 passed across six model binaries
185 engine units passed
58 guards passed
72 samples
1,527 entries
21 rows, CPU limit
10 pilot rows
1,428 pilot rows, CPU limit
650 rows, far sketch rejected
5,938 rows
6,082 rows
2 raw misses
2 corrected
5 passed
12 filled spans
1 passed
0 ran, misplaced Cargo filter
1 failed as expected
5 passed
2 failed as expected
6,096 rows including far
5 passed
72 samples
1,527 entries
14 baseline rows
55 passed, 1 stale refusal failed
13 passed
17 passed
39 compared
58 passed
4 rectangular rows
1 failed as expected
81 passed
58 passed
13 passed
39 compared
17 passed'''.splitlines()
rows=list(csv.reader((p/'h-runs.tsv').open(),delimiter='\t'))
for (name,ts,rc,seconds,_,cmd),desc in zip(rows,notes):
 s+=f'| {ts.split()[1]} | `{name[2:]}` | {rc} | {desc} | {seconds} |\n'
s+='''
I discarded the pilot placement results because adding Shell transferred the placement to the modifier. The final table places the stock under Shell and transforms both pick components. The far probe uses displaced sketch frames after the model rejected 100 km local sketch coordinates. A transient Git index lock interrupted restoration after `oldextra`. Once the concurrent status check ended I restored the files and verified an empty diff before testing.

The final model counts were `chamfer_runs` 19, `shell_corners` 7, `shell_documents` 30, `shell_flush` 2, `shell_loft` 5, `shell_mitres` 5, `shell_walls` 3, `topo_far` 1 and `topo_sections` 9. Engine counts were `--lib shell::` 13, `shell_far` 2 and `shell_flat` 15. The volume gate compared 39 bodies and skipped none.

## Files and hand-back

- `mitretopo2` changed `crates/model/tests/shell_flush/{cases,main}.rs` beyond the merge.
- `lofthex1` changed `crates/engine/src/{shell,topology}.rs`, `crates/engine/src/shell/mitres.rs`, `crates/engine/src/shell/direct/{convex,mod}.rs`, `crates/model/tests/shell_documents/cover.rs` and `crates/model/tests/shell_loft/{main,controls,planes}.rs`.
- The seven source guards were `seam`, `clocks`, `temp_places`, `sources`, `new_features`, `window` and `demo_lines`. No engine test file changed.

I did not run the app, demos or whole crates outside the brief. No vendor changes, Loft rematching or far repair. The 143 missing baseline rows are listed above.

`lofthex1` is at `8f3f5db8355e99bbb7792498ffb2e63d022b75b1`. `git status --short` returned no output. Nothing of mine is still running.
'''
(p/'h-ready.md').write_text(s)
print(len(rows),len(notes))
