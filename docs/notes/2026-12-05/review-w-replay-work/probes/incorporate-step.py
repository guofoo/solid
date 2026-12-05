from pathlib import Path
import json,sys,runpy,csv
r=Path(__file__).resolve().parents[1]
# Preserve design references. Use integrated geometry only as a secondary source.
c=runpy.run_path(str(r/'probes/comparison.py'))
sources=[];out={};q=c['H']
for filename in ['multi-step.json','step-selected-gate.json','step-selected-author.json','w-step-raw.json','gate-step-raw.json']:
 if not (r/filename).exists():continue
 data=json.loads((r/filename).read_text())
 for n,row in data.items():
  for suffix in (['',', a million out'] if n.startswith('E/') else ['']):
   name=n+suffix
   # The CLI also exports preceding feature bodies on failure. The selected-root experiment identifies these separately.
   if name in c['he'] or name in c['me']:continue
   if name not in {i[0] for i in q}:continue
   if name.startswith('E/N3:') or (name.startswith('W/') and name.split('/')[1].startswith(('step-near','wall-near','boolean','decision','coax','same-pattern'))):continue
   ref=out.setdefault(name,{});ff=list(set(row['faces']))
   for k in ['v','area','x','y','z']:
    if k not in row or k in ref:continue
    a=q.get((name,k));num=row[k]+(1e6 if k=='x' and suffix else 0)
    if not a:continue
    if name.startswith('G/') and k=='v' and name not in ['G/crates/model/tests/fixtures/recheck-border.solid','G/tools/gate/parts/enclosure.solid']:continue
    if name.startswith(('E/','W/')) and k=='v':continue
    # Use the STEP centre only if the selected extent and independent design volume identify the same geometry.
    if k!='v' and abs(row['v']-q[(name,'v')]['value'])>max(.005,abs(row['v'])*.00005):continue
    ref[k]=num;sources.append([name,k,filename,format(num,'.17g')])
   for (body,k),value in q.items():
    if body!=name or not k.startswith('face') or k in ref:continue
    v=value['value'];vals=sorted(ff,key=lambda a:abs(a-v));tol=max(.00005,abs(v)*(.012 if not value['exact'] else .00001))
    if not vals or abs(vals[0]-v)>tol:continue
    # Faces distinguished by e.g. a mirror may have slightly different integration roundoff.
    competitors=[x for x in vals if abs(x-vals[0])>max(1e-8,abs(v)*1e-9)]
    if competitors and abs(competitors[0]-v)<8*abs(vals[0]-v):continue
    ref[k]=vals[0];sources.append([name,k,filename,format(vals[0],'.17g')])
with (r/'step-references.tsv').open('w') as fp:
 w=csv.writer(fp,delimiter='\t',lineterminator='\n');w.writerow(['document','quantity','underlying independent STEP read','value']);w.writerows(sources)
(r/'gate-step.json').write_text(json.dumps(out,indent=1))
