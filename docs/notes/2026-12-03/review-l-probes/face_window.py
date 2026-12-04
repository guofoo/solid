from window_common import *
import shutil
o2=Path(os.environ['W'])
src=o2/'face-line.solid';path=o2/'face-line-w.solid';shutil.copy2(src,path)
def pts(w):return json.loads(w.save())['items'][0]['sketch']['points']
def stat(u):return [l.strip()[:220] for l in u.splitlines() if '11,969' in l]
with opened(path,'face-line') as w:
    w.press('Sketch 1');w.press('Edit Sketch');w.press('Point')
    c=w.xy(0,0);n0=len(pts(w))
    cal=[]
    for dx,dy in [(-120,-80),(120,80),(120,-80)]:
        x,y=c[0]+dx,c[1]+dy;w.rc('mouse','k=click',f'x={x}',f'y={y}','alt=1','wait=1')
        p=pts(w)[-1]['at'];cal.append((x,y,p[0],p[1]));w.press('Undo');w.press('Point')
    print('CAL',cal,flush=True)
    # solve affine screen->sketch, then invert for target
    import itertools
    (x0,y0,u0,v0),(x1,y1,u1,v1),(x2,y2,u2,v2)=cal
    # sketch = A*[x-x0,y-y0] + [u0,v0]
    det=(x1-x0)*(y2-y0)-(x2-x0)*(y1-y0)
    a=((u1-u0)*(y2-y0)-(u2-u0)*(y1-y0))/det;b=((u2-u0)*(x1-x0)-(u1-u0)*(x2-x0))/det
    cc=((v1-v0)*(y2-y0)-(v2-v0)*(y1-y0))/det;d=((v2-v0)*(x1-x0)-(v1-v0)*(x2-x0))/det
    def screen(U,V):
        D=a*d-b*cc;du,dv=U-u0,V-v0
        return [round(x0+(d*du-b*dv)/D),round(y0+(-cc*du+a*dv)/D)]
    print('MMPERPX',(a*a+cc*cc)**.5,flush=True)
    for target in [(3.3,-14.6),(-4.13,-14.55),(-2.0,-15.0)]:
        xx,yy=screen(*target)
        def loaded():
            w.rc('mouse','k=move',f'x={xx+1}',f'y={yy}','wait=1');w.rc('mouse','k=move',f'x={xx}',f'y={yy}','wait=1');u=w.rc('ui')
            return u if 'goes on' not in ''.join(stat(u)) and 'Point: click' in ''.join(stat(u)) else None
        u=w.until('the part edges loaded (hover names no sketch curve)',loaded);print('HOVER',target,[xx,yy],stat(u),flush=True);w.frame('face-hover-%s'%target[0])
        w.rc('mouse','k=click',f'x={xx}',f'y={yy}','wait=1');u=w.rc('ui');s=json.loads(w.save())['items'][0]['sketch']
        print('CLICK',target,stat(u),s['points'][-1],[c for c in s.get('constraints',[]) if str(s['points'][-1]['id']) in json.dumps(c)][:4],'part_curves',s.get('part_curves'),flush=True)
        w.press('Undo');w.press('Point')
