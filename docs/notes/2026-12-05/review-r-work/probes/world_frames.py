"""Rigid translations and rotations of the three designs; check the command-line STEP and its imported single body."""
from design import *
from skew import show
truth={'bushing':29506.073534,'block':180269.499484,'lever':14247.787325}
root={'bushing':'Circular Pattern 1','block':'Linear Pattern 1','lever':'Fillet 1'}
def shown_at_precision(n):
    return 10**(-len(n.split('.')[1])) if '.' in n else 1.
def run(t,pos,rot):
    tag=f'frame-{t}-{int(pos[0])}-{int(rot[0])}';g=json.loads((WORK/(t+'.solid')).read_text());f=g['items'][-1];assert f['name']==root[t]
    f['position']=[a+b for a,b in zip(f['position'],pos)];f['rotation']=rot;p=WORK/(tag+'.solid');p.write_text(json.dumps(g))
    def exact(w,n,kind):
        v,about,st=show(w,n);ok=v!='failed' and abs(float(v)-truth[t])<=shown_at_precision(v)+1e-6
        print('WORLD',tag,kind,v,'approx',about,'want',truth[t],'within written place',ok,st);return ok
    with opened(p,tag) as w:exact(w,root[t],'native');saved(w)
    stp=WORK/(tag+'.step');env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(OUT/'data'),SOLID_LOCK_DIR=str(OUT/'locks'))
    c=subprocess.run([APP,'--export-step',stp,p],text=True,capture_output=True,timeout=HANG,env=env);print('STEP',tag,c.returncode,c.stdout.strip(),c.stderr.strip())
    if c.returncode or not stp.exists():return
    imp=WORK/(tag+'-step.solid');shutil.copy(stp,imp)
    with opened(imp,tag+'-step') as w:
        w.until('imported STEP or import error',lambda:'Imported' in (w.status() or '') or 'could not' in (w.status() or '').lower())
        exact(w,w.buttons()[-1],'STEP')
if __name__=='__main__':
    for distance,angles in [(0,(37,13,-28)),(1000,(0,0,0)),(1000,(37,13,-28)),(10000,(37,13,-28)),(100000,(0,0,0)),(100000,(37,13,-28)),(1000000,(37,13,-28))]:
        for t in ('bushing','block','lever'):wrap(run,t,[distance,-distance/2,distance/3],angles)

