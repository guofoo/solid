from pathlib import Path
from math import pi
import json,sys,csv,runpy,re,collections
r=Path(__file__).resolve().parents[1];m=runpy.run_path(str(r/'probes/panels.py'));C=runpy.run_path(str(r/'probes/comparison.py'));H=C['H'];M=C['M'];src=json.loads((r/'gate-step-raw.json').read_text());rows=[];unc=[];pending=[]
groups=collections.Counter();kinds=collections.Counter();physical_diff=[];failed=[]
for n,(folder,key) in sorted(m['defs'].items()):
 d={};notes={};prior={}
 for name in ['head','main']:
  p=r/'windows'/(name+'-'+folder)/(key+'.txt');v=r/'windows'/(name+'-verified')/(n.replace('/','~').replace('#','_')+'.txt')
  if v.exists():p=v
  if not p.exists():continue
  snap=p.read_text();d[name],notes[name]=m['widgets'](p)
  prior[name]=next((s for s in re.findall(r'static_text "([^"]+)"',snap) if 'showing ' in s.lower()),'')
  if 'checking exact geometry' in snap.lower():pending.append([n,name,'checking exact geometry'])
 if len(d)!=2:unc.append([n,','.join(sorted(d)) or 'neither']);continue
 groups[n[0]]+=1
 keys=set(d['head'])|set(d['main'])
 if not keys:keys={'no measurement'}
 for k in sorted(keys):
  sa=d['head'].get(k,'');sb=d['main'].get(k,'');a=H.get((n,k));b=M.get((n,k));v=None;refname='requested root'
  if a or b:v=C['oracle'](n,k,a or b)
  if n in C['he'] or n in C['me']:
   if prior['head'] or prior['main']:refname=prior['head'] or prior['main']
   if n.startswith('G/') and n in src:
    info=src[n]
   elif n.startswith(('E/N3','W/concentric','W/opposed')):
    wid=300 if '300x1000' in n else 30;h=1000 if wid==300 else 200;rad=wid/6;A=wid*wid-pi*rad*rad
    info=dict(v=A*h,area=2*A+4*wid*h+2*pi*rad*h,x=(1e6 if ', a million out' in n else 0),y=0,z=0)
   else:info={}
   v=info.get(k)
   if k.startswith('mass-') and 'v' in info:v=info['v']/(1e6 if k.endswith('kg') else 1000)
   failed.append((n,refname))
  rows.append([n,k,sa,sb,v if v is not None else '',refname,notes['head'],notes['main']]);kinds['same' if sa==sb else 'changed']+=1
  if sa!=sb:physical_diff.append(rows[-1])
for fname,data in [('physical-reference.tsv',rows),('physical-differences.tsv',physical_diff)]:
 with (r/fname).open('w') as f:
  w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(['document','quantity','branch panel','frozen main panel','independent reference','source when the operation failed','branch status','main status']);w.writerows(data)
with (r/'physical-completeness.tsv').open('w') as f:
 w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(['issue','document','detail']);w.writerows([['missing',*a] for a in unc]+[['provisional',*a[:2]] for a in pending])
print('groups',dict(groups),'quantities',dict(kinds),'missing',len(unc),'provisional',len(pending),'fallback roots',len(set(n for n,s in failed)),flush=True)
