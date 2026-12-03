from window_common import *
p=o/'redo-other.solid'
src=json.loads(Path('docs/notes/2026-12-03/by-hand-7/axis-drift-before.solid').read_text());a=src['items'][0];b=json.loads(json.dumps(a));b.update(id=2,name='Sketch 2');src.update(items=[a,b],next_id=3);p.write_text(json.dumps(src))
with opened(p,'other-history') as w:
    def report(label):
        t=w.rc('ui','find','role=static_text');print(label,[l for l in t.splitlines() if re.search(r' 11,\d+|freedom|constrained',l)],flush=True)
    w.expect('button "Sketch 1"');w.press('Sketch 1');w.press('Edit Sketch');w.expect('Finish Sketch')
    w.press('Point');w.point(34,27);report('point')
    w.press('Finish Sketch');w.press('Undo');report('after undo')
    w.press('Sketch 2');w.press('Edit Sketch');w.expect('Finish Sketch')
    w.press('Redo');report('redo inside sketch 2')
    w.press('Finish Sketch');report('leave sketch 2');w.press('Redo');report('redo outside sketch')
    print('saved',[(i['name'],i['sketch']['points']) for i in json.loads(w.save())['items'] if 'sketch' in i],flush=True)
