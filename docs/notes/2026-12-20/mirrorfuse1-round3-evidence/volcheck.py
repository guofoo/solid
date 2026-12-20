from pathlib import Path
import csv,math,collections
for table in ['both','sweep']:
 p=Path(__file__).parent/(table+'-after.tsv')
 values=collections.defaultdict(set)
 for r in csv.DictReader(open(p),delimiter='\t'):
  if r['after_grade']!='right':continue
  values[r['reader']].add(float(r['after_delta']))
 print(table,values)
 for k,vs in values.items():
  wanted={'lower':-31.258049,'upper':-31.258049,'Cut':-2,'Plane':2,'Sketch':2,'Extrude':2,'UpToFace':10}.get(k,-2*math.pi)
  assert all(abs(v-wanted)<1e-5 for v in vs)
