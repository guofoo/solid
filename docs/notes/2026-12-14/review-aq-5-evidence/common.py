exec((__import__('pathlib').Path(__file__).parent/'more.py').read_text().split('for k in sys.argv')[0])
o=Path(os.environ['O']); a=Path(os.environ['A'])
def oldfile(k):return o/'windows'/('old-make-'+k)/('make-'+k+'.solid')
def bar(t):return next((l.split('"')[1] for l in t.splitlines() if 'static_text "' in l and re.search(r' (?:1[01]|[89]),9[0-7][0-9] ',l)), '')
def treerows(t):return [l.split('"')[1] for l in t.splitlines() if l.startswith('    #') and ' button "' in l]
def ready(v):
 return v.wait(lambda t:'3D view' in t and not any(s in t for s in ['Solving sketch','checking exact geometry','(checking)','Checking support edges','Building ','Updating','Rechecking','Inspecting sketch']) and not bar(t).startswith('Opening'),'final window')
def newpick(t,name):
 return next((s for s in treerows(t) if s==name or s.startswith(name+' (')),name)
def selected(t):return [l.split('"')[1] for l in t.splitlines() if ('static_text "' in l and 'Point ' in l and ' at (' in l)]
def result(v,what='Union 1',id='root'):
 t=ready(v)
 if newpick(t,what) in treerows(t):t=step(v,newpick(t,what),id)
 print('ROOT',v.dir.name,treerows(t),info(t)[:4],flush=True)
 return t
