from window_common import *
o2=Path(os.environ['W'])
for name in ['old-clamp-built','old-plate-built','old-sheave-built']:
    path=o2/(name+'.solid');before=path.read_bytes()
    with opened(path,name) as w:
        w.until('tree',lambda:'Sketch 1' in w.rc('ui'))
        a=w.save();print(name,'open+save same bytes',a==before,flush=True)
        w.press('Sketch 1');w.press('Edit Sketch');w.until('editing',lambda:'Finish Sketch' in w.rc('ui') or 'Exit Sketch' in w.rc('ui'))
        b=w.save();print(name,'edit sketch + save same bytes',b==before,flush=True)
