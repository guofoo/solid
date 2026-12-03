from window_common import *
env['MAKEPAD_HAL_BACKEND']='metal'
exec(src[src.index('def item('):src.index("plate = out/")])
p=out/'mixed.solid'
s=dict(plane='xy',next_ids=[5,2,1],points=[dict(id=i+1,at=x) for i,x in enumerate([[-15,0],[15,0],[-30,12],[30,12]])],curves=[dict(id=1,number=1,type='line',a=3,b=4,construction=True)],constraints=[],outlines=[])
fixture(p,[item(1,'Sketch 1',sketch=s)],30)
with opened(p,'mixed-made-metal') as w:
 rowname=re.search(r'button "([^"]*Sketch 1[^"]*)"',w.expect('Sketch 1'))[1];w.press(rowname);w.press('Edit Sketch');w.press('Pick')
 x,y,b,h=w.canvas();cx=x+b//2;cy=y+h//2
 w.press('Point');w.click(cx+245,cy+215);w.press('Rectangle');w.click(cx+120,cy-250);w.click(cx+340,cy-90);w.press('Pick')
 picked=False
 for dy in (0,-6,6,-12,12,-18,18):
  for dx in (0,-6,6,-12,12,-18,18):
   w.click(cx+245+dx,cy+215+dy);t=w.ui()
   if re.search(r'(?:Selected Point 5|Point 5 at|at \(12, -4\))',t):
    print('single', [l for l in t.splitlines() if 'Point' in l or 'at (12' in l][-6:],flush=True);picked=True;break
  if picked:break
 assert picked,'free point not acquired'
 shift_click(w,(cx+226,cy-250));print('multiple',[l for l in w.ui().splitlines() if '#147 ' in l or '#bd ' in l],flush=True)
 (out/'mixed-made-selection.txt').write_text(w.ui())
 key(w,'Delete')
 print('Delete response',[l for l in w.ui().splitlines() if 'Deleted' in l or 'Removed' in l or 'Pick an outline' in l],flush=True)
 w.press('Finish Sketch');save(w,p)
 d=json.loads(p.read_text()); sk=d['items'][0]['sketch']; print('saved points',sk['points'],'curves',sk['curves'],flush=True)
