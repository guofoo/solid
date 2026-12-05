from pathlib import Path
import collections,csv,sys,json,re,subprocess
r=Path(__file__).resolve().parents[1];o=r.parent
def data(n):return list(csv.DictReader((r/n).open(),delimiter='\t'))
q=data('comparison-primary.tsv');core=[x for x in q if x['group'] in 'WEG'];extra=[x for x in q if x['group'] in 'CST']
for side in ['head','main']:
 for group,count in [('corpus',209),('author',243),('gate',39)]:
  records=[s for s in (r/(side+'-'+group+'.tsv')).read_text().splitlines() if s.startswith('ERR\t') or '\tv\t' in s]
  assert len(records)==count,(side,group,len(records))
 assert 'verified 272 unverified 0' in (r/(side+'-verify.log')).read_text(),(side,'capture tracker incomplete')
 assert '1782.1' in (r/('windows/'+side+'-rebuilt-pick/picked.txt')).read_text()
 print(side,'complete requested inputs')
assert len(core)==478*7 and len(extra)==30*7,(len(core),len(extra))
assert not data('physical-completeness.tsv'),data('physical-completeness.tsv')[:2]
assert not [x for x in q if x['reference']==''],[(x['document'],x['quantity']) for x in q if x['reference']==''][:10]
assert len(set(x['document'] for x in data('physical-reference.tsv')))==313
assert 'demos: 34 passed, 0 did not' in (r/'demos.log').read_text()
assert all((r/(s+'.status')).read_text().strip()=='0' for s in ['demos','table','suite','volumes','base-volumes'])
assert all((r/'source'/f).read_bytes()==Path(f).read_bytes() for f in ['crates/engine/src/digits.rs','crates/engine/src/exact/measure.rs','crates/model/tests/measure_table.rs'])
assert (o/'review-w-replay.md').read_text().startswith('Shelve')
for path in re.findall(r'\]\(([^)]+)\)',(o/'review-w-replay.md').read_text()):
 assert (o/path).exists(),path
assert subprocess.check_output(['git','status','--short'])==b''
ps=subprocess.check_output(['ps','-A','-o','command='],text=True).splitlines()
owned=[s for s in ps if re.match(r'^\s*/\S+/solid --remote '+re.escape(str(r/'windows'))+'/',s)]
assert not owned,owned
print('Original/engineer/gate by effective step',collections.Counter(x['step class'] for x in core))
print('By literal numeral',collections.Counter(x['printed-decimal class'] for x in core))
print('Independent references for differing characters',collections.Counter(x['reference verdict'] for x in core if x['branch']!=x['frozen/main']))
print('Extras',len(extra),'mass regressions',[x['document'] for x in extra if x['reference verdict']=='branch-wrong/main-right' and x['branch']!=x['frozen/main']])
print('Source, report links, final GPU panels, recorded exit codes and clean product tree verified.')
