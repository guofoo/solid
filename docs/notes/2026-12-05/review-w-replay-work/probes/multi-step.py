from pathlib import Path
import runpy,json,sys,re
r=Path(__file__).resolve().parents[1];lib=runpy.run_path(str(r/'probes/step-quantities.py'));results={}
for directory in ['step-selected-gate','step-selected-author']:
 for f in sorted((r/directory).glob('*.step')):
  txt=f.read_text()
  names=re.findall(r"MANIFOLD_SOLID_BREP\('((?:[^']|'')*)',",txt)
  if len(names)<2:continue
  try:
   q=lib['result'](f);V=sum(x['v'] for _,x in q);A=sum(x['area'] for _,x in q);n=q[0][0];res=dict(v=V,area=A,faces=[a for _,s in q for a in s['faces']])
   for k in 'xyz':
    if all(k in s for _,s in q):res[k]=sum(s['v']*s[k] for _,s in q)/V
   results[n]=res;print(n,V,len(q),flush=True)
  except Exception as e:print(f,'failed',repr(e)[:100],flush=True)
(r/'multi-step.json').write_text(json.dumps(results))
