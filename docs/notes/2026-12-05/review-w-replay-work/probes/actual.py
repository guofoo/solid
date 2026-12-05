from pathlib import Path
import os,sys,json,re
o=Path(__file__).resolve().parents[1];old=o.parent
src=(old/'probes/window.py').read_text().replace("root.parent/'gate/target/release/solid'","Path('/private/tmp/claude-501/s/283008210176/scratchpad/main-bin/solid')")
at=src.index('for arg in sys.argv[2:]:');src=src[:at]
src=src.replace("wait('tree button '+name", "wait('tree button '+name")
# Choose this root by its current durable label even when its first provisional build failed.
a=src.index('   finished=wait(');b=src.index("   if os.getenv('W_SAVE')",a)
src=src[:a]+'''   def final(s):
    chosen=next((ln for ln in s.splitlines() if ('button "'+name.split(' (')[0]+'"') in ln or ('button "'+name.split(' (')[0]+' (') in ln),'')
    ready=not any('static_text "checking exact geometry:' in ln for ln in s.splitlines())
    return ready and (('(failed)' in chosen and ('axis no longer meets' in s or 'makes nothing' in s or 'none of' in s.lower() or 'failed' in s.lower())) or 'mm, volume ' in s or 'mm, about ' in s)
   finished=wait(name+' final panel or failure',tree,final)
'''+src[b:]
exec(compile(src,__file__,'exec'))
def panel(p,feat,key):
 try:
  run(p,feat)
  u=win/(p.stem+'.ui')
  if u.exists(): (win/(key+'.txt')).write_bytes(u.read_bytes())
 except Exception as err: print('DRIVER-ERROR',key,repr(err),flush=True)
mode=sys.argv[1]
if sys.argv[2]=='corpus':
 pp=old/'parts'
 preferred=['same-pattern-3e-5','same-pattern-1e-5','concentric-blind','opposed-blind','ball-trim-pole','sphere-plane-z3','sphere-plane-x3','shallow-1e-07','cross-near-axis','million-radius-3.5','ball-trim-axial','ball-trim-transverse','ball-trim-oblique','boolean-3e-5','step-near','decision-0.01','arc-sweep']
 for name in preferred+sorted(p.stem for p in pp.glob('*.solid') if p.stem not in preferred):
  p=pp/(name+'.solid')
  if name=='two-roots':
   for i in [1,2]:panel(p,'Feature '+str(i),name+'-'+str(i))
  else:panel(p,None,name)
elif sys.argv[2]=='gate':
 for line in Path('tools/gate/volumes.txt').read_text().splitlines():
  if not line or line.startswith('#'):continue
  f,feat,*_=line.split(' | ');panel(Path(f),feat.rsplit(' #',1)[0],f.replace('/','~'))
elif sys.argv[2]=='extra':
 for p in sorted((o/'side').glob('*.solid')):panel(p,None,p.stem)
else:
 for name in sys.argv[2:]:panel(Path(name),None,Path(name).stem)
