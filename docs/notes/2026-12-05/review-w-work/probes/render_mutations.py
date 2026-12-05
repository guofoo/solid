import re
from pathlib import Path
o=Path(__file__).resolve().parents[1]
modes=['kernel','edge','quadrature']
def result(p):
 if not p.exists():return '',[],[]
 s=p.read_text();rows=[x[4:].split(' | ')[0] for x in s.splitlines() if x.startswith('ROW ') and x[4]!='|']
 errors=s.split('panicked at ',1)[1].split('\n',1)[1].split('\nnote: run with',1)[0].strip().splitlines() if 'panicked at ' in s else []
 return s,rows,errors
def run():
 issues={};notes={};width=[]
 for m in modes:
  s,rows,errs=result(o/(m+'-table.log'))
  for e in errs:
   name=next((n for n in sorted(rows,key=len,reverse=True) if e.startswith(n+':')),None)
   if name is None:continue
   issues.setdefault(name,set()).add(m)
  if m=='kernel':width=[x[4:].split(' | ')[0] for x in s.splitlines() if x.startswith('ROW ') and ' +- ' in x and float(x.split(' +- ')[-1])>.0005]
  notes[m]=len(errs)
 tab='''## 4. Three faults put back independently

Each mutation ran alone in the private head archive `mutation/`, with its own target directory. `probes/mutate.py` restores the pristine source between runs. The unified diffs are `probes/kernel.diff`, `edge.diff` and `quadrature.diff`. The model table, both engine tables and the app’s window-digit test were run from their ordinary entry points. The following matrix identifies every model-table row that the actual assertion rejected. Some rows have two failing assertions.

| Mutation | Failed model rows / assertions | Engine tests | App digits test |
| --- | --- | --- | --- |
| Write the kernel's result (clear `mesh.measured`; preserve the head’s document uncertainty rule) | 93 / 93 | `every_exact_body_of_the_table_is_written_to_three_decimals` failed on ball r500 and crossed fitted edges. Both other facet tests and `plane_frames` passed. | Failed on the reviewer's Ø32 crossed-bores block, writes to 0.1 |
| Leave every edge on its fitted curve, including its original span | 10 / 12 | All four tests in the two engine targets passed. | Failed on R10 drilled by r2, writes to 0.1 |
| Keep only the Gauss spread, remove the residual and rounding allowances in raw volume, area and moments | 27 / 49 | The exact facet test and the base-plane test failed; details below. | Passed |

The original “12 rows” claim describes old rows that lose three-decimal precision. On head, **21** kernel-window rows have a width above 0.0005, including **nine N3** cases added later. Twelve old rows remain. The **93** failures also include equality-to-the-new-integral and minimum-bound assertions. A failing bitwise equality is not evidence that the corresponding visible digit changed.

'''
 tab+='**Rows whose kernel width exceeds 0.0005:** '+', '.join(width)+'.\n\n'
 tab+='| Model table row | Kernel | Fitted edge | Gauss only |\n| --- | --- | --- | --- |\n'
 for name in rows:
  if name in issues:tab+='| '+name+' | '+' | '.join('failed' if m in issues[name] else '—' for m in modes)+' |\n'
 tab+='\n**Engine rows with Gauss-only errors:**\n\n'
 for m in ['quadrature-engine']:
  s=(o/(m+'.log')).read_text()
  for p in re.finditer(r"thread '([^']+)'.*? panicked at [^\n]+:\n([^\n].*?)(?=\nnote: run with|\ntest .* FAILED)",s,re.S):
   body=p[2]
   if len(body)>2500:continue
   tab+='**'+p[1]+'**\n\n'+''.join('- '+r+'\n' for r in body.splitlines() if not r.endswith('cells:'))+'\n'
 for m in modes:
  p=o/(m+'-all-engine-app.log')
  if not p.exists():continue
  lines=p.read_text().splitlines();failed=[x[5:].split(' ... ')[0] for x in lines if x.startswith('test ') and x.endswith(' ... FAILED')]
  completed=(o/'mutation-full-exits.tsv').exists() and (m+'-all-engine-app ') in (o/'mutation-full-exits.tsv').read_text()
  tab+='Full engine/app replay, '+m+' — '+('finished' if completed else 'in progress')+'. Failing test names recorded so far: '+(', '.join(failed) or 'none')+'.\n\n'
 (o/'mutation-section.md').write_text(tab)
if __name__=='__main__':run()
