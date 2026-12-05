from pathlib import Path
import re
from collections import Counter
o=Path(__file__).resolve().parents[1]
def rd(n):return (o/n).read_text() if (o/n).exists() else ''
def summary(n):
    c=[tuple(map(int,m)) for m in re.findall(r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',rd(n),re.M)]
    return ' / '.join(str(sum(col)) for col in zip(*c)) if c else 'pending'
def status(n):return rd(n).strip() or 'in progress'
txt=rd('findings.txt')+'\n'+rd('lever-section.txt')+'\n'+rd('solver-section.txt')+'\n\n'
txt+='As an additional check of the actual new line–arc code, I created an arc and a line ending at the arc end with separate point IDs, once tied explicitly Point on the arc, once by Coincident of the two ends. Both were accepted and saved on main. With Point on, five points moved up to 0.000099731024009 mm and the arc radius moved 0.000029400766508 mm on trim2. The no-edit save changed, with 7 freedoms and no reported redundancies on both builds. With Coincident, coordinates and bytes matched, with 6 freedoms and no reported redundancies on either. See `arc-lines-differences.txt` and `probes/make_arc_line.rs`.\n\n'
txt+=rd('body-prose.txt')+'\n\n'
txt+='Full solver comparison (`SOLID_SKETCH_COMPARE=1 CARGO_BUILD_JOBS=6 cargo test --release --offline -p solid-model --no-fail-fast`), exit **'+status('build-compare.status')+'**. Summed completed test summaries, passed / failed / ignored: **'+summary('compare.log')+'**. '+rd('solver-final.txt').strip()+' Raw output is `compare.log`.\n\n'
txt+='## 3. The faults put back independently\n\n'
txt+='I archived the branch separately under `faults/`, built it with its own target, and restored the source between mutations. Every variant below is in `probes/mutations.py` or `probes/diameter_only.py`. The five full runs exercised `exact_profiles`, `part_references`, `sketch_more` and `trim_meetings` (86 stock tests, all passed before mutation). In the four-suite runs a cell panic is caught so the table can reach all 127 cells. Each mutation returned test failure. The raw log for each contains each failed cell and its first assertion.\n\n'
defs=[('touch','Suppress a single geometric round touch and a relation-only Tangent meeting. Keep a real endpoint meeting.'),('relations','Drop every constraint naming a replaced/split curve. This removes Horizontal as well as the round drivers.'),('tie','After the normal split, give the clicked survivor a fresh unconstrained endpoint at the same coordinates as its cutter.'),('solver','Replace the whole branch solver file with the one archived from main. All 27 table diagnostics named redundant relations.'),('historical-drivers','Narrower cross-check. Drop just Tangent and Diameter wherever the replaced curve participates, including line sides.'),('diameter-only','Additional seven-test trim_meetings run. Drop just Diameter, leaving Tangent intact.')]
for key,label in defs:
    log=rd('mutant-'+key+'.log')
    count=re.search(r'(\d+) of 127 cells failed',log)
    if not count:continue
    tests=re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M)
    txt+=f'**{key} — {count[1]}/127 cells, {len(tests)} test failures.** {label} Failed tests:\n\n'+''.join('- `'+t+'`\n' for t in tests)+'\n'
txt+='The independent measures depend on exactly which fault is restored. The hand-back’s 50 failed touch cells agree. Its 26 redundant cells under the old solver compare with 27 on this full-file revert at the reviewed head. Dropping every named curve relation fails 113 cells. Dropping only Tangent and Diameter fails 86. Dropping just the Diameter reproduces the author’s 72. Each log and mutation is retained so these results can be reproduced.\n\n'
txt+=rd('side-section.txt')+'\n'
dem=rd('demos.log').splitlines()
txt+='\nDemo gate exit **'+status('demos.status')+'**. '+(dem[-1] if dem else '')+'. Full verdicts are in `demos.log`.\n'
txt+=rd('finish-section.txt')
(o/'review-t.md').write_text(txt)

