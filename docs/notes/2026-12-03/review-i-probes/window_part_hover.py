from window_common import *
p=o/'hover-box.solid';p.write_text(json.dumps(dict(format='solid-document',version=18,units='mm',next_id=2,items=[dict(id=1,name='Box 1',shape=dict(type='box',width=40.,height=20.,depth=30.),position=[0,0,0],rotation=[0,0,0],color=[150,160,170],visible=True)])))
with opened(p,'part-hover') as w:
    def msg():return next((x for x in w.rc('ui','find','role=static_text').splitlines() if re.search(r' 11,\d+',x)), '')
    w.press('Front');w.press('Fit');w.press('Fillet');print('before',msg(),flush=True)
    w.mouse('move',(0,0));first=msg();print('face',first,flush=True)
    w.mouse('move',(120,90));off=msg();print('away',off,flush=True)
    w.mouse('move',(0,0));second=msg();print('face again',second,flush=True)
    w.frame('fillet-pick-hover')
    assert 'Under the pointer:' in first and 'Under the pointer:' in second and 'Under the pointer:' not in off
