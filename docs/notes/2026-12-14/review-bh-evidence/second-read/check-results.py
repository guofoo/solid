from pathlib import Path
import re,json,os
s=Path(os.environ['S'])
w=s/'windows'
for hist in ['Undo','Redo']:
    for tool in ['Line','Path']:
        for key in ['ReturnKey','NumpadEnter','Escape','click']:
            n=f'loss-trial-{hist}-{tool}-{key}'
            print(n,(w/n/'disk.solid').read_bytes()==(w/(n+'-wait')/'disk.solid').read_bytes())
for n in ['dimension','replace','convert']:
    print('before',n,(w/('before-'+n+'True')/'disk.solid').read_bytes()==(w/('before-'+n+'False')/'disk.solid').read_bytes())
for n in ['marked','large']:
    for way in ['wait','late','redo','keypad','other','delete']:
        d=w/(('retest-' if n=='large' and way in ('wait','late') else 'field-')+n+'-'+way)
        print('property',n,way,[(frame,re.findall(r'text_field ="(\d+)"',(d/(frame+'.txt')).read_text())) for frame in ('typed','input','opened','retry')],json.loads((d/'saved.solid').read_text())['items'][5]['sketch']['constraints'][-2])
print('toolbar',len(list(w.glob('retest-marked-cmd-*'))))
for d in sorted(w.glob('retest-marked-cmd-*')):
    print(d.name,'Checking support edges: the sketch can be changed when they are checked' in (d/'input.txt').read_text(),re.findall(r'text_field ="(\d+)"',(d/'input.txt').read_text()),json.loads((d/'saved.solid').read_text())['items'][5]['sketch']['constraints'][-2]['value'])
for p in sorted(w.glob('body-*/volume.txt')):
    print(p.parent.name,re.findall(r'centre \(.*?\)',p.read_text())[-1])
for p in sorted(w.glob('loss-trace-*/app.log')):
    print(p.parent.name,[l for l in p.read_text().splitlines() if 'BH tap point=[-33' in l])
for p in sorted(s.glob('*.out')):
    t=p.read_text(errors='replace')
    if 'Traceback' in t:print(p.name,'exceptions',t.count('Traceback'))
    if t.count('pgrep gone True'):print(p.name,t.count('pgrep gone True'),'confirmed')
print('windows',len(list(w.glob('*/app.log'))),'announced',sum('[makepad-remote] pid=' in p.read_text(errors='replace') for p in w.glob('*/app.log')))
for name,head,tail in [('sketch_ui.rs','fn sketch_key(', 'fn size_returned('),('commands/picking.rs','fn feature_pick_key(', 'fn cancel_feature_pick('),('edit_gate.rs','const KEYS:', 'impl Input {')]:
 t=(Path('app/src')/name).read_text().split(head)[1].split(tail)[0]
 print(name,sorted(set(re.findall(r'KeyCode::(\w+)',t))))
