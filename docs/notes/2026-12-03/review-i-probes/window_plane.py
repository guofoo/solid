from window_common import *
p=o/'plane-first.solid';p.write_text(json.dumps(dict(format='solid-document',version=1,units='mm',next_id=1,items=[])))
with opened(p,'plane-first') as w:
    def label():return next((x for x in w.rc('ui','find','role=static_text').splitlines() if re.search(r' 11,\d+',x)),None)
    w.press('Plane');print('wait',label(),flush=True)
    print('choice', [a for a in w.rc('ui','find','role=button').splitlines() if 'Plane from' in a],flush=True)
    w.press('Box');w.expect('Box 1');print('other command',label(),flush=True)
    data=json.loads(w.save());print('saved rows',[(i['name'],i.get('plane')) for i in data['items']],flush=True)
    assert len(data['items'])==1 and data['items'][0]['name']=='Box 1'
