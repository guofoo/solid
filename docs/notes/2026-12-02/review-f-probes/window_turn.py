from window_common import *
env['MAKEPAD_HAL_BACKEND']='metal'
d=json.loads((root/'tools/gate/parts/knob-revolve-approx.solid').read_text())
s=d['items'][0]['sketch']
for i,p in enumerate([[.000002,0],[10,0],[10,400],[.000002,400]]):
 s['points'][i]['at']=p
s['points']=s['points'][:4];s['curves']=s['curves'][:4];s['curves'][3]['b']=1;s['constraints']=[];s['outlines'][0]['curves']=[1,2,3,4]
d['items'][1]['revolve']['angle']=180.
p=out/'half-turn.solid';p.write_text(json.dumps(d))
with opened(p,'turn-metal') as w:
 row=re.search(r'button "([^"]*Revolve 1[^"]*)"',w.expect('Revolve 1'))
 if row:w.press(row[1])
 print('UI exact volume',w.volume(),flush=True); print(w.frame('half-turn'),flush=True)
 (out/'half-turn-ui.txt').write_text(w.ui())
