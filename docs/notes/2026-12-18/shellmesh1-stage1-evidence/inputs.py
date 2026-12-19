from pathlib import Path
import json,os,shutil
p=Path(os.environ['P']);D=p.parent/'review-aboutdigits1/r3';E=Path(os.environ['E'])
(p/'parts').mkdir(exist_ok=True)
allbad={}
for scan in ['ordinary','stretch','long']:
 f= D/(scan+'-run.tsv')
 shutil.copyfile(f,p/f.name)
 bad=set()
 for r in f.read_text().splitlines():
  a=r.split('\t')
  if float(a[6])>1:bad.add(a[0])
 print(scan,len(bad))
 for n in sorted(bad):allbad.setdefault(n,[]).append(scan)
print(len(allbad))
(p/'bad.json').write_text(json.dumps(allbad))
names='flat_3K4000T0.49 flat_3K37T0.5 flat_3K37T0.51 flat_2K47T0.05 flat_2K75T0.05 flat_3K72T0.15 flat_3K500100T0.05 flat_3K35T0.49 flat_2K120T0.15 flat_2K4000T0.49 flat_3K4000T0.51 box_3K4000T0.11 box_2K50000T0.5 flat_3K1000000T0.5 box_3K300000T0.05 flat_2K410000T0.05 flat_3K500100T0.0501 flat_3K1T1.0 flat_3K1T2.0 box_3K1T1.0 two_3K1T1.0'.split()
(p/'selected').write_text('\n'.join(names)+'\n')
extra='flat_3K37T0.49 flat_3K35T0.51 flat_2K47T0.06 flat_2K75T0.06 flat_3K72T0.25 flat_3K4000T0.25 flat_3K4000T0.5 box_3K4000T0.5 box_2K50000T0.11 flat_3K1000000T0.11 box_3K300000T0.051 flat_2K410000T0.051'.split()
with (p/'list').open('w') as out:
 for n in dict.fromkeys(names+list(allbad)+extra):
  dest=p/'parts'/(n+'.solid')
  orig=E/'parts'/(dest.name+'.unchecked')
  if not orig.exists():orig=D/'parts'/dest.name
  if orig.exists():shutil.copyfile(orig,dest)
  elif n=='two_3K1T1.0':
   d=json.loads((p/'parts/flat_3K1T1.0.solid').read_text());d['items'].pop(1);d['items'][-2]['loft']['sections']=[1,3];dest.write_text(json.dumps(d))
  elif n=='box_3K1T1.0':
   d=json.loads((D/'parts/box_3K1T0.5.solid').read_text());d['items'][-1]['shell']['thickness']=1.;dest.write_text(json.dumps(d))
  else: print('missing',n);continue
  print(n,json.loads(dest.read_text())['items'][-1]['id'],file=out)
