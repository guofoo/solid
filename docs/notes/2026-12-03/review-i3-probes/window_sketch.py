from window_common import *
p=o/'drag.solid'
p.write_text(json.dumps(dict(format='solid-document',version=1,units='mm',next_id=1,items=[])))
with opened(p,'drag') as w:
    w.press('Sketch Front');w.expect('Finish Sketch')
    w.press('Point');w.point(10,4)
    w.press('Fix');w.point(10,4);w.rc('key','c=Escape','wait=1')
    w.press('Centreline');w.point(2,14);w.point(18,14);w.rc('key','c=Escape','wait=1')
    before=json.loads(w.save())['items'][0]['sketch'];print('before',before,flush=True)
    w.frame('fixed-before')
    w.mouse('move',(10,4));w.mouse('down',(10,4));w.mouse('move',(10,9));w.mouse('move',(10,14));w.mouse('up',(10,14))
    print('after drag',w.rc('ui','find','role=static_text'),flush=True)
    w.frame('fixed-after')
    after=json.loads(w.save())['items'][0]['sketch'];print('after',after,flush=True)
saved=p.read_bytes()
with opened(p,'reopened') as w:
    w.expect('Sketch 1');again=w.save()
    print('same bytes:',saved==again, len(again), flush=True)
