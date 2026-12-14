exec((__import__('pathlib').Path(__file__).parent/'common.py').read_text())
for n in ['old','new']:
 f=r/'windows'/(n+'-base-tie')/'base-tie.solid'
 for p in ['old','new']:
  with ArcWindow(p,'source-'+n,f) as v:
   t=ready(v);print('CROSS',n,p,bar(t),treerows(t))
   result(v);save(v);print('BYTES',p,n,f.read_bytes()==v.path.read_bytes())
   t=steps(v,['Front','Fit',newpick(t,'Sketch 2'),'Edit Sketch','Pick',('snap','edit')],'e')
   print('PANEL',n,p,[l.split('"')[1] for l in t.splitlines() if '1263,' in l and 'static_text "' in l][:7])
