from pathlib import Path
import sys,os,runpy,re,time,json
r=Path(__file__).resolve().parents[1];build=sys.argv[1];window_base=r/'windows';old=r.parent
pan=runpy.run_path(str(r/'probes/panels.py'));defs=pan['defs']
src=(r/'probes/actual.py').read_text().split("mode=sys.argv[1]")[0]
src=src.replace("""ready=not any('static_text "checking exact geometry:' in ln for ln in s.splitlines())""","""ready='checking exact geometry' not in s.lower()""")
src=src.replace("or 'mm, volume ' in s or 'mm, about ' in s)","or 'mm, volume ' in s or ('mm, about ' in s and 'approximate:' in s.lower()))")
exec(compile(src,__file__,'exec'))
def final(s):
 return 'checking exact geometry' not in s.lower() and ('mm, volume ' in s or ('mm, about ' in s and 'approximate:' in s.lower()) or ('(failed)' in s.lower() and 'failed' in s.lower()))
def inputs(n):
 fam,key=n.split('/',1);suffix,_,id=key.partition('#')
 if fam=='G':
  s=next(l for l in Path('tools/gate/volumes.txt').read_text().splitlines() if l.startswith(suffix+' | ') and (not id or l.split(' | ')[1].endswith('#'+id)));return Path(suffix),s.split(' | ')[1].rsplit(' #',1)[0]
 if fam=='W':return old/'parts'/(suffix+'.solid'),('Feature '+id if id else None)
 if fam=='S':return r/'side'/(suffix+'.solid'),('Feature '+id if id else None)
 if fam=='T':return r/'tubes'/(suffix+'.solid'),None
 if fam=='C':return r/'cusp'/(suffix+'.solid'),None
def panelkey(n):return n.replace('/','~').replace('#','_')
done=set();issues=0;need=list(defs)
while len(done)<len(need):
 progress=False
 for n in need:
  if n in done:continue
  folder,key=defs[n];p=window_base/(build+'-'+folder)/(key+'.txt')
  if not p.exists():
   # A driver error is a fact, and can be recovered by a fresh open.
   nlog=r/(build+('-real.log' if folder=='corpus' else '-real-gate.log' if folder=='gate' else '-unused.log'))
   if not nlog.exists() or 'DRIVER-ERROR '+key+' ' not in nlog.read_text():continue
   s=''
  else:s=p.read_text()
  if not final(s) or 'stopped at its elapsed time limit' in s:
   path,feat=inputs(n);pk=panelkey(n);print('VERIFY',n,flush=True);panel(path,feat,pk)
   output=win/(pk+'.txt')
   if not output.exists() or not final(output.read_text()):print('UNVERIFIED',n,flush=True);issues+=1
  done.add(n);progress=True
 if not progress:time.sleep(2)
print('verified',len(done),'unverified',issues,flush=True)
