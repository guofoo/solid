from pathlib import Path
import re,subprocess,datetime,json
r=Path(__file__).resolve().parents[1]
work=Path('/Users/edwardtan/git/solid-new/.worktrees/reviewB')
logs=r/'logs'
for k in ['model','engine','app','volumes','demos']:
 assert (logs/(k+'.status')).is_file(),f'incomplete {k}'
def totals(k):
 text=(logs/(k+'.log')).read_text()
 counts=list(re.findall(r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',text,re.M))
 return tuple(map(sum,zip(*(map(int,c) for c in counts))))
n,f,i=totals('model')
stat=lambda name:(logs/(name+'.status')).read_text().strip()
for s in ['engine','app','volumes','demos']:assert stat(s)=='0',(s,stat(s))
for k in ['app','engine','model']:
 print(k,totals(k),'exit',stat(k))
assert (f==0)==(stat('model')=='0')
assert not subprocess.check_output(['git','status','--short'],cwd=work)
live=set(subprocess.run(['pgrep','-x','solid'],capture_output=True,text=True).stdout.split())
pids={n for path in r.glob('*-app.log') for n in re.findall(r'\[makepad-remote\] pid=(\d+)',path.read_text(errors='ignore'))}
assert not live.intersection(pids),'owned application still running'
assert '34 passed, 0 did not' in (logs/'demos.log').read_text()
assert '39 bodies compared, 0 not compared, all as recorded' in (logs/'volumes.log').read_text()
assert not (logs/'raw-save-diff.log').read_bytes() and not (logs/'main-record-diff.log').read_bytes()
assert len(list((r/'main-corpus-saves').glob('*.solid')))==537
assert len(list((r/'branch-corpus-saves').glob('*.solid')))==537
assert len((r/'parts/files').read_text().splitlines())==54
for fn in ['crates/model/src/document/sketch/trim.rs','crates/model/src/document/sketch/trim/relations.rs','crates/engine/src/sketch/solver.rs','crates/model/tests/trim_meetings/review_t.rs']:
 assert (r/'mut'/fn).read_bytes()==(work/fn).read_bytes(),fn
ign=re.findall(r'^test (\S+) \.\.\. ignored', (logs/'model.log').read_text(),re.M)
ignapp=re.findall(r'^test (\S+) \.\.\. ignored', (logs/'app.log').read_text(),re.M)
date=subprocess.check_output(['date'],text=True).strip()
text=''.join((r/p).read_text() for p in ['findings.md','replays.md','mutations-and-edges.md','checks.md'])
text=text.replace('MODEL_RESULT',f'{n} passed, {f} failed, {i} ignored').replace('END_STATE',f'Cargo-declared ignored cases in the model: '+', '.join(f'`{x}`' for x in ign)+'. App: '+', '.join(f'`{x}`' for x in ignapp)+f'.\n\nFinished {date}. Final `git status --short` printed nothing. No product files edited or commits made. All private mutation sources restored. A final `pgrep -x solid` found none of the {len(pids)} PIDs recorded for my manual app launches.')
assert 'Running, see' not in text
(r.parent/'review-t-replay.md').write_text(text)
print(date)

