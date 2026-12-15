from pathlib import Path
import re
s=Path(__file__).resolve().parent
times=(s/'times').read_text().splitlines()
print('## Commands and results\n')
print('I exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 MAKEPAD_HIDE_WINDOWS=1`. Wall seconds come from `date` in `time-run` and `times`. Counts are per invocation, excluding tests filtered out. The take-outs count failed Rust tests here and failed cells separately. A dash means the command has no such count.\n')
print('| Run | Command | Passed | Failed | Ignored | Seconds |\n|---|---|---:|---:|---:|---:|')
for name in 'build whole gate-tests sizes viewport guards volumes demos main-build probe probe-out door dropped dialog held-inner held-entry held replay count count-view order current-build'.split():
 entry=[x.split(' 2026 ')[1] for x in times if ' 2026 '+name+' ' in x]
 if len(entry)<2:continue
 t=(s/(name+'.out')).read_text()
 cmd=entry[-2].split(' ',1)[1]
 totals=list(zip(*[list(map(int,g)) for g in re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',t)]))
 results=list(map(str,map(sum,totals))) if totals else ['—','—','—']
 if name=='demos':results=[*re.search(r'demos: (\d+) passed, (\d+) did not',t).groups(),'—']
 if name=='volumes':results=[re.search(r'(\d+) bodies compared',t)[1],'0' if 'all as recorded' in t else '?',re.search(r'(\d+) not compared',t)[1]]
 print('| '+name+(' (success)' if (name.endswith('build') or name in ('probe','probe-out')) and 'exit=0 ' in entry[-1] else '')+' | `'+cmd+'` | '+' | '.join(results)+' | '+entry[-1].split('seconds=')[1]+' |')
