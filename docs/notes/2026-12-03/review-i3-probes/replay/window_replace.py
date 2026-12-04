import sys,os,json,shutil,re
from pathlib import Path
o=Path(os.environ['O']);d=o/'i2window';src=Path('demos/lib/v034-edges-delete.py').read_text()
src=src[:src.index("with opened('fillet-edges")]
start=src.index('    window.path.write_text(');end=src.index('    with (out /',start)
src=src[:start]+"    shutil.copyfile(out/(label+'-fixture.solid'), window.path)\n"+src[end:]
sys.argv=[sys.argv[0],str(Path.cwd()),str(d)];exec(compile(src,'<actual release window>','exec'))
def tree(w):
    return [ln.strip() for ln in w.ui().splitlines() if any(k in ln.lower() for k in ['use pick','replace reference','roll back','roll forward','flat face, then','top of box','depends on','sketch 1','union 1','volume ','pick a named','box 2','selection filter','pick a flat','gone','failed','fillet 1'])]
def button(w,candidates):
    rows=w.ui()
    for name in candidates:
        if 'button "'+name+'"' in rows:w.press(name);return name
    raise ValueError(('expected action',candidates,tree(w)))
def roll(w):
    w.press('Union 1')
    return button(w,['Roll Back','Roll back','Roll Back Before'])
def select_sketch(w):
    rows=w.ui()
    for candidate in ['Sketch 1','Sketch 1 (rolled back)','Sketch 1 (fixed)','Sketch 1 (after marker)']:
        if 'button "'+candidate+'"' in rows:w.press(candidate);return
    print('candidate',tree(w),flush=True)
    row=next(re.search('button "([^"]+)',l)[1] for l in rows.splitlines() if 'button "Sketch 1' in l)
    w.press(row)
def run(label):
    with opened(label) as w:
        w.press('Top')
        if label=='held-good':w.press('Union 1');w.volume(24000+3*4*math.pi)
        print('START' ,label,tree(w),flush=True)
        if label=='later-branch':
            try:roll(w)
            except ValueError:
                w.rc('key','c=Escape','wait=1');raise
            print('ROLLED',tree(w),flush=True)
        select_sketch(w);print('SELECT',tree(w),flush=True)
        button(w,['Use Pick','Replace Reference']);print('ASK',tree(w),flush=True)
        if label=='later-branch':w.press('Fit')
        if os.environ.get('FRAME'):
            w.frame(label+'-for-replace')
        positions=[(0,0),(-100,10),(150,10),(-160,0),(80,0),(0,65),(0,-65),(-80,65),(175,0),(250,0),(-260,0),(-320,0),(320,0)]
        wanted='Box 2' if label=='later-branch' else 'Box 1'
        hit=None
        for dx,dy in positions:
            x,y=w.at(dx,dy);w.rc('mouse','k=move',f'x={x}',f'y={y}','wait=1')
            hints=[l.strip() for l in w.ui().splitlines() if 'static_text' in l and ('top of '+wanted).lower() in l.lower()]
            picked=any('869' in l and '11,869' not in l for l in hints)
            print('HOVER',dx,dy,hints,flush=True)
            if picked:hit=(x,y);break
        if hit is None and label=='held-good': hit=w.at(-210,30)
        if hit is None:
            print('LAST',tree(w),flush=True);return
        w.click(hit);print('CHOSEN',tree(w),flush=True)
        button(w,['Use Pick','Replace Reference']);print('ANSWER',tree(w),flush=True)
        if label=='later-branch':
            wait(w.ui,lambda t:'Updated Sketch 1' in t or 'cannot follow a face' in t,'reference answer')
            w.press('Roll Forward');w.press('Union 1');w.volume(47991.4159265)
            result=w.save();print('SAVED',[(i['name'],i.get('sketch',{}).get('attachment',{})) for i in result['items'] if 'sketch' in i],flush=True)
        else:
            wait(w.ui, lambda t:'cannot follow a face' in t or 'Updated Sketch 1' in t,'reference answer');print('FINAL',tree(w),flush=True)
run(os.environ['REPLACE_CASE'])

