from window_common import *
p=o/'sketch-arc.solid';p.write_text(json.dumps(dict(format='solid-document',version=1,units='mm',next_id=1,items=[])))
with opened(p,'arc-tie') as w:
    w.press('Sketch Front');w.expect('Finish Sketch')
    w.press('Arc')
    for at in [(30,10),(10,30),(22,26)]:w.point(*at)
    w.rc('key','c=Escape','wait=1')
    print('arc geometry',json.loads(w.save())['items'][0]['sketch'],flush=True)
    w.press('Point');w.mouse('move',(26,22))
    t=w.rc('ui','find','role=static_text');print('hover',[x for x in t.splitlines() if 'point goes' in x.lower() or 'hold Alt' in x],flush=True)
    w.frame('arc-hover');w.mouse('click',(26,22));t=w.rc('ui','find','role=static_text');print('status',[x for x in t.splitlines() if 'Point added' in x],flush=True)
    print('saved sketch after click',json.loads(w.save())['items'][0]['sketch'],flush=True)
