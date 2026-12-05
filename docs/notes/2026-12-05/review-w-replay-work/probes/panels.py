from pathlib import Path
import re,csv,collections,runpy
r=Path(__file__).resolve().parents[1];C=runpy.run_path(str(r/'probes/comparison.py'));H=C['H'];M=C['M'];he=C['he'];me=C['me'];disp=C['disp']
def widgets(p):
 labels=re.findall(r'static_text "([^"]+)"',p.read_text())
 d={}
 for s in labels:
  if m:=re.search(r' mm, ((?:volume |about )[-0-9.]+ mm3)$',s):d['v']=m[1]
  if m:=re.fullmatch(r'Mass (?:about )?[-\d.]+ (kg|g)',s): d['mass-'+m[1]]=s
  if m:=re.fullmatch(r'((?:area |about )[-\d.]+ mm2), centre \(([^,]+), ([^,]+), ([^)]+)\)(?: \(approximate\))?',s):
   for k,v in zip(['area','x','y','z'],m.groups()):d[k]=v
 return d,' / '.join(s for s in labels if 'elapsed time limit' in s or 'failed' in s.lower() or 'no material' in s or s.startswith('approximate:'))
defs={};old=r.parent
for p in (old/'parts').glob('*.solid'):
 if p.stem=='two-roots':
  for id in [1,2]:defs['W/two-roots#'+str(id)]=('corpus','two-roots-'+str(id))
 else:defs['W/'+p.stem]=('corpus',p.stem)
for s in Path('tools/gate/volumes.txt').read_text().splitlines():
 if not s or s.startswith('#'):continue
 p,feat,*_=s.split(' | ');id=feat.rsplit('#',1)[1];n='G/'+p
 if 'handle-and-funnel' in p:defs[n+'#'+id]=('multiplegate','handle-and-funnel-'+id)
 else:defs[n]=('gate',p.replace('/','~'))
for p in (r/'side').glob('*.solid'):
 if p.stem=='two-new-roots':
  defs['S/two-new-roots#1']=('secondroot','two-new-roots-1');defs['S/two-new-roots#2']=('side','two-new-roots')
 else:defs['S/'+p.stem]=('side',p.stem)
for p in (r/'tubes').glob('tube-*.solid'):defs['T/'+p.stem]=('tubes',p.stem)
defs['T/mixed-centre']=('mixed','mixed-centre')
for p in (r/'cusp').glob('*.solid'):defs['C/'+p.stem]=('cusp',p.stem)
defs.update(runpy.run_path(str(r/'probes/engineer-selections.py'))['selections']())
def run():
 out=[];mismatch=[];both=collections.Counter();bad=[]
 for n,(folder,key) in sorted(defs.items()):
  readings={}
  for side,q,err in [('head',H,he),('main',M,me)]:
   path=r/'windows'/(side+'-'+folder)/(key+'.txt')
   verified=r/'windows'/(side+'-verified')/(n.replace('/','~').replace('#','_')+'.txt')
   if verified.exists():path=verified
   if not path.exists():continue
   d,notes=widgets(path);readings[side]=(d,notes)
   qmesh={k:disp(k,v) for (name,k),v in q.items() if n==name and not k.startswith('face')}
   if n.startswith('C/'):continue
   if n in err:
    if d:bad.append((side,n,'build refused / window supplied quantities',notes))
   elif qmesh and qmesh!=d:
    mismatch.append((side,n,dict((k,(qmesh.get(k),d.get(k))) for k in sorted(set(qmesh)|set(d)) if qmesh.get(k)!=d.get(k)),notes))
  if len(readings)!=2:continue
  both[n[:1]]+=1
  a,na=readings['head'];b,nb=readings['main']
  for k in sorted(set(a)|set(b)|({'no measurement'} if not a and not b else set())):
   out.append([n,k,a.get(k,''),b.get(k,''),na,nb])
 for filename,header,body in [('panel-characters.tsv',['document','quantity','branch','frozen main','branch notes','main notes'],out),('panel-worker-mismatch.tsv',['build','document','worker/window','notes'],mismatch+bad)]:
  with (r/filename).open('w') as f:w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(header);w.writerows(body)
 print('both actual',dict(both),'mismatches',len(mismatch),'mismatched failures',len(bad))
if __name__=='__main__':run()
