from window_common import *
env['MAKEPAD_HAL_BACKEND']='metal'
exec(src[src.index('def item('):src.index("plate = out/")])
p=out/'mixed.solid'
s=dict(plane='xy',next_ids=[5,2,1],points=[dict(id=i+1,at=x) for i,x in enumerate([[-15,0],[15,0],[-30,12],[30,12]])],curves=[dict(id=1,number=1,type='line',a=3,b=4,construction=True)],constraints=[],outlines=[])
fixture(p,[item(1,'Sketch 1',sketch=s)],30)
with opened(p,'mixed-metal') as w:
 rowname=re.search(r'button "([^"]*Sketch 1[^"]*)"',w.expect('Sketch 1'))[1];w.press(rowname);w.press('Edit Sketch');w.press('Pick')
 point(w,-15,0); point(w,0,12,True)
 (out/'mixed-selection.txt').write_text(w.ui())
 key(w,'Delete')
 print('Delete response',[l for l in w.ui().splitlines() if 'Deleted' in l or 'Removed' in l or 'Pick an outline' in l],flush=True)
 w.press('Finish Sketch');save(w,p)
 d=json.loads(p.read_text()); sk=d['items'][0]['sketch']; print('saved points',sk['points'],'curves',sk['curves'],flush=True)
