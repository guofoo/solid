from window_common import *
def go(tag,third,x=10.4):
 pts=[[2,20],[30,20]]+third+[[x,10],[x,28]]
 sk=dict(plane='xy',next_ids=[7,4,1],points=[dict(id=i+1,at=q) for i,q in enumerate(pts)],curves=[dict(id=i+1,number=i+1,type='line',a=2*i+1,b=2*i+2,construction=True) for i in range(3)],outlines=[],constraints=[])
 if tag=='two-wide':
  sk['points'] += [dict(id=7,at=[-48,-50]),dict(id=8,at=[68,70])];sk['next_ids'][0]=9
 d=json.loads((o/'drag.solid').read_text());d['items'][0]['sketch']=sk;path=o/('cross-'+tag+'.solid');path.write_text(json.dumps(d))
 with opened(path,'cross-near-'+tag) as w:
  w.press('Sketch 1');w.press('Edit Sketch');w.press('Point')
  xy=w.xy(0,0)
  samples=[]
  for dx,dy in [(-150,-110),(150,110)]:
   xx=xy[0]+dx; yy=xy[1]+dy;w.rc('mouse','k=click',f'x={xx}',f'y={yy}','alt=1','wait=1')
   ss=json.loads(w.save())['items'][0]['sketch'];samples.append((xx,yy,*ss['points'][-1]['at']));w.press('Undo');w.press('Point')
  x0,y0,u0,v0=samples[0];x1,y1,u1,v1=samples[1];xx=round(x0+(x-u0)*(x1-x0)/(u1-u0));yy=round(y0+(20-v0)*(y1-y0)/(v1-v0))
  w.rc('mouse','k=move',f'x={xx}',f'y={yy}','wait=1');ui=w.rc('ui');print('POINTER',tag,samples,[xx,yy],'raw',[u0+(xx-x0)*(u1-u0)/(x1-x0),v0+(yy-y0)*(v1-v0)/(y1-y0)],[l.strip() for l in ui.splitlines() if '11,969' in l],flush=True)
  w.rc('mouse','k=click',f'x={xx}',f'y={yy}','wait=1');resp=[l.strip() for l in w.rc('ui').splitlines() if '11,969' in l];g=json.loads(w.save())['items'][0]['sketch'];print('CLICK',tag,resp,g['points'][-1],g.get('constraints'),flush=True)
go('two',[[10,12],[10,29]])
go('collinear',[[3,20],[25,20]])
go('isolated',[[55,42],[61,54]])

go('two-wide',[[10,12],[10,29]])
