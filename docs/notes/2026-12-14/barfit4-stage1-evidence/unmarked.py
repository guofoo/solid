from routes import *
d=json.loads((parts/'bareunion.solid').read_text())
name='Union of the outboard bracket and spacer plate on the left end of the transverse drive shaft'
d['items'][2]['name']=name
s=d['items'][-1];s['name']=('Spacer '*29).strip()
save(d,'unmarked')
with window('unmarked',parts/'unmarked.solid') as w:
 size(w,760);t=ready(w);record(w,'open',True)
 w.press(s['name']);w.press('Edit Sketch');w.press('Box 1')
 record(w,'row',True)
 w.press(name);record(w,'union',True)
